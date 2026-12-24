//! Explicit client-side file actions. No file bytes enter IPC and no command
//! interpreter is used. Validation is a point-in-time check, not atomic with
//! the operating system's eventual path-based activation.
use crate::{
    Problem, Uuid, file_identity,
    library::{ArtifactTarget, FileAction, FileActionMode, FileActionResult, FileActionStatus},
};
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    time::{Duration, Instant},
};

#[cfg(target_os = "linux")]
mod linux;

pub struct FileActionOutcome {
    pub request_id: Uuid,
    pub result: Result<FileActionResult, Problem>,
}

struct Request {
    request_id: Uuid,
    target: ArtifactTarget,
    action: FileAction,
    mode: FileActionMode,
}

/// Exactly one worker, at most one outstanding request and one retained result.
/// A slow OS call is not cancelled by hiding the client or observing a timeout.
/// Until its result is consumed, another request is refused rather than spawning
/// another worker or silently repeating a possibly submitted activation.
pub struct FileActionWorker {
    requests: SyncSender<Request>,
    results: Receiver<FileActionOutcome>,
    started: Mutex<Option<Instant>>,
}
impl FileActionWorker {
    pub fn spawn() -> Result<Self, Problem> {
        let (requests, input) = mpsc::sync_channel::<Request>(1);
        let (output, results) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("liquid-file-actions".into())
            .spawn(move || {
                while let Ok(request) = input.recv() {
                    let request_id = request.request_id;
                    let result = perform(request);
                    if output
                        .send(FileActionOutcome { request_id, result })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(|_| {
                problem(
                    "file_action_unavailable",
                    "No se pudo iniciar el trabajador local",
                    "Vuelve a abrir el cliente para reintentar la acción local",
                )
            })?;
        Ok(Self {
            requests,
            results,
            started: Mutex::new(None),
        })
    }
    pub fn submit(
        &self,
        request_id: Uuid,
        target: ArtifactTarget,
        action: FileAction,
        mode: FileActionMode,
    ) -> Result<(), Problem> {
        let mut started = self.started.lock().map_err(|_| unavailable())?;
        if started.is_some() {
            return Err(problem(
                "file_action_busy",
                "Hay una acción local pendiente",
                "Espera su resultado; no se enviará otra apertura ni otro trabajador",
            ));
        }
        self.requests
            .try_send(Request {
                request_id,
                target,
                action,
                mode,
            })
            .map_err(|_| unavailable())?;
        *started = Some(Instant::now());
        Ok(())
    }
    pub fn take_result(&self) -> Option<FileActionOutcome> {
        match self.results.try_recv() {
            Ok(outcome) => {
                if let Ok(mut started) = self.started.lock() {
                    *started = None;
                }
                Some(outcome)
            }
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
    pub fn is_busy(&self) -> bool {
        self.started
            .lock()
            .map_or(true, |started| started.is_some())
    }
    pub fn elapsed(&self) -> Option<Duration> {
        self.started
            .lock()
            .ok()
            .and_then(|started| started.map(|start| start.elapsed()))
    }
}

fn problem(code: &str, message: &str, action: &str) -> Problem {
    Problem::new(code, message, action)
}
fn unavailable() -> Problem {
    problem(
        "file_action_unavailable",
        "El trabajador local no está disponible",
        "Vuelve a abrir el cliente; una apertura pendiente puede haber sido enviada al sistema",
    )
}
fn invalid_path() -> Problem {
    problem(
        "invalid_artifact_path",
        "La ubicación no es una ruta local absoluta admitida",
        "Usa un archivo local; no se aceptan dispositivos, rutas de red ni caracteres de control",
    )
}
fn file_error(error: io::Error) -> Problem {
    match error.kind() {
        io::ErrorKind::NotFound => problem(
            "artifact_missing",
            "El archivo o su carpeta ya no está disponible",
            "Restaura la ubicación original o inspecciona la carpeta de destino; no se ha verificado el contenido actual",
        ),
        io::ErrorKind::PermissionDenied => problem(
            "artifact_access_denied",
            "No hay acceso a la ubicación local",
            "Comprueba permisos y vuelve a solicitar la acción explícitamente",
        ),
        _ => problem(
            "artifact_unavailable",
            "No se pudo comprobar la ubicación local",
            "Comprueba el archivo y su carpeta antes de volver a solicitar la acción",
        ),
    }
}

fn validate_path(path: &Path) -> Result<(), Problem> {
    if !path.is_absolute() || path.to_string_lossy().chars().any(char::is_control) {
        return Err(invalid_path());
    }
    #[cfg(windows)]
    {
        use std::{
            os::windows::ffi::OsStrExt,
            path::{Component, Prefix},
        };
        if path.as_os_str().encode_wide().any(|unit| unit == 0) {
            return Err(invalid_path());
        }
        if !matches!(path.components().next(),Some(Component::Prefix(prefix)) if matches!(prefix.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
        {
            return Err(invalid_path());
        }
        for component in path.components() {
            if let Component::Normal(name) = component {
                let name = name.to_string_lossy();
                if name.contains(':')
                    || name.ends_with([' ', '.'])
                    || file_identity::is_windows_reserved_name(&name)
                {
                    return Err(invalid_path());
                }
            }
        }
    }
    Ok(())
}

fn open_local(path: &Path, directory: bool) -> Result<File, Problem> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // The path may have been replaced by a FIFO since publication.
        // Open without waiting for a peer and check the type on the handle.
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
        if directory {
            options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
        }
    }
    let file = options.open(path).map_err(file_error)?;
    let metadata = file.metadata().map_err(file_error)?;
    if (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
        return Err(problem(
            "artifact_type_changed",
            "La ubicación ya no tiene el tipo esperado",
            "Inspecciona la ubicación actual; la acción no se enviará al sistema",
        ));
    }
    Ok(file)
}

struct Validated {
    path: PathBuf,
    _file: File,
    identity_checked: bool,
}
fn validate(target: &ArtifactTarget, action: FileAction) -> Result<Validated, Problem> {
    validate_path(&target.destination)?;
    let directory = action == FileAction::OpenDirectory;
    let path = if directory {
        target.destination.parent().ok_or_else(invalid_path)?
    } else {
        target.destination.as_path()
    };
    validate_path(path)?;
    if !directory && (!target.published || target.identity.is_none() || target.length.is_none()) {
        return Err(problem(
            "artifact_not_published",
            "No hay un archivo publicado con identidad histórica suficiente",
            "Inspecciona el trabajo; abrir la carpeta de destino es una acción independiente",
        ));
    }
    let file = open_local(path, directory)?;
    let identity = file_identity::identify(&file).map_err(file_error)?;
    if !directory
        && (Some(&identity) != target.identity.as_ref()
            || Some(file.metadata().map_err(file_error)?.len()) != target.length)
    {
        return Err(problem(
            "artifact_changed",
            "El archivo actual no coincide con la identidad o longitud publicadas",
            "Inspecciona el archivo actual; no se abrirá ni se afirmará que su contenido está verificado",
        ));
    }
    let shell_path = shell_path(path, &file, directory, &identity)?;
    Ok(Validated {
        path: shell_path,
        _file: file,
        identity_checked: !directory,
    })
}

#[cfg(not(windows))]
fn shell_path(
    path: &Path,
    _file: &File,
    _directory: bool,
    _identity: &file_identity::LocalFileIdentity,
) -> Result<PathBuf, Problem> {
    Ok(path.to_path_buf())
}
#[cfg(windows)]
fn shell_path(
    path: &Path,
    file: &File,
    directory: bool,
    identity: &file_identity::LocalFileIdentity,
) -> Result<PathBuf, Problem> {
    use std::{
        ffi::OsString,
        os::windows::ffi::{OsStrExt, OsStringExt},
        path::{Component, Prefix},
    };
    if matches!(path.components().next(),Some(Component::Prefix(prefix)) if matches!(prefix.kind(),Prefix::VerbatimDisk(_)))
    {
        let wide = path.as_os_str().encode_wide().collect::<Vec<_>>();
        if !wide.starts_with(&[92, 92, 63, 92]) {
            return Err(invalid_path());
        }
        let candidate = PathBuf::from(OsString::from_wide(&wide[4..]));
        validate_path(&candidate)?;
        let reopened = open_local(&candidate, directory)?;
        if &file_identity::identify(&reopened).map_err(file_error)? != identity
            || reopened.metadata().map_err(file_error)?.len()
                != file.metadata().map_err(file_error)?.len()
        {
            return Err(problem(
                "artifact_path_alias_changed",
                "La ruta compatible con el escritorio no identifica el mismo objeto",
                "Inspecciona la ubicación original; no se modificará la ruta para abrir un objeto distinto",
            ));
        }
        Ok(candidate)
    } else {
        Ok(path.to_path_buf())
    }
}

fn perform(request: Request) -> Result<FileActionResult, Problem> {
    let validated = validate(&request.target, request.action)?;
    let status = match request.mode {
        FileActionMode::Probe => FileActionStatus::Validated,
        FileActionMode::Dispatch => {
            #[cfg(target_os = "linux")]
            linux::dispatch(&validated.path, &validated._file, request.action)?;
            #[cfg(not(target_os = "linux"))]
            dispatch(&validated.path, request.action)?;
            FileActionStatus::Submitted
        }
    };
    Ok(FileActionResult {
        request_id: request.request_id,
        id: request.target.id,
        revision: request.target.revision,
        action: request.action,
        mode: request.mode,
        status,
        identity_checked: validated.identity_checked,
        content_verified: false,
    })
}

#[cfg(not(any(windows, target_os = "linux")))]
fn dispatch(_path: &Path, _action: FileAction) -> Result<(), Problem> {
    Err(problem(
        "file_action_unsupported",
        "La apertura local no está verificada en esta plataforma",
        "Usa el modo de comprobación o la ubicación del inspector; esta plataforma requiere validación nativa pendiente",
    ))
}

#[cfg(windows)]
fn dispatch(path: &Path, action: FileAction) -> Result<(), Problem> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::{
        System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree,
            CoUninitialize,
        },
        UI::{
            Shell::{
                Common::ITEMIDLIST, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
                SHOpenFolderAndSelectItems, SHParseDisplayName, ShellExecuteExW,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    };
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // SAFETY: constructed only after successful COM initialization on this
            // same worker thread. Each successful initialization is balanced once.
            unsafe {
                CoUninitialize();
            }
        }
    }
    // SAFETY: no reserved pointer, supported STA flags, on the sole dedicated
    // worker. No application lock is held across COM or Shell calls.
    let initialized = unsafe {
        CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };
    if initialized < 0 {
        return Err(problem(
            "file_action_unavailable",
            "No se pudo iniciar la integración del escritorio",
            "Vuelve a abrir el cliente y solicita la acción de nuevo",
        ));
    }
    let _apartment = Apartment;
    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    if action == FileAction::RevealFile {
        struct Pidl(*mut ITEMIDLIST);
        impl Drop for Pidl {
            fn drop(&mut self) {
                // SAFETY: successful SHParseDisplayName allocated this PIDL using
                // the COM task allocator; this owner frees it exactly once.
                unsafe {
                    CoTaskMemFree(self.0.cast());
                }
            }
        }
        let mut pointer = std::ptr::null_mut();
        // SAFETY: wide is validated, NUL-terminated and lives through the call;
        // output points to initialized writable storage. No bind context or
        // attribute outputs are requested.
        let result = unsafe {
            SHParseDisplayName(
                wide.as_ptr(),
                std::ptr::null_mut(),
                &mut pointer,
                0,
                std::ptr::null_mut(),
            )
        };
        if result < 0 || pointer.is_null() {
            return Err(problem(
                "file_action_rejected",
                "El escritorio no pudo localizar el archivo",
                "Comprueba su ubicación e inténtalo mediante una nueva acción explícita",
            ));
        }
        let pidl = Pidl(pointer);
        // SAFETY: a live absolute PIDL. cidl=0 means select that item in its
        // parent, with no child array and no edit/desktop flags.
        if unsafe { SHOpenFolderAndSelectItems(pidl.0, 0, std::ptr::null(), 0) } < 0 {
            return Err(problem(
                "file_action_rejected",
                "El escritorio no aceptó localizar el archivo",
                "Comprueba que el explorador esté disponible; la selección no está confirmada",
            ));
        }
    } else {
        let verb = "open\0".encode_utf16().collect::<Vec<_>>();
        let mut information = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpVerb: verb.as_ptr(),
            lpFile: wide.as_ptr(),
            nShow: SW_SHOWNORMAL,
            ..Default::default()
        };
        // SAFETY: all pointers borrow initialized NUL-terminated buffers until
        // the synchronous call returns. No parameters, namespace object,
        // elevation, environment substitution or zone-check bypass is used.
        if unsafe { ShellExecuteExW(&mut information) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(1155) {
                return Err(problem(
                    "file_association_missing",
                    "No hay una aplicación asociada a este archivo",
                    "Configura una aplicación del sistema y vuelve a solicitar Abrir",
                ));
            }
            return Err(file_error(error));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target(path: PathBuf) -> ArtifactTarget {
        let file = File::open(&path).unwrap();
        ArtifactTarget {
            id: Uuid::new_v4(),
            revision: 3,
            destination: path,
            published: true,
            identity: Some(file_identity::identify(&file).unwrap()),
            length: Some(file.metadata().unwrap().len()),
        }
    }
    fn probe(
        worker: &FileActionWorker,
        target: ArtifactTarget,
        action: FileAction,
    ) -> FileActionOutcome {
        let request = Uuid::new_v4();
        worker
            .submit(request, target, action, FileActionMode::Probe)
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(outcome) = worker.take_result() {
                assert_eq!(outcome.request_id, request);
                return outcome;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    #[test]
    fn probes_real_unicode_space_comma_file_without_dispatch_or_content_claim() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("archivo con espacio, 日本語.txt");
        std::fs::write(&path, b"fixture bytes").unwrap();
        let artifact = target(path);
        let worker = FileActionWorker::spawn().unwrap();
        for action in [
            FileAction::OpenFile,
            FileAction::RevealFile,
            FileAction::OpenDirectory,
        ] {
            let result = probe(&worker, artifact.clone(), action).result.unwrap();
            assert_eq!(result.status, FileActionStatus::Validated);
            assert_eq!(result.mode, FileActionMode::Probe);
            assert_eq!(result.identity_checked, action != FileAction::OpenDirectory);
            assert!(!result.content_verified);
            assert!(!worker.is_busy());
            assert!(worker.elapsed().is_none());
        }
    }
    #[test]
    fn missing_replaced_and_length_changed_are_redacted_and_never_submitted() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("private-token.txt");
        std::fs::write(&path, b"one").unwrap();
        let artifact = target(path.clone());
        let worker = FileActionWorker::spawn().unwrap();
        std::fs::rename(&path, temp.path().join("old.txt")).unwrap();
        let missing = probe(&worker, artifact.clone(), FileAction::OpenFile)
            .result
            .unwrap_err();
        assert_eq!(missing.code, "artifact_missing");
        assert!(!format!("{missing:?}").contains("private-token"));
        std::fs::write(&path, b"two").unwrap();
        assert_eq!(
            probe(&worker, artifact, FileAction::RevealFile)
                .result
                .unwrap_err()
                .code,
            "artifact_changed"
        );
        let artifact = target(path.clone());
        std::fs::write(path, b"longer").unwrap();
        assert_eq!(
            probe(&worker, artifact, FileAction::OpenFile)
                .result
                .unwrap_err()
                .code,
            "artifact_changed"
        );
    }
    #[test]
    fn result_must_be_consumed_before_a_second_request_and_unpublished_file_is_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("artifact.txt");
        std::fs::write(&path, b"one").unwrap();
        let mut artifact = target(path);
        artifact.published = false;
        let worker = FileActionWorker::spawn().unwrap();
        worker
            .submit(
                Uuid::new_v4(),
                artifact.clone(),
                FileAction::OpenFile,
                FileActionMode::Probe,
            )
            .unwrap();
        assert!(worker.is_busy());
        assert!(worker.elapsed().is_some());
        assert_eq!(
            worker
                .submit(
                    Uuid::new_v4(),
                    artifact.clone(),
                    FileAction::OpenFile,
                    FileActionMode::Probe
                )
                .unwrap_err()
                .code,
            "file_action_busy"
        );
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(outcome) = worker.take_result() {
                assert_eq!(outcome.result.unwrap_err().code, "artifact_not_published");
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(!worker.is_busy());
        assert!(
            probe(&worker, artifact, FileAction::OpenDirectory)
                .result
                .is_ok()
        );
    }
    #[cfg(windows)]
    #[test]
    fn windows_rejects_unc_devices_controls_and_checks_verbatim_dos_alias() {
        for path in [
            r"\\server\share\file",
            r"\\?\UNC\server\share\file",
            r"\\.\PhysicalDrive0",
            r"C:\folder\NUL.txt",
            "C:\\bad\nname",
            r"C:\folder\file:stream",
            r"C:\folder\COM¹.txt",
            r"C:\folder\COM²",
            r"C:\folder\COM³.zip",
            r"C:\folder\LPT¹.txt",
            r"C:\folder\LPT²",
            r"C:\folder\LPT³.zip",
        ] {
            assert!(validate_path(Path::new(path)).is_err());
        }
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("alias.txt");
        std::fs::write(&path, b"data").unwrap();
        let canonical = std::fs::canonicalize(&path).unwrap();
        let result = probe(
            &FileActionWorker::spawn().unwrap(),
            target(canonical),
            FileAction::RevealFile,
        )
        .result
        .unwrap();
        assert!(result.identity_checked);
        assert_eq!(result.status, FileActionStatus::Validated);
    }
}
