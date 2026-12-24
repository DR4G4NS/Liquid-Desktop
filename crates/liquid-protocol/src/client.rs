use crate::{
    Command, Hello, Job, PROTOCOL_VERSION, Reply, Request, Response, Snapshot, Uuid, Welcome,
    batch::{Batch, BatchOperation},
    batch_input::{self, BatchInputError, BatchInputErrorKind, ImportedLinks},
    controls::ControlFailure,
    transport::*,
};
use interprocess::local_socket::tokio::{Stream, prelude::*};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, mpsc},
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct FileImportOutcome {
    pub request_id: Uuid,
    pub result: Result<ImportedLinks, BatchInputError>,
}

struct FileImportRequest {
    request_id: Uuid,
    paths: Vec<PathBuf>,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
struct FileImportState {
    reading: bool,
    request_id: Option<Uuid>,
    cancel: Option<Arc<AtomicBool>>,
    outcome: Option<FileImportOutcome>,
}

/// One local file worker per client, independent of daemon commands and polls.
/// A cancelled OS read may still be draining; it never authorizes a second
/// worker or a late write into a newer capture intention.
pub struct FileImportWorker {
    requests: mpsc::SyncSender<FileImportRequest>,
    state: Arc<Mutex<FileImportState>>,
    _thread: Option<std::thread::JoinHandle<()>>,
}

impl FileImportWorker {
    pub fn spawn() -> Result<Self, BatchInputError> {
        let (requests, receiver) = mpsc::sync_channel::<FileImportRequest>(1);
        let state = Arc::new(Mutex::new(FileImportState::default()));
        let shared = state.clone();
        let thread = std::thread::Builder::new()
            .name("liquid-import".into())
            .spawn(move || {
                while let Ok(request) = receiver.recv() {
                    let result = std::panic::catch_unwind(|| {
                        batch_input::read_files(&request.paths, &request.cancel)
                    })
                    .unwrap_or_else(|_| Err(import_error(BatchInputErrorKind::ReadFailed)));
                    let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
                    // The flag is checked under the same lock as cancel/take so
                    // cancellation after a completed read cannot publish success.
                    let result = if request.cancel.load(Ordering::Acquire) {
                        Err(import_error(BatchInputErrorKind::Cancelled))
                    } else {
                        result
                    };
                    state.reading = false;
                    state.outcome = Some(FileImportOutcome {
                        request_id: request.request_id,
                        result,
                    });
                }
            })
            .map_err(|_| import_error(BatchInputErrorKind::ReadFailed))?;
        Ok(Self {
            requests,
            state,
            _thread: Some(thread),
        })
    }

    pub fn read(&self, request_id: Uuid, paths: Vec<PathBuf>) -> Result<(), BatchInputError> {
        if paths.is_empty() || paths.len() > batch_input::MAX_IMPORT_FILES {
            return Err(import_error(BatchInputErrorKind::InvalidSelection));
        }
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.reading || state.outcome.is_some() {
            return Err(import_error(BatchInputErrorKind::Busy));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        state.reading = true;
        state.request_id = Some(request_id);
        state.cancel = Some(cancel.clone());
        if self
            .requests
            .try_send(FileImportRequest {
                request_id,
                paths,
                cancel,
            })
            .is_err()
        {
            state.reading = false;
            state.request_id = None;
            state.cancel = None;
            return Err(import_error(BatchInputErrorKind::ReadFailed));
        }
        Ok(())
    }

    pub fn cancel(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cancel) = &state.cancel {
            cancel.store(true, Ordering::Release);
        }
        if let Some(outcome) = &mut state.outcome {
            outcome.result = Err(import_error(BatchInputErrorKind::Cancelled));
        }
    }

    pub fn cancel_request(&self, request_id: Uuid) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.request_id != Some(request_id) {
            return false;
        }
        if let Some(cancel) = &state.cancel {
            cancel.store(true, Ordering::Release);
        }
        if let Some(outcome) = &mut state.outcome {
            outcome.result = Err(import_error(BatchInputErrorKind::Cancelled));
        }
        true
    }

    pub fn is_busy(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.reading || state.outcome.is_some()
    }

    pub fn take_result(&self) -> Option<FileImportOutcome> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let outcome = state.outcome.take();
        if outcome.is_some() {
            state.cancel = None;
            state.request_id = None;
        }
        outcome
    }
}

impl Drop for FileImportWorker {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn import_error(kind: BatchInputErrorKind) -> BatchInputError {
    BatchInputError {
        kind,
        file_index: None,
    }
}

#[derive(Clone)]
pub struct Client {
    profile: String,
    key: Arc<OnceLock<[u8; 32]>>,
    #[cfg(windows)]
    pipe: Arc<tokio::sync::OnceCell<interprocess::local_socket::Name<'static>>>,
}
impl Client {
    pub fn new(profile: String) -> Result<Self, String> {
        profile_dir(&profile).map_err(|e| e.to_string())?;
        Ok(Self {
            profile,
            key: Arc::new(OnceLock::new()),
            #[cfg(windows)]
            pipe: Default::default(),
        })
    }
    pub async fn call(&self, command: Command) -> Result<Reply, String> {
        if let Err(problem) = crate::packages::validate_command(&command) {
            return Ok(Reply::Error(problem));
        }
        if let Err(problem) = crate::selection::validate_command(&command) {
            return Ok(Reply::Error(problem));
        }
        tokio::time::timeout(operation_timeout(&command), self.exchange(command))
            .await
            .map_err(|_| "IPC timeout. Run liquid doctor or restart the local daemon.".to_owned())?
    }
    async fn exchange(&self, command: Command) -> Result<Reply, String> {
        #[cfg(windows)]
        let address = self
            .pipe
            .get_or_try_init(|| async {
                // Resolve on a blocking worker only once per client. A profile
                // can still be missing before autostart, so never cache errors.
                let profile = self.profile.clone();
                tokio::task::spawn_blocking(move || endpoint(&profile))
                    .await
                    .map_err(|_| "Cannot resolve local IPC identity")?
                    .map_err(|_| "Daemon unavailable. Start liquidd for this profile.".to_owned())
            })
            .await?
            .clone();
        #[cfg(unix)]
        let address = endpoint(&self.profile).map_err(|e| e.to_string())?;
        let stream = Stream::connect(address)
            .await
            .map_err(|_| "Daemon unavailable. Start liquidd for this profile.".to_owned())?;
        let mut io = &stream;
        if self.key.get().is_none() {
            let profile = self.profile.clone();
            let key = tokio::task::spawn_blocking(move || read_auth_key(&profile))
                .await
                .map_err(|_| "Cannot load local IPC identity")?
                .map_err(|_| "Cannot load local IPC identity")?;
            let _ = self.key.set(key);
        }
        let mut challenge = [0; 32];
        challenge[..16].copy_from_slice(Uuid::new_v4().as_bytes());
        challenge[16..].copy_from_slice(Uuid::new_v4().as_bytes());
        let hello = Hello {
            version: PROTOCOL_VERSION,
            profile: self.profile.clone(),
            challenge,
        };
        write_frame(&mut io, &hello)
            .await
            .map_err(|e| e.to_string())?;
        let welcome: Welcome = read_frame(&mut io)
            .await
            .map_err(|_| "Daemon protocol handshake failed".to_owned())?;
        if welcome.version != PROTOCOL_VERSION || welcome.profile != self.profile {
            return Err("Incompatible daemon".into());
        }
        use hmac::Mac;
        handshake_mac(self.key.get().ok_or("Missing IPC identity")?, &hello)
            .verify_slice(&welcome.proof)
            .map_err(|_| "Daemon identity does not match this profile")?;
        let request_id = Uuid::new_v4();
        write_frame(
            &mut io,
            &Request {
                request_id,
                command,
            },
        )
        .await
        .map_err(|e| e.to_string())?;
        let response: Response = read_frame(&mut io)
            .await
            .map_err(|_| "Invalid or interrupted daemon response".to_owned())?;
        if response.request_id != request_id {
            return Err("Response correlation mismatch".into());
        }
        Ok(response.reply)
    }
    pub async fn ensure_daemon(&self) -> Result<(), String> {
        if self.call(Command::List).await.is_ok() {
            return Ok(());
        }
        let mut path = std::env::current_exe().map_err(|e| e.to_string())?;
        path.set_file_name(if cfg!(windows) {
            "liquidd.exe"
        } else {
            "liquidd"
        });
        spawn_daemon(&path, &self.profile).map_err(|_| {
            "Cannot start daemon. Build/install liquidd beside this client.".to_owned()
        })?;
        self.wait_for_daemon().await
    }

    /// Wait for a daemon already started by the main client. Never spawn a
    /// second process or repeat a user command on a secondary worker.
    pub(crate) async fn wait_for_daemon(&self) -> Result<(), String> {
        // Profile migrations and recovery can exceed the old four-second
        // launch window. Bound total time including slow handshakes, and
        // retry only the authenticated read, never a user's command.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        for attempt in 0..40 {
            let delay = Duration::from_millis(50 << attempt.min(3));
            if tokio::time::Instant::now() + delay >= deadline {
                break;
            }
            tokio::time::sleep(delay).await;
            match tokio::time::timeout_at(deadline, self.call(Command::List)).await {
                Ok(Ok(_)) => return Ok(()),
                Ok(Err(_)) => continue,
                Err(_) => break,
            }
        }
        Err("Daemon did not start. Run liquidd --profile <profile> to see the diagnostic.".into())
    }
}

#[cfg(not(windows))]
fn spawn_daemon(path: &Path, profile: &str) -> std::io::Result<()> {
    use std::process::Stdio;
    let mut process = std::process::Command::new(path);
    process
        .arg("--profile")
        .arg(profile)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // A terminal sends its interrupt to the whole foreground group.
        // Jobs must survive when the client that launched the daemon exits.
        process.process_group(0);
    }
    let mut child = process.spawn()?;
    // Reap the child after exit; this thread owns no download or UI state.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(windows)]
fn spawn_daemon(path: &Path, profile: &str) -> std::io::Result<()> {
    use std::io;
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use std::ptr::null;
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW,
    };

    // Only a validated profile (1-40 ASCII letters, digits, '-' or '_') is
    // interpolated. Pass the executable as an explicit absolute path, so even
    // Unicode installation paths with spaces need no shell or command quoting.
    profile_dir(profile)?;
    if !path.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let application =
        widestring::U16CString::from_os_str(path).map_err(|_| io::ErrorKind::InvalidInput)?;
    let mut command: Vec<u16> = format!("liquidd.exe --profile={profile}\0")
        .encode_utf16()
        .collect();
    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut info = PROCESS_INFORMATION::default();
    // SAFETY: the UTF-16 application name and writable command are terminated
    // and live for the call. Both structures are initialized. Inheriting even
    // unused copies of CLI pipe handles prevents readers seeing EOF (ADR 0100).
    unsafe {
        if CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            0, // bInheritHandles = FALSE
            CREATE_NO_WINDOW,
            null(),
            null(),
            &startup,
            &mut info,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        // Success transfers two new handles to the caller. Closing both here
        // leaves the daemon running independently. Readiness is checked by IPC.
        drop(OwnedHandle::from_raw_handle(info.hThread));
        drop(OwnedHandle::from_raw_handle(info.hProcess));
    }
    Ok(())
}

#[derive(Clone, Default)]
pub struct ClientView {
    /// Last128 durable observations; catalog/detail clients detect gaps explicitly.
    pub events: Vec<crate::DurableEvent>,
    pub events_cursor: u64,
    pub event_reset_epoch: u64,
    pub last_jobs: Option<JobsOutcome>,
    pub last_selection: Option<crate::selection::SelectionOutcome>,
    pub last_packages: Option<crate::packages::PackageOutcome>,
    pub last_batch_origin: Option<crate::packages::OriginOutcome>,
    pub last_control: Option<crate::controls::ControlOutcome>,
    pub last_control_observation: Option<crate::controls::ControlObservation>,
    /// Last structurally valid observation, never an inferred command ACK.
    pub profile_control: Option<crate::ProfileControl>,
    pub profile_control_error: Option<ControlFailure>,
    pub last_profile_control: Option<crate::controls::ProfileControlOutcome>,
    /// Only an explicit GetProfileControl produces this receipt.
    pub last_profile_control_read: Option<ProfileControlReadOutcome>,
    pub schedule: Option<crate::ScheduleState>,
    pub schedule_error: Option<ControlFailure>,
    pub last_schedule_read: Option<crate::schedule_client::ScheduleReadOutcome>,
    pub last_schedule_update: Option<crate::schedule_client::ScheduleUpdateOutcome>,
    pub last_schedule_preview: Option<crate::schedule_client::SchedulePreviewOutcome>,
    pub last_inspection: Option<InspectionOutcome>,
    pub last_library: Option<LibraryOutcome>,
    pub last_retirement: Option<RetirementOutcome>,
    pub last_artifact: Option<ArtifactOutcome>,
    pub last_limits: Option<LimitsOutcome>,
    pub last_appearance: Option<AppearanceOutcome>,
    pub last_storage_quotas: Option<StorageQuotasOutcome>,
    pub last_job_options: Option<AppliedOptionsOutcome>,
    pub last_configuration: Option<ConfigurationOutcome>,
    pub last_options: Option<OptionsOutcome>,
    pub last_queue: Option<QueueOutcome>,
    pub snapshot: Snapshot,
    /// Error owned by the background Snapshot read, never a command outcome.
    pub snapshot_error: Option<String>,
    pub error: Option<String>,
    pub connected: bool,
    /// Latest Add outcome. Callers keep one Add intention in flight and match
    /// both its key and completion sequence; an idempotent ACK may reuse a UUID.
    pub last_add: Option<AddOutcome>,
    pub last_batch: Option<BatchOutcome>,
    /// Client-local completion sequence; background snapshot polls do not advance it.
    pub completed_commands: u64,
    /// Result of that sequence, never overwritten by a background List poll.
    pub command_error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AddOutcome {
    pub completed_command: u64,
    pub idempotency_key: Uuid,
    /// Retain canonical problems and uncertainty with the captured key.
    /// Neither a transport failure nor an invalid receipt proves rejection.
    pub result: Result<crate::library::AddAcceptance, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct InspectionOutcome {
    pub completed_command: u64,
    pub id: Uuid,
    pub result: Result<crate::inspection::InspectionRecord, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct JobsOutcome {
    pub completed_command: u64,
    pub request_id: Uuid,
    pub query: crate::catalog::JobQuery,
    pub result: Result<Box<crate::catalog::JobPage>, String>,
}

#[derive(Clone, Debug)]
pub struct LibraryOutcome {
    pub completed_command: u64,
    pub request_id: Uuid,
    pub result: Result<crate::library::LibraryPage, ControlFailure>,
}
#[derive(Clone, Debug)]
pub struct RetirementOutcome {
    pub completed_command: u64,
    pub id: Uuid,
    pub expected_revision: u64,
    pub result: Result<crate::library::RetiredRecord, ControlFailure>,
}
#[derive(Clone, Debug)]
pub struct ArtifactOutcome {
    pub completed_command: u64,
    pub id: Uuid,
    pub expected_revision: u64,
    pub result: Result<crate::library::ArtifactTarget, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct BatchOutcome {
    pub completed_command: u64,
    pub operation: BatchOperation,
    /// Preserve canonical problems and uncertainty with this exact operation.
    /// Neither a lost response nor an invalid projection proves rejection.
    pub result: Result<Option<Batch>, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct QueueOutcome {
    pub completed_command: u64,
    pub operation: crate::queues::QueueOperation,
    /// Canonical rejection or uncertainty belongs to this exact operation.
    /// A lost or incompatible receipt cannot establish rejection or success.
    pub result: Result<Option<crate::queues::Queue>, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct ConfigurationOutcome {
    pub completed_command: u64,
    pub operation: crate::options::ConfigurationOperation,
    pub result: Result<crate::options::ConfigurationValue, ControlFailure>,
}
#[derive(Clone, Debug)]
pub struct OptionsOutcome {
    pub completed_command: u64,
    pub request_id: Uuid,
    pub result: Result<crate::options::OptionsPreview, ControlFailure>,
}
#[derive(Clone, Debug)]
pub struct AppliedOptionsOutcome {
    pub completed_command: u64,
    pub job_id: Uuid,
    pub expected_revision: u64,
    pub result: Result<crate::Job, ControlFailure>,
}

/// Only the receipt for this exact change may authorize closing the client.
#[derive(Clone, Debug)]
pub struct AppearanceOutcome {
    pub request_id: Uuid,
    pub completed_command: u64,
    pub result: Result<crate::Appearance, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct AppliedLimits {
    pub limits: crate::GlobalLimits,
    pub revision: u64,
}

/// Completion of one explicit SetLimits command. Background List polls never
/// produce this outcome, even if their snapshot already contains these values.
#[derive(Clone, Debug)]
pub struct LimitsOutcome {
    pub completed_command: u64,
    pub expected_revision: u64,
    pub result: Result<AppliedLimits, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct ProfileControlReadOutcome {
    pub completed_command: u64,
    pub result: Result<crate::ProfileControl, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct AppliedStorageQuotas {
    pub quotas: crate::storage::StorageQuotas,
    pub revision: u64,
}
/// Only the exact requested quota values and next policy revision confirm an
/// edit. A background change in bytes/reservations is never its acknowledgement.
#[derive(Clone, Debug)]
pub struct StorageQuotasOutcome {
    pub completed_command: u64,
    pub expected_revision: u64,
    pub result: Result<AppliedStorageQuotas, ControlFailure>,
}
fn configuration_operation(command: &Command) -> Option<crate::options::ConfigurationOperation> {
    use crate::options::ConfigurationOperation as Op;
    Some(match command {
        Command::CreateTransferProfile {
            idempotency_key, ..
        } => Op::CreateProfile {
            key: *idempotency_key,
        },
        Command::PatchTransferProfile {
            id,
            expected_revision,
            ..
        } => Op::PatchProfile {
            id: *id,
            revision: *expected_revision,
        },
        Command::RemoveTransferProfile {
            id,
            expected_revision,
        } => Op::RemoveProfile {
            id: *id,
            revision: *expected_revision,
        },
        Command::SetTransferDefaults {
            expected_revision, ..
        } => Op::SetDefaults {
            revision: *expected_revision,
        },
        _ => return None,
    })
}

fn queue_operation(command: &Command) -> Option<crate::queues::QueueOperation> {
    use crate::queues::QueueOperation;
    Some(match command {
        Command::CreateQueue {
            idempotency_key, ..
        } => QueueOperation::Create {
            key: *idempotency_key,
        },
        Command::PatchQueue {
            id,
            expected_revision,
            ..
        } => QueueOperation::Patch {
            id: *id,
            revision: *expected_revision,
        },
        Command::RemoveQueue {
            id,
            expected_revision,
        } => QueueOperation::Remove {
            id: *id,
            revision: *expected_revision,
        },
        _ => return None,
    })
}

fn batch_operation(command: &Command) -> Option<BatchOperation> {
    Some(match command {
        Command::CreateBatch {
            idempotency_key, ..
        }
        | Command::CreateBatchToQueue {
            idempotency_key, ..
        } => BatchOperation::Create {
            key: *idempotency_key,
        },
        Command::InspectBatch { id } => BatchOperation::Inspect { id: *id },
        Command::PatchBatch {
            id,
            expected_revision,
            ..
        } => BatchOperation::Patch {
            id: *id,
            revision: *expected_revision,
        },
        Command::SubmitBatch {
            id,
            expected_revision,
            ..
        } => BatchOperation::Submit {
            id: *id,
            revision: *expected_revision,
        },
        Command::RemoveBatch {
            id,
            expected_revision,
        } => BatchOperation::Remove {
            id: *id,
            revision: *expected_revision,
        },
        Command::ConfigureBatchQueue {
            id,
            expected_revision,
            ..
        } => BatchOperation::ConfigureQueue {
            id: *id,
            revision: *expected_revision,
        },
        _ => return None,
    })
}

impl ClientView {
    fn retain_profile_control(
        &mut self,
        value: &crate::ProfileControl,
    ) -> Result<(), ControlFailure> {
        self.validate_profile_control_observation(value)?;
        self.profile_control = Some(value.clone());
        self.profile_control_error = None;
        Ok(())
    }
    fn validate_profile_control_observation(
        &self,
        value: &crate::ProfileControl,
    ) -> Result<(), ControlFailure> {
        value
            .validate()
            .map_err(|error| ControlFailure::from_problem(error, true))?;
        if let Some(previous) = &self.profile_control {
            if value.revision < previous.revision {
                return Err(ControlFailure::local(
                    "Profile policy identity/revision regressed. Refresh the same profile; the last valid observation is retained.",
                    true,
                ));
            }
            if value.revision == previous.revision {
                value
                    .validate_progress_from(previous)
                    .map_err(|error| ControlFailure::from_problem(error, true))?;
            }
        }
        Ok(())
    }
    fn validate_schedule_observation(
        &self,
        value: &crate::ScheduleState,
    ) -> Result<(), ControlFailure> {
        value
            .validate_structural()
            .map_err(|error| ControlFailure::from_problem(error, true))?;
        if let Some(previous) = &self.schedule {
            if value.revision < previous.revision {
                return Err(ControlFailure::local(
                    "Schedule policy revision regressed. Refresh the same profile; the last valid state is retained.",
                    true,
                ));
            }
            if value.revision == previous.revision {
                value
                    .validate_progress_from(previous)
                    .map_err(|error| ControlFailure::from_problem(error, true))?;
            }
        }
        Ok(())
    }
    fn retain_schedule(&mut self, value: &crate::ScheduleState) -> Result<(), ControlFailure> {
        self.validate_schedule_observation(value)?;
        self.schedule = Some(value.clone());
        self.schedule_error = None;
        Ok(())
    }

    pub fn snapshot_current(&self) -> bool {
        self.connected && self.snapshot_error.is_none()
    }

    /// Display progress at up to eight samples per second during a transfer.
    /// Idle and disconnected clients keep the ordinary polling budget.
    pub fn refresh_interval(&self) -> Duration {
        if self.snapshot_current() && self.snapshot.catalog.active > 0 {
            Duration::from_millis(125)
        } else {
            Duration::from_millis(250)
        }
    }

    pub fn observation_error(&self) -> Option<&str> {
        self.snapshot_error.as_deref().or(self.error.as_deref())
    }

    fn complete_snapshot(&mut self, result: Result<Reply, String>) {
        match result {
            Ok(Reply::Snapshot(snapshot)) => {
                if let Err(problem) = snapshot
                    .storage
                    .validate()
                    .and_then(|()| snapshot.metadata_limits.validate())
                    .and_then(|()| snapshot.storage_budget.validate(&snapshot.storage))
                {
                    self.snapshot_error = Some(problem.to_string());
                    return;
                }
                if let Err(error) = self.validate_profile_control_observation(&snapshot.profile_control) {
                    self.profile_control_error = Some(error.clone());
                    self.snapshot_error = Some(error.message);
                    return;
                }
                if let Err(error)=self.validate_schedule_observation(&snapshot.schedule) {
                    self.schedule_error=Some(error.clone());self.snapshot_error=Some(error.message);return;
                }
                // Preflight both policies before adopting any part of Snapshot.
                self.profile_control=Some(snapshot.profile_control.clone());self.profile_control_error=None;
                self.schedule=Some(snapshot.schedule.clone());self.schedule_error=None;
                if !self.connected {
                    self.error = None;
                }
                self.snapshot = snapshot;
                self.snapshot_error = None;
                self.connected = true;
            }
            Ok(Reply::Error(error)) => self.snapshot_error = Some(error.to_string()),
            Err(error) => {
                self.connected = false;
                self.snapshot_error = Some(error.clone());
                self.error = Some(error);
            }
            Ok(_) => self.snapshot_error = Some(
                "Unexpected Snapshot response. Refresh the local observation; no pending operation was confirmed.".into()),
        }
    }

    fn complete_events(&mut self, result: Result<Reply, String>) {
        let after = self.events_cursor;
        if let Ok(Reply::Events {
            cursor,
            reset_required,
            events,
        }) = result
        {
            let valid = events.len() <= 128
                && if reset_required {
                    events.is_empty()
                } else {
                    let mut expected = after;
                    events.iter().all(|event| {
                        let next = expected.checked_add(1);
                        let valid = next == Some(event.sequence)
                            && match &event.change {
                                crate::EventChange::Job { job } => job.revision > 0,
                                crate::EventChange::Retired { receipt } => {
                                    receipt.sequence == event.sequence
                                        && receipt.matches(receipt.id, receipt.previous_revision)
                                }
                            };
                        expected = event.sequence;
                        valid
                    }) && events.last().map_or(after, |event| event.sequence) == cursor
                };
            if valid {
                if reset_required {
                    self.events.clear();
                    self.event_reset_epoch = self.event_reset_epoch.saturating_add(1);
                } else {
                    self.events.extend(events);
                    let remove = self.events.len().saturating_sub(128);
                    self.events.drain(..remove);
                }
                self.events_cursor = cursor;
                return;
            }
        }
        // A failed observation cannot establish state. Bound recovery to a reset
        // rather than retrying the same bad cursor forever or merging a gap.
        self.events.clear();
        self.events_cursor = self.snapshot.cursor;
        self.event_reset_epoch = self.event_reset_epoch.saturating_add(1);
    }
    fn complete_control_observation(
        &mut self,
        observation: crate::controls::ControlObservation,
    ) -> bool {
        if self.last_control.as_ref().is_none_or(|outcome| {
            outcome.completed_command != observation.command_sequence
                || outcome.operation != observation.operation
        }) {
            return false;
        }
        self.last_control_observation = Some(observation);
        true
    }
    fn complete_command(&mut self, command: &Command, result: Result<Reply, String>) {
        let malformed_add_reply =
            matches!(command, Command::Add { .. } | Command::AddToQueue { .. })
                && !matches!(
                    &result,
                    Ok(Reply::Job(_) | Reply::RetiredRecord(_) | Reply::Error(_)) | Err(_)
                );
        let result = if malformed_add_reply {
            Err("Unexpected Add response. Retry the same intention with its original key.".into())
        } else {
            result
        };
        self.completed_commands = self.completed_commands.wrapping_add(1);
        if let Some(outcome) =
            crate::packages::PackageOutcome::from_reply(command, self.completed_commands, &result)
        {
            self.last_packages = Some(outcome);
        }
        if let Some(outcome) =
            crate::packages::OriginOutcome::from_reply(command, self.completed_commands, &result)
        {
            self.last_batch_origin = Some(outcome);
        }
        if let Some(outcome) = crate::selection::SelectionOutcome::from_reply(
            command,
            self.completed_commands,
            &result,
        ) {
            self.last_selection = Some(outcome);
        }
        if let Some(operation) = crate::controls::ControlIntent::from_command(command) {
            let control = crate::controls::ControlOutcome::from_intent(
                operation,
                self.completed_commands,
                result.clone(),
            );
            self.last_control = Some(control);
            self.last_control_observation = None;
        }
        self.command_error = match &result {
            Ok(Reply::Error(error)) => Some(error.to_string()),
            Err(error) => Some(error.clone()),
            _ => None,
        };
        if let Some(mut outcome) = crate::schedule_client::ScheduleUpdateOutcome::from_reply(
            command,
            self.completed_commands,
            result.clone(),
        ) {
            if let Ok(value) = &outcome.result
                && let Err(error) = self.retain_schedule(value)
            {
                outcome.result = Err(error);
            }
            if let Err(error) = &outcome.result {
                self.schedule_error = Some(error.clone());
                self.command_error = Some(error.message.clone());
            }
            self.last_schedule_update = Some(outcome);
        }
        if matches!(command, Command::GetSchedule) {
            let observed = match &result {
                Ok(Reply::Schedule(value)) => self.retain_schedule(value).map(|()| value.clone()),
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected schedule state. Preserve the draft and refresh this profile.",
                    false,
                )),
            };
            if let Err(error) = &observed {
                self.schedule_error = Some(error.clone());
                self.command_error = Some(error.message.clone());
            }
            self.last_schedule_read = Some(crate::schedule_client::ScheduleReadOutcome {
                completed_command: self.completed_commands,
                result: observed,
            });
        }
        if let Some(outcome) = crate::schedule_client::SchedulePreviewOutcome::from_reply(
            command,
            self.completed_commands,
            result.clone(),
        ) {
            if let Err(error) = &outcome.result {
                self.command_error = Some(error.message.clone());
            }
            self.last_schedule_preview = Some(outcome);
        }
        if let Some(mut outcome) = crate::controls::ProfileControlOutcome::from_reply(
            command,
            self.completed_commands,
            result.clone(),
        ) {
            if let Ok(value) = &outcome.result
                && let Err(error) = self.retain_profile_control(value)
            {
                outcome.result = Err(error);
            }
            if let Err(error) = &outcome.result {
                self.profile_control_error = Some(error.clone());
                self.command_error = Some(error.message.clone());
            }
            self.last_profile_control = Some(outcome);
        }
        if matches!(command, Command::GetProfileControl) {
            let observed = match &result {
                Ok(Reply::ProfileControl(value)) => {
                    self.retain_profile_control(value).map(|()| value.clone())
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected profile-control response. Refresh this profile; no request was confirmed.",
                    true,
                )),
            };
            if let Err(error) = &observed {
                self.profile_control_error = Some(error.clone());
                self.command_error = Some(error.message.clone());
            }
            self.last_profile_control_read = Some(ProfileControlReadOutcome {
                completed_command: self.completed_commands,
                result: observed,
            });
        }
        if let Command::ListJobs { request_id, query } = command {
            let page = match &result {
                Ok(Reply::Jobs(page)) if page.matches(*request_id, query) => Ok(Box::new(page.clone())),
                Ok(Reply::Error(error)) => Err(error.to_string()),
                Err(error) => Err(error.clone()),
                _ => Err("Unexpected catalog response. Refresh the same query; the retained page and selection are unchanged.".into()),
            };
            if let Err(error) = &page {
                self.command_error = Some(error.clone());
            }
            self.last_jobs = Some(JobsOutcome {
                completed_command: self.completed_commands,
                request_id: *request_id,
                query: query.clone(),
                result: page,
            });
        }
        if let Command::Inspect { id } = command {
            use crate::inspection::InspectionRecord;
            let inspected = match &result {
                Ok(Reply::Job(job)) if job.id == *id && job.revision > 0 => {
                    Ok(InspectionRecord::Job(Box::new(job.clone())))
                }
                Ok(Reply::RetiredRecord(receipt))
                    if receipt.matches(*id, receipt.previous_revision) =>
                {
                    Ok(InspectionRecord::Retired(receipt.clone()))
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected inspection response. Refresh the same UUID; no new work was accepted.",
                    true,
                )),
            };
            if let Err(error) = &inspected {
                self.command_error = Some(error.message.clone());
            }
            self.last_inspection = Some(InspectionOutcome {
                completed_command: self.completed_commands,
                id: *id,
                result: inspected,
            });
        }
        if let Command::ListLibrary { request_id, query } = command {
            let outcome = match &result {
                Ok(Reply::Library(page)) if page.matches(*request_id, query) => Ok(page.clone()),
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected Library response. Refresh the same query; selection and draft are unchanged.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_library = Some(LibraryOutcome {
                completed_command: self.completed_commands,
                request_id: *request_id,
                result: outcome,
            });
        }
        if let Command::RetireRecord {
            id,
            expected_revision,
        } = command
        {
            let outcome = match &result {
                Ok(Reply::RetiredRecord(receipt)) if receipt.matches(*id, *expected_revision) => {
                    Ok(receipt.clone())
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected retirement receipt. Inspect the same UUID before retrying; no file deletion was requested.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_retirement = Some(RetirementOutcome {
                completed_command: self.completed_commands,
                id: *id,
                expected_revision: *expected_revision,
                result: outcome,
            });
        }
        if let Command::ArtifactTarget {
            id,
            expected_revision,
        } = command
        {
            let outcome = match &result {
                Ok(Reply::ArtifactTarget(target))
                    if target.id == *id
                        && target.revision == *expected_revision
                        && target.destination.is_absolute()
                        && target.destination.to_str().is_some_and(|path| {
                            path.len() <= 1024 && !path.chars().any(char::is_control)
                        }) =>
                {
                    Ok(target.clone())
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected artifact target. Inspect its current revision before requesting a local action.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_artifact = Some(ArtifactOutcome {
                completed_command: self.completed_commands,
                id: *id,
                expected_revision: *expected_revision,
                result: outcome,
            });
        }
        if let Command::SetAppearance {
            request_id,
            expected_revision,
            compact,
            confirm_exit,
        } = command
        {
            let outcome = match &result {
                Ok(Reply::Appearance {
                    request_id: id,
                    appearance,
                }) if id == request_id
                    && expected_revision.checked_add(1) == Some(appearance.revision)
                    && appearance.compact == *compact
                    && appearance.confirm_exit == *confirm_exit =>
                {
                    Ok(*appearance)
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected appearance receipt. Check the current settings before trying again.",
                    true,
                )),
            };
            match &outcome {
                Ok(accepted) if accepted.revision > self.snapshot.appearance.revision => {
                    self.snapshot.appearance = *accepted;
                }
                Err(error) => self.command_error = Some(error.message.clone()),
                _ => {}
            }
            self.last_appearance = Some(AppearanceOutcome {
                request_id: *request_id,
                completed_command: self.completed_commands,
                result: outcome,
            });
        }
        if let Command::SetLimits {
            limits,
            expected_revision,
        } = command
        {
            let outcome = match &result {
                Ok(Reply::Limits {
                    limits: applied,
                    revision,
                }) if applied == limits && expected_revision.checked_add(1) == Some(*revision) => {
                    Ok(AppliedLimits {
                        limits: applied.clone(),
                        revision: *revision,
                    })
                }
                // SetLimits has no indeterminate server Problem code. Retain
                // all canonical fields without interpreting diagnostic text.
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected resource limits response. Inspect the current revision before retrying; your draft is unchanged.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_limits = Some(LimitsOutcome {
                completed_command: self.completed_commands,
                expected_revision: *expected_revision,
                result: outcome,
            });
        }
        if let Command::SetStorageQuotas {
            quotas,
            expected_revision,
        } = command
        {
            let outcome = match &result {
                Ok(Reply::StorageQuotas {
                    quotas: applied,
                    revision,
                }) if applied == quotas
                    && applied.validate().is_ok()
                    && expected_revision.checked_add(1) == Some(*revision) =>
                {
                    Ok(AppliedStorageQuotas {
                        quotas: applied.clone(),
                        revision: *revision,
                    })
                }
                // As for SetLimits, explicit daemon rejection is definitive;
                // transport or a nonmatching receipt leaves acceptance unknown.
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected storage quota response. Refresh the policy revision; the draft and existing reservations are kept.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_storage_quotas = Some(StorageQuotasOutcome {
                completed_command: self.completed_commands,
                expected_revision: *expected_revision,
                result: outcome,
            });
        }
        if let Command::ApplyJobOptions {
            id,
            expected_revision,
            ..
        } = command
        {
            let outcome = match &result {
                Ok(Reply::Job(job)) if job.id == *id && job.revision > *expected_revision => {
                    Ok(job.clone())
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected applied options response; inspect the selected job.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_job_options = Some(AppliedOptionsOutcome {
                completed_command: self.completed_commands,
                job_id: *id,
                expected_revision: *expected_revision,
                result: outcome,
            });
        }
        if let Some(operation) = configuration_operation(command) {
            use crate::options::{ConfigurationOperation as Op, ConfigurationValue as Value};
            let outcome = match &result {
                Ok(Reply::TransferProfile(profile))
                    if match operation {
                        Op::CreateProfile { .. } => profile.revision > 0,
                        Op::PatchProfile { id, revision } => {
                            profile.id == id && profile.revision > revision
                        }
                        _ => false,
                    } =>
                {
                    Ok(Value::Profile(profile.clone()))
                }
                Ok(Reply::TransferProfileRemoved { id }) if matches!(operation, Op::RemoveProfile { id: wanted, .. } if wanted == *id) => {
                    Ok(Value::Removed { id: *id })
                }
                Ok(Reply::TransferDefaults(defaults)) if matches!(operation, Op::SetDefaults { revision } if defaults.revision > revision) => {
                    Ok(Value::Defaults(defaults.clone()))
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                // These configuration handlers define no indeterminate server
                // code; canonical Problems are never classified by their text.
                _ => Err(ControlFailure::local(
                    "Unexpected transfer configuration response; inspect before retrying.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_configuration = Some(ConfigurationOutcome {
                completed_command: self.completed_commands,
                operation,
                result: outcome,
            });
        }
        if let Command::PreviewOptions { request_id, .. }
        | Command::PreviewJobOptions { request_id, .. }
        | Command::PreviewBatchOptions { request_id, .. } = command
        {
            let outcome = match &result {
                Ok(Reply::Options(preview))
                    if preview.request_id == *request_id
                        && match command {
                            Command::PreviewOptions { selection, .. } => {
                                preview.job_id.is_none()
                                    && preview.job_revision.is_none()
                                    && preview.batch_id.is_none()
                                    && preview.batch_revision.is_none()
                                    && preview.resolved.stamp.queue == *selection
                            }
                            Command::PreviewJobOptions {
                                id,
                                expected_revision,
                                ..
                            } => {
                                preview.job_id == Some(*id)
                                    && preview.job_revision == Some(*expected_revision)
                                    && preview.batch_id.is_none()
                                    && preview.batch_revision.is_none()
                            }
                            Command::PreviewBatchOptions {
                                id,
                                expected_revision,
                                selection,
                                ..
                            } => {
                                preview.batch_id == Some(*id)
                                    && preview.batch_revision == Some(*expected_revision)
                                    && preview.job_id.is_none()
                                    && preview.job_revision.is_none()
                                    && preview.resolved.stamp.queue == *selection
                            }
                            _ => false,
                        } =>
                {
                    Ok(preview.clone())
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected preview response; refresh the requested options.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_options = Some(OptionsOutcome {
                completed_command: self.completed_commands,
                request_id: *request_id,
                result: outcome,
            });
        }
        if let Some(operation) = queue_operation(command) {
            use crate::queues::QueueOperation;
            let outcome = match &result {
                Ok(Reply::Queue(queue))
                    if match operation {
                        QueueOperation::Create { .. } => true,
                        QueueOperation::Patch { id, .. } => queue.id == id,
                        QueueOperation::Remove { .. } => false,
                    } =>
                {
                    Ok(Some(queue.clone()))
                }
                Ok(Reply::QueueRemoved { id }) if matches!(operation, QueueOperation::Remove { id: wanted, .. } if wanted == *id) => {
                    Ok(None)
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected queue response. Reload the queue before retrying.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_queue = Some(QueueOutcome {
                completed_command: self.completed_commands,
                operation,
                result: outcome,
            });
        }
        if let Some(operation) = batch_operation(command) {
            let outcome = match &result {
                Ok(Reply::Batch(batch))
                    if batch.projections_valid()
                        && match operation {
                            BatchOperation::Create { .. } => true,
                            BatchOperation::Inspect { id }
                            | BatchOperation::Patch { id, .. }
                            | BatchOperation::ConfigureQueue { id, .. }
                            | BatchOperation::Submit { id, .. } => batch.id == id,
                            BatchOperation::Remove { .. } => false,
                        } =>
                {
                    Ok(Some(batch.clone()))
                }
                Ok(Reply::BatchRemoved { id }) if matches!(operation, BatchOperation::Remove { id: wanted, .. } if wanted == *id) => {
                    Ok(None)
                }
                Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error.clone(), false)),
                Err(error) => Err(ControlFailure::transport(error.clone())),
                _ => Err(ControlFailure::local(
                    "Unexpected batch response. Reload the durable batch before retrying.",
                    true,
                )),
            };
            if let Err(error) = &outcome {
                self.command_error = Some(error.message.clone());
            }
            self.last_batch = Some(BatchOutcome {
                completed_command: self.completed_commands,
                operation,
                result: outcome,
            });
        }
        if let Command::Add {
            idempotency_key, ..
        }
        | Command::AddToQueue {
            idempotency_key, ..
        } = command
        {
            self.last_add = Some(AddOutcome {
                completed_command: self.completed_commands,
                idempotency_key: *idempotency_key,
                result: match &result {
                    Ok(Reply::Job(job)) => Ok(crate::library::AddAcceptance::Job(job.id)),
                    Ok(Reply::RetiredRecord(receipt))
                        if receipt.matches(receipt.id, receipt.previous_revision) =>
                    {
                        Ok(crate::library::AddAcceptance::Retired(receipt.clone()))
                    }
                    Ok(Reply::RetiredRecord(_)) => Err(ControlFailure::local(
                        "Invalid retirement receipt; inspect this intention before retrying.",
                        true,
                    )),
                    // The Add handlers have no indeterminate Problem code;
                    // their explicit errors remain definitive. Never infer
                    // classification from message/action diagnostic text.
                    Ok(Reply::Error(error)) => {
                        Err(ControlFailure::from_problem(error.clone(), false))
                    }
                    Err(error) if malformed_add_reply => {
                        Err(ControlFailure::local(error.clone(), true))
                    }
                    Err(error) => Err(ControlFailure::transport(error.clone())),
                    _ => unreachable!("unexpected Add replies were converted above"),
                },
            });
            if let Some(AddOutcome {
                result: Err(error), ..
            }) = &self.last_add
            {
                self.command_error = Some(error.message.clone());
            }
        }
        match result {
            Ok(Reply::Error(error)) => self.error = Some(error.to_string()),
            Ok(_) => self.error = None,
            Err(error) => {
                self.connected = false;
                self.error = Some(error);
            }
        }
    }
}

pub struct ClientWorker {
    commands: mpsc::SyncSender<Command>,
    view: Arc<Mutex<ClientView>>,
}
struct ControlWatch {
    outcome: crate::controls::ControlOutcome,
    started: std::time::Instant,
    attempts: u16,
}
impl ControlWatch {
    fn expired(&self) -> bool {
        self.attempts >= 60 || self.started.elapsed() >= Duration::from_secs(30)
    }
}
impl ClientWorker {
    pub fn spawn(profile: String) -> Self {
        Self::spawn_with_command_notice(profile, || {})
    }

    /// Wake an interactive client once a command result is visible. The
    /// callback runs on the IPC worker and must never wait for the UI.
    pub fn spawn_with_command_notice(profile: String, notice: impl Fn() + Send + 'static) -> Self {
        let (commands, receiver) = mpsc::sync_channel::<Command>(32);
        let view = Arc::new(Mutex::new(ClientView::default()));
        let shared = view.clone();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let result = (|| -> Result<(), String> {
                let runtime = runtime.map_err(|e| e.to_string())?;
                let client = Client::new(profile)?;
                runtime.block_on(client.ensure_daemon())?;
                let mut control_watch: Option<ControlWatch> = None;
                let mut refresh_interval = Duration::from_millis(250);
                loop {
                    // Polling faster during a transfer must not consume the
                    // existing observation budget of a pending control sooner.
                    let wait = if control_watch.is_some() {
                        Duration::from_millis(250)
                    } else {
                        refresh_interval
                    };
                    match receiver.recv_timeout(wait) {
                        Ok(command) => {
                            let result = runtime.block_on(client.call(command.clone()));
                            let mut view = shared.lock().unwrap_or_else(|e| e.into_inner());
                            view.complete_command(&command, result);
                            if view.last_control.as_ref().is_some_and(|outcome| {
                                outcome.completed_command == view.completed_commands
                            }) {
                                control_watch = view
                                    .last_control
                                    .as_ref()
                                    .filter(|outcome| outcome.needs_observation())
                                    .map(|outcome| ControlWatch {
                                        outcome: outcome.clone(),
                                        started: std::time::Instant::now(),
                                        attempts: 0,
                                    });
                            }
                            drop(view);
                            notice();
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => (),
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                    let result = runtime.block_on(client.call(Command::List));
                    {
                        let mut view = shared.lock().unwrap_or_else(|e| e.into_inner());
                        view.complete_snapshot(result);
                        refresh_interval = view.refresh_interval();
                    }
                    let event_after = {
                        let view = shared.lock().unwrap_or_else(|error| error.into_inner());
                        (view.connected && view.snapshot.cursor != view.events_cursor)
                            .then_some(view.events_cursor)
                    };
                    if let Some(after) = event_after {
                        let observed = runtime.block_on(client.call(Command::Observe { after }));
                        shared
                            .lock()
                            .unwrap_or_else(|error| error.into_inner())
                            .complete_events(observed);
                    }
                    if let Some(watch) = &mut control_watch {
                        let expired = watch.expired();
                        let result = if expired {
                            Err("State observation budget ended. Inspect this UUID before retrying; no operation was cancelled.".into())
                        } else {
                            watch.attempts += 1;
                            runtime.block_on(async {
                                tokio::time::timeout(Duration::from_secs(2),client.call(Command::Inspect{id:watch.outcome.operation.id})).await
                                    .unwrap_or_else(|_|Err("State inspection timed out; the original operation remains unconfirmed.".into()))
                            })
                        };
                        let observation = crate::controls::ControlObservation::from_reply(
                            &watch.outcome,
                            result,
                            watch.expired(),
                        );
                        let finished = observation.exhausted || !observation.needs_more();
                        {
                            let mut view = shared.lock().unwrap_or_else(|e| e.into_inner());
                            view.complete_control_observation(observation);
                        }
                        if finished {
                            control_watch = None;
                        }
                    }
                }
                Ok(())
            })();
            if let Err(error) = result {
                shared.lock().unwrap_or_else(|e| e.into_inner()).error = Some(error);
            }
        });
        Self { commands, view }
    }
    pub fn send(&self, command: Command) -> Result<(), String> {
        crate::packages::validate_command(&command).map_err(|p| p.message)?;
        crate::selection::validate_command(&command).map_err(|p| p.message)?;
        self.commands
            .try_send(command)
            .map_err(|_| "Client command queue is full or disconnected. Try again.".into())
    }
    pub fn view(&self) -> ClientView {
        self.view.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.)
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024. * 1024.))
    }
}
pub fn job_progress(job: &Job) -> String {
    match job.total {
        Some(total) => format!("{} / {}", format_bytes(job.received), format_bytes(total)),
        None => format!("{} / ?", format_bytes(job.received)),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn daemon_launch_rejects_argument_injection_and_relative_executables() {
        use std::io::ErrorKind;
        use std::path::Path;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Liquid portátil 東京").join("liquidd.exe");
        for profile in ["", "test --help", "a\0b", "quoted\"", "../outside"] {
            assert_eq!(
                super::spawn_daemon(&path, profile).unwrap_err().kind(),
                ErrorKind::InvalidInput
            );
        }
        assert_eq!(
            super::spawn_daemon(Path::new("liquidd.exe"), "qa")
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidInput
        );
        assert_eq!(
            super::spawn_daemon(&path, "qa").unwrap_err().kind(),
            ErrorKind::NotFound
        );
    }

    #[test]
    fn only_a_current_active_snapshot_enables_fast_polling() {
        let mut view = super::ClientView::default();
        let ordinary = std::time::Duration::from_millis(250);
        let active = std::time::Duration::from_millis(125);
        assert_eq!(view.refresh_interval(), ordinary);
        view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
            catalog: crate::catalog::CatalogStatus {
                active: 1,
                ..Default::default()
            },
            ..Default::default()
        })));
        assert_eq!(view.refresh_interval(), active);
        view.complete_snapshot(Err("disconnected".into()));
        assert_eq!(view.refresh_interval(), ordinary);
        view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot::default())));
        assert_eq!(view.refresh_interval(), ordinary);
    }

    fn saved_schedule() -> (crate::Command, crate::ScheduleState) {
        let spec = crate::WeeklySchedule {
            days: 31,
            start_minute: 540,
            end_minute: 1080,
            zone: "UTC".into(),
            gap: crate::GapPolicy::SkipWindow,
            fold: crate::FoldPolicy::Earlier,
            misfire: crate::MisfirePolicy::ReconcileLatest,
        };
        let request_id = crate::Uuid::new_v4();
        let change = crate::ScheduleChange::Save { spec: spec.clone() };
        let value = crate::ScheduleState {
            revision: 1,
            spec: Some(spec),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            last_result: crate::ScheduleResult::Saved,
            last_request: Some(crate::ScheduleRequest {
                request_id,
                action: change.action(),
                expected_revision: 0,
                intent_digest: change.digest(0),
            }),
            ..Default::default()
        };
        (
            crate::Command::UpdateSchedule {
                request_id,
                expected_revision: 0,
                change,
            },
            value,
        )
    }

    #[test]
    fn schedule_reads_keep_canonical_problems_and_do_not_infer_codes_from_transport() {
        let mut view = super::ClientView::default();
        let (_, schedule) = saved_schedule();
        view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
            schedule: schedule.clone(),
            ..Default::default()
        })));
        let mut problem = crate::Problem::new(
            "another_code",
            "schedule_conflict in this diagnostic is not its code",
            "Inspect without changing the policy",
        );
        problem.abbreviated = true;
        view.complete_command(
            &crate::Command::GetSchedule,
            Ok(crate::Reply::Error(problem.clone())),
        );
        let failure = view
            .last_schedule_read
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert_eq!(failure.problem.as_ref(), Some(&problem));
        assert_eq!(failure.code(), Some("another_code"));
        assert_eq!(view.schedule_error.as_ref(), Some(failure));
        assert_eq!(view.schedule.as_ref(), Some(&schedule));
        assert!(view.last_schedule_update.is_none());
        view.complete_command(
            &crate::Command::GetSchedule,
            Err("schedule_conflict in an untrusted transport diagnostic".into()),
        );
        let failure = view
            .last_schedule_read
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(failure.code().is_none());
        assert!(failure.problem.is_none());
        assert_eq!(view.schedule.as_ref(), Some(&schedule));
    }

    #[test]
    fn invalid_local_schedule_observations_keep_typed_problems_and_the_last_valid_state() {
        for snapshot in [false, true] {
            for mutation in 0..3 {
                let mut view = super::ClientView::default();
                let (_, schedule) = saved_schedule();
                view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
                    schedule: schedule.clone(),
                    ..Default::default()
                })));
                let mut invalid = schedule.clone();
                let expected_problem = match mutation {
                    0 => {
                        invalid.spec.as_mut().unwrap().days = 0;
                        Some(invalid.validate_structural().unwrap_err())
                    }
                    1 => {
                        invalid.spec.as_mut().unwrap().days = 127;
                        Some(invalid.validate_progress_from(&schedule).unwrap_err())
                    }
                    _ => {
                        invalid = Default::default();
                        None // A local revision fence has no daemon Problem.
                    }
                };
                if snapshot {
                    view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
                        schedule: invalid,
                        ..Default::default()
                    })));
                    assert!(view.snapshot_error.is_some());
                } else {
                    view.complete_command(
                        &crate::Command::GetSchedule,
                        Ok(crate::Reply::Schedule(invalid)),
                    );
                    assert!(view.last_schedule_read.as_ref().unwrap().result.is_err());
                }
                let failure = view.schedule_error.as_ref().unwrap();
                assert_eq!(failure.problem, expected_problem);
                assert!(failure.indeterminate);
                assert_eq!(view.schedule.as_ref(), Some(&schedule));
                assert_eq!(view.snapshot.schedule, schedule);
                assert!(view.last_schedule_update.is_none());
            }
        }
    }

    #[test]
    fn invalid_schedule_snapshot_keeps_both_observed_policies_and_never_creates_ack() {
        let mut view = super::ClientView::default();
        let (_, schedule) = saved_schedule();
        let snapshot = crate::Snapshot {
            schedule: schedule.clone(),
            ..Default::default()
        };
        view.complete_snapshot(Ok(crate::Reply::Snapshot(snapshot)));
        assert_eq!(view.schedule.as_ref(), Some(&schedule));
        assert!(view.last_schedule_update.is_none());
        let mut invalid = view.snapshot.clone();
        invalid.schedule.spec.as_mut().unwrap().days = 127;
        invalid.profile_control = crate::ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: crate::ProfileControlPhase::Paused,
            request_id: Some(crate::Uuid::new_v4()),
            action: Some(crate::ProfileControlAction::Pause),
            ..Default::default()
        };
        view.complete_snapshot(Ok(crate::Reply::Snapshot(invalid.clone())));
        assert!(view.snapshot_error.is_some());
        assert!(view.schedule_error.is_some());
        assert_eq!(view.schedule.as_ref(), Some(&schedule));
        assert_eq!(
            view.profile_control.as_ref(),
            Some(&crate::ProfileControl::default())
        );
        assert_eq!(view.snapshot.schedule, schedule);
        view.complete_command(
            &crate::Command::GetSchedule,
            Ok(crate::Reply::Schedule(invalid.schedule)),
        );
        assert!(view.last_schedule_read.as_ref().unwrap().result.is_err());
        assert!(view.last_schedule_update.is_none());
        let mut progress = schedule.clone();
        progress.last_result = crate::ScheduleResult::NeedsReview;
        view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
            schedule: progress.clone(),
            ..Default::default()
        })));
        assert_eq!(view.schedule.as_ref(), Some(&progress));
        assert!(view.schedule_error.is_none());
    }

    #[test]
    fn schedule_transport_uncertainty_cannot_be_confirmed_by_background_observation() {
        let mut view = super::ClientView::default();
        let (command, schedule) = saved_schedule();
        let mut pending = crate::schedule_client::PendingScheduleUpdate::new(&command, 0).unwrap();
        view.complete_command(
            &command,
            Ok(crate::Reply::Error(crate::Problem::new(
                "schedule_indeterminate",
                "Committed but interrupted",
                "Refresh",
            ))),
        );
        view.complete_snapshot(Ok(crate::Reply::Snapshot(crate::Snapshot {
            schedule: schedule.clone(),
            ..Default::default()
        })));
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert!(
            view.last_schedule_update
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .indeterminate
        );
        view.complete_command(
            &crate::Command::GetSchedule,
            Ok(crate::Reply::Schedule(schedule.clone())),
        );
        assert!(pending.reconcile(&view));
        assert!(pending.is_finished());
        assert_eq!(pending.record(), Some(&schedule));
        let mut wrong = schedule.clone();
        wrong.last_request.as_mut().unwrap().request_id = crate::Uuid::new_v4();
        view.complete_command(&command, Ok(crate::Reply::Schedule(wrong)));
        assert!(
            view.last_schedule_update
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .indeterminate
        );
        assert_eq!(view.schedule.as_ref(), Some(&schedule));
    }
    #[test]
    fn explicit_profile_read_distinguishes_rejection_from_lost_transport() {
        let mut view = super::ClientView::default();
        let control = profile_pausing();
        view.complete_command(
            &crate::Command::GetProfileControl,
            Ok(crate::Reply::ProfileControl(control.clone())),
        );
        let rejection = crate::Problem::new(
            "profile_control_invalid",
            "diagnóstico público",
            "acción pública",
        );
        view.complete_command(
            &crate::Command::GetProfileControl,
            Ok(crate::Reply::Error(rejection.clone())),
        );
        let error = view
            .last_profile_control_read
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert_eq!(error.problem.as_ref(), Some(&rejection));
        assert!(!error.indeterminate);
        assert_eq!(view.profile_control_error.as_ref(), Some(error));
        view.complete_command(
            &crate::Command::GetProfileControl,
            Err(rejection.to_string()),
        );
        let lost = view
            .last_profile_control_read
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(lost.problem.is_none() && lost.indeterminate);
        assert_eq!(view.profile_control.as_ref(), Some(&control));
        assert!(view.last_profile_control.is_none());
    }
    #[test]
    fn contradictory_profile_progress_never_replaces_snapshot_or_explicit_read() {
        let mut view = super::ClientView::default();
        let mut snapshot = crate::Snapshot {
            profile_control: profile_pausing(),
            ..Default::default()
        };
        snapshot.profile_control.cohort_total = 3;
        snapshot.profile_control.pending = 1;
        snapshot.profile_control.paused = 1;
        snapshot.profile_control.skipped = 1;
        view.complete_snapshot(Ok(crate::Reply::Snapshot(snapshot.clone())));
        for mutation in 0..3 {
            let mut invalid = snapshot.clone();
            let value = &mut invalid.profile_control;
            match mutation {
                0 => {
                    value.cohort_total = 0;
                    value.pending = 0;
                    value.paused = 0;
                    value.skipped = 0;
                    value.phase = crate::ProfileControlPhase::Paused;
                }
                1 => {
                    value.pending = 2;
                    value.paused = 0;
                }
                _ => {
                    value.skipped = 0;
                    value.paused = 2;
                }
            }
            value.validate().unwrap();
            view.complete_snapshot(Ok(crate::Reply::Snapshot(invalid.clone())));
            assert!(view.snapshot_error.is_some());
            assert!(view.profile_control_error.is_some());
            assert_eq!(view.snapshot.profile_control, snapshot.profile_control);
            assert_eq!(
                view.profile_control.as_ref(),
                Some(&snapshot.profile_control)
            );
            view.complete_command(
                &crate::Command::GetProfileControl,
                Ok(crate::Reply::ProfileControl(invalid.profile_control)),
            );
            assert!(
                view.last_profile_control_read
                    .as_ref()
                    .unwrap()
                    .result
                    .is_err()
            );
            assert_eq!(
                view.profile_control.as_ref(),
                Some(&snapshot.profile_control)
            );
        }
        snapshot.profile_control.paused = 0;
        snapshot.profile_control.skipped = 2;
        view.complete_snapshot(Ok(crate::Reply::Snapshot(snapshot.clone())));
        assert!(view.snapshot_error.is_none());
        assert!(view.profile_control_error.is_none());
        assert_eq!(
            view.profile_control.as_ref(),
            Some(&snapshot.profile_control)
        );
    }
    fn profile_pausing() -> crate::ProfileControl {
        crate::ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: crate::ProfileControlPhase::Pausing,
            cohort_total: 2,
            pending: 2,
            request_id: Some(crate::Uuid::new_v4()),
            action: Some(crate::ProfileControlAction::Pause),
            ..Default::default()
        }
    }

    #[test]
    fn profile_snapshots_retain_valid_policy_and_do_not_invent_command_receipts() {
        let mut view = super::ClientView::default();
        let snapshot = crate::Snapshot {
            profile_control: profile_pausing(),
            ..Default::default()
        };
        view.complete_snapshot(Ok(crate::Reply::Snapshot(snapshot.clone())));
        assert_eq!(
            view.profile_control.as_ref(),
            Some(&snapshot.profile_control)
        );
        let mut invalid = snapshot.clone();
        invalid.profile_control.pending = 65;
        invalid.limits_revision = 41;
        view.complete_snapshot(Ok(crate::Reply::Snapshot(invalid)));
        assert!(view.snapshot_error.is_some());
        assert_eq!(view.snapshot.profile_control, snapshot.profile_control);
        assert_ne!(view.snapshot.limits_revision, 41);
        let mut progress = snapshot.clone();
        progress.profile_control.pending = 0;
        progress.profile_control.paused = 1;
        progress.profile_control.skipped = 1;
        progress.profile_control.phase = crate::ProfileControlPhase::Paused;
        view.complete_snapshot(Ok(crate::Reply::Snapshot(progress.clone())));
        assert!(view.snapshot_error.is_none());
        assert_eq!(
            view.profile_control.as_ref(),
            Some(&progress.profile_control)
        );
        assert!(view.last_profile_control.is_none());
        assert!(view.last_profile_control_read.is_none());
        assert_eq!(view.completed_commands, 0);
        // Same revision may make progress, but cannot name a different request.
        progress.profile_control.request_id = Some(crate::Uuid::new_v4());
        view.complete_snapshot(Ok(crate::Reply::Snapshot(progress)));
        assert!(view.snapshot_error.is_some());
        assert_eq!(
            view.profile_control.as_ref().unwrap().request_id,
            snapshot.profile_control.request_id
        );
    }

    #[test]
    fn explicit_profile_outcomes_reject_foreign_or_malformed_receipts_and_keep_last_valid() {
        let mut view = super::ClientView::default();
        let policy = profile_pausing();
        let command = crate::Command::PauseProfile {
            request_id: policy.request_id.unwrap(),
            expected_revision: 0,
        };
        view.complete_command(&command, Ok(crate::Reply::ProfileControl(policy.clone())));
        assert!(view.last_profile_control.as_ref().unwrap().result.is_ok());
        let mut foreign = policy.clone();
        foreign.request_id = Some(crate::Uuid::new_v4());
        view.complete_command(&command, Ok(crate::Reply::ProfileControl(foreign)));
        assert!(
            view.last_profile_control
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .indeterminate
        );
        assert_eq!(view.profile_control.as_ref(), Some(&policy));
        let mut malformed = policy.clone();
        malformed.pending = 0;
        view.complete_command(
            &crate::Command::GetProfileControl,
            Ok(crate::Reply::ProfileControl(malformed)),
        );
        assert!(
            view.last_profile_control_read
                .as_ref()
                .unwrap()
                .result
                .is_err()
        );
        assert_eq!(view.profile_control.as_ref(), Some(&policy));
        assert_eq!(
            view.last_profile_control
                .as_ref()
                .unwrap()
                .completed_command,
            2
        );
        assert_eq!(
            view.last_profile_control_read
                .as_ref()
                .unwrap()
                .completed_command,
            3
        );
        view.complete_command(
            &command,
            Ok(crate::Reply::Error(crate::Problem::new(
                "profile_control_indeterminate",
                "Durable intent; owner stop failed",
                "Refresh after recovery",
            ))),
        );
        assert!(
            view.last_profile_control
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .indeterminate
        );
        assert_eq!(view.profile_control.as_ref(), Some(&policy));
        assert_eq!(
            view.snapshot.profile_control,
            crate::ProfileControl::default()
        );
        assert!(
            view.command_error
                .as_deref()
                .unwrap()
                .contains("profile_control_indeterminate")
        );
    }
    use super::*;

    #[test]
    fn appearance_receipt_requires_the_request_revision_and_both_preferences() {
        let mut view = ClientView::default();
        let request_id = Uuid::new_v4();
        let command = Command::SetAppearance {
            request_id,
            expected_revision: 14,
            compact: true,
            confirm_exit: false,
        };
        let applied = crate::Appearance {
            revision: 15,
            compact: true,
            confirm_exit: false,
        };
        for (id, appearance) in [
            (Uuid::new_v4(), applied),
            (
                request_id,
                crate::Appearance {
                    revision: 14,
                    ..applied
                },
            ),
            (
                request_id,
                crate::Appearance {
                    compact: false,
                    ..applied
                },
            ),
            (
                request_id,
                crate::Appearance {
                    confirm_exit: true,
                    ..applied
                },
            ),
        ] {
            view.complete_command(
                &command,
                Ok(Reply::Appearance {
                    request_id: id,
                    appearance,
                }),
            );
            let result = view.last_appearance.as_ref().unwrap();
            assert_eq!(result.request_id, request_id);
            assert!(result.result.is_err());
        }
        view.complete_snapshot(Ok(Reply::Snapshot(Snapshot {
            appearance: applied,
            ..Default::default()
        })));
        assert!(view.last_appearance.as_ref().unwrap().result.is_err());
        view.complete_command(
            &command,
            Ok(Reply::Appearance {
                request_id,
                appearance: applied,
            }),
        );
        let success = view.last_appearance.as_ref().unwrap();
        assert_eq!(success.completed_command, view.completed_commands);
        assert_eq!(success.result, Ok(applied));
    }

    #[test]
    fn quota_edit_ack_needs_exact_values_policy_revision_and_its_command_completion() {
        let mut view = ClientView::default();
        let quotas = crate::storage::StorageQuotas::default();
        let command = Command::SetStorageQuotas {
            quotas: quotas.clone(),
            expected_revision: 7,
        };
        for reply in [
            Reply::Limits {
                limits: Default::default(),
                revision: 8,
            },
            Reply::StorageQuotas {
                quotas: quotas.clone(),
                revision: 7,
            },
            Reply::StorageQuotas {
                quotas: crate::storage::StorageQuotas {
                    job_json_bytes: 65536,
                    ..quotas.clone()
                },
                revision: 8,
            },
        ] {
            view.complete_command(&command, Ok(reply));
            let failure = view
                .last_storage_quotas
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err();
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none());
            assert!(failure.code().is_none());
        }
        view.complete_command(
            &command,
            Ok(Reply::StorageQuotas {
                quotas: quotas.clone(),
                revision: 8,
            }),
        );
        let accepted = view.last_storage_quotas.as_ref().unwrap();
        assert_eq!(accepted.result.as_ref().unwrap().revision, 8);
        assert_eq!(accepted.result.as_ref().unwrap().quotas, quotas);
        let command_sequence = accepted.completed_command;
        let mut snapshot = Snapshot::default();
        snapshot.storage_budget.revision = 99;
        snapshot.storage_budget.reserved.job_json_bytes = 123456;
        view.complete_snapshot(Ok(Reply::Snapshot(snapshot)));
        assert_eq!(
            view.last_storage_quotas.as_ref().unwrap().completed_command,
            command_sequence
        );
        assert_eq!(
            view.last_storage_quotas
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .revision,
            8
        );
    }

    #[test]
    fn invalid_budget_keeps_the_entire_last_observed_snapshot_and_pending_quota_result() {
        let mut view = ClientView::default();
        let mut first = Snapshot::default();
        first.storage.metadata_bytes = 123;
        view.complete_snapshot(Ok(Reply::Snapshot(first)));
        let mut invalid = Snapshot::default();
        invalid.storage.metadata_bytes = 999;
        invalid.storage_budget.reserved.event_bytes = 1;
        view.complete_snapshot(Ok(Reply::Snapshot(invalid)));
        assert!(view.connected);
        assert!(!view.snapshot_current());
        assert_eq!(view.snapshot.storage.metadata_bytes, 123);
        assert_eq!(view.snapshot.storage_budget.reserved.event_bytes, 0);
        assert!(view.last_storage_quotas.is_none());
    }
    #[test]
    fn incompatible_metadata_limits_preserve_the_observed_pair_without_command_ack() {
        for field in [
            "http_url_bytes",
            "retained_jobs",
            "job_anchors",
            "accepted_requests",
        ] {
            let mut view = ClientView::default();
            let mut valid = Snapshot::default();
            valid.storage.metadata_bytes = 123;
            view.complete_snapshot(Ok(Reply::Snapshot(valid)));
            view.completed_commands = 7;
            let mut incompatible = Snapshot::default();
            incompatible.storage.metadata_bytes = 999;
            match field {
                "http_url_bytes" => incompatible.metadata_limits.http_url_bytes -= 1,
                "retained_jobs" => incompatible.metadata_limits.retained_jobs -= 1,
                "job_anchors" => incompatible.metadata_limits.job_anchors -= 1,
                "accepted_requests" => incompatible.metadata_limits.accepted_requests -= 1,
                _ => unreachable!(),
            }
            view.complete_snapshot(Ok(Reply::Snapshot(incompatible)));
            assert!(view.connected);
            assert!(!view.snapshot_current());
            assert_eq!(view.snapshot.storage.metadata_bytes, 123);
            assert_eq!(
                view.snapshot.metadata_limits,
                crate::storage::MetadataLimits::default()
            );
            assert_eq!(view.completed_commands, 7);
            assert!(
                view.snapshot_error
                    .unwrap()
                    .contains("incompatible_metadata_limits")
            );
        }
    }
    #[test]
    fn snapshot_poll_failure_keeps_last_observation_then_clears_only_its_own_error() {
        let mut view = ClientView::default();
        let mut first = Snapshot::default();
        first.storage.metadata_bytes = 123;
        view.complete_snapshot(Ok(Reply::Snapshot(first)));
        assert!(view.snapshot_current());
        assert_eq!(
            view.snapshot.storage.revision, 0,
            "revision zero is observed"
        );
        view.completed_commands = 7;
        view.command_error = Some("owned command rejection".into());
        view.error = Some("unrelated connection diagnostic".into());
        view.last_limits = Some(LimitsOutcome {
            completed_command: 7,
            expected_revision: 3,
            result: Err(ControlFailure::local("owned limits rejection", false)),
        });

        view.complete_snapshot(Ok(Reply::Error(crate::Problem::new(
            "storage_read_failed",
            "Read failed",
            "Refresh the observation",
        ))));
        assert!(
            view.connected,
            "a reached daemon is separate from a valid read"
        );
        assert!(
            !view.snapshot_current(),
            "the retained first read is now last known"
        );
        assert!(
            view.observation_error()
                .unwrap()
                .contains("storage_read_failed")
        );
        assert_eq!(view.snapshot.storage.metadata_bytes, 123);

        let mut second = Snapshot::default();
        second.storage.revision = 1;
        second.storage.metadata_bytes = 456;
        view.complete_snapshot(Ok(Reply::Snapshot(second)));
        assert!(view.snapshot_current());
        assert!(view.snapshot_error.is_none());
        assert_eq!(view.snapshot.storage.metadata_bytes, 456);
        assert_eq!(view.completed_commands, 7);
        assert_eq!(
            view.command_error.as_deref(),
            Some("owned command rejection")
        );
        assert_eq!(
            view.error.as_deref(),
            Some("unrelated connection diagnostic")
        );
        let limits = view.last_limits.as_ref().unwrap();
        assert_eq!(limits.completed_command, 7);
        assert_eq!(limits.expected_revision, 3);
        assert_eq!(
            limits.result.as_ref().unwrap_err().message,
            "owned limits rejection"
        );
    }

    #[test]
    fn snapshot_poll_invalid_or_unexpected_data_never_replaces_a_valid_observation() {
        let mut view = ClientView::default();
        let mut first = Snapshot::default();
        first.storage.metadata_bytes = 123;
        view.complete_snapshot(Ok(Reply::Snapshot(first)));
        let mut invalid = Snapshot::default();
        invalid.storage.job_json_bytes = u64::MAX;
        invalid.storage.event_bytes = 1;
        view.complete_snapshot(Ok(Reply::Snapshot(invalid)));
        assert!(!view.snapshot_current());
        assert_eq!(view.snapshot.storage.metadata_bytes, 123);
        assert!(
            view.snapshot_error
                .as_deref()
                .unwrap()
                .contains("invalid_storage_usage")
        );
        view.complete_snapshot(Ok(Reply::Accepted));
        assert!(!view.snapshot_current());
        assert_eq!(view.snapshot.storage.metadata_bytes, 123);
        assert_eq!(view.completed_commands, 0);
        view.complete_snapshot(Err("transport read failed".into()));
        assert!(!view.connected);
        assert_eq!(view.observation_error(), Some("transport read failed"));
        view.complete_snapshot(Ok(Reply::Snapshot(Snapshot::default())));
        assert!(view.snapshot_current());
        assert!(view.error.is_none());
        assert!(view.snapshot_error.is_none());
        assert_eq!(
            view.snapshot.storage.total_bytes(),
            Some(0),
            "explicit observed zero"
        );
    }
    use crate::{JobState, StartMode};

    fn import_ready(worker: &FileImportWorker) {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while worker.state.lock().unwrap().outcome.is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "local file worker exceeded test deadline"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn local_import_has_one_slot_and_request_scoped_cancellation_even_after_read_completes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("links.txt");
        let input = "https://example.test/file?token=do-not-log&b=2&a=%2B\r\n";
        std::fs::write(&path, input).unwrap();
        let mut worker = FileImportWorker::spawn().unwrap();
        let first = Uuid::new_v4();
        worker.read(first, vec![path.clone()]).unwrap();
        assert_eq!(
            worker
                .read(Uuid::new_v4(), vec![path.clone()])
                .unwrap_err()
                .kind,
            BatchInputErrorKind::Busy
        );
        import_ready(&worker);
        assert!(
            worker.is_busy(),
            "a ready result still owns the bounded slot until consumed"
        );
        assert!(!worker.cancel_request(Uuid::new_v4()));
        assert!(worker.cancel_request(first));
        let cancelled = worker.take_result().unwrap();
        assert_eq!(cancelled.request_id, first);
        assert_eq!(
            cancelled.result.unwrap_err().kind,
            BatchInputErrorKind::Cancelled
        );
        assert!(!worker.is_busy());
        let second = Uuid::new_v4();
        worker.read(second, vec![path]).unwrap();
        assert!(
            !worker.cancel_request(first),
            "an old UI cancellation cannot cancel a new intention"
        );
        import_ready(&worker);
        let completed = worker.take_result().unwrap();
        assert_eq!(completed.request_id, second);
        assert!(!format!("{completed:?}").contains("do-not-log"));
        assert_eq!(completed.result.unwrap().text, input);
        assert!(!worker.is_busy());
        let thread = worker._thread.take().unwrap();
        drop(worker);
        thread.join().unwrap();
    }

    #[test]
    fn dropping_the_local_import_owner_cancels_and_drains_its_exact_worker() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("links.txt");
        std::fs::write(&path, "https://example.test/file").unwrap();
        let mut worker = FileImportWorker::spawn().unwrap();
        worker.read(Uuid::new_v4(), vec![path]).unwrap();
        let cancel = worker.state.lock().unwrap().cancel.clone().unwrap();
        let thread = worker._thread.take().unwrap();
        drop(worker);
        assert!(cancel.load(Ordering::Acquire));
        thread.join().unwrap();
    }

    fn add(key: Uuid) -> Command {
        Command::Add {
            start_mode: StartMode::Held,
            url: "https://example.test/file".into(),
            destination: "file.bin".into(),
            idempotency_key: key,
            expected_sha256: None,
            policy: Default::default(),
        }
    }
    fn job(id: Uuid) -> Job {
        Job {
            placement: Default::default(),
            id,
            revision: 1,
            generation: 0,
            state: JobState::Held,
            name: "file.bin".into(),
            source: "https://example.test".into(),
            destination: "file.bin".into(),
            mirror_origins: vec![],
            policy: Default::default(),
            metrics: Default::default(),
            expected_sha256: None,
            verification: Default::default(),
            durable_bytes: 0,
            resumable: false,
            received: 0,
            total: None,
            local_sha256: None,
            problem: None,
        }
    }
    fn batch(id: Uuid) -> Batch {
        Batch {
            placement: None,
            directory_origin: crate::queues::OptionOrigin::Explicit,
            id,
            revision: 4,
            name: "Review".into(),
            directory: "downloads".into(),
            entries: vec![],
            last_submission: None,
        }
    }
    #[test]
    fn control_ack_binds_operation_parameters_and_revision_not_global_state() {
        use crate::controls::{ControlOutcome, ControlPhase, PendingControl};
        let id = Uuid::new_v4();
        let pause = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let cancel = Command::Cancel {
            id,
            expected_revision: Some(1),
        };
        let mut pending = PendingControl::new(&pause, 5).unwrap();
        let mut actual = job(id);
        actual.revision = 2;
        actual.state = JobState::Cancelled;
        let mut view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(&cancel, 6, Ok(Reply::Job(actual.clone()))),
            command_error: Some("unrelated setting failed".into()),
            snapshot: Snapshot {
                jobs: vec![actual.clone()],
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        actual.state = JobState::Pausing;
        view.last_control = ControlOutcome::from_reply(&pause, 6, Ok(Reply::Job(actual)));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        let mut advanced = job(id);
        advanced.revision = 3;
        advanced.state = JobState::Paused;
        let advanced = Snapshot {
            jobs: vec![advanced],
            ..Default::default()
        };
        assert_eq!(
            crate::controls::select_controlled_job(
                Some(&pending),
                &crate::inspection::RecordDetail::default(),
                &advanced,
                Some(id)
            )
            .unwrap()
            .state,
            JobState::Pausing
        );
        let mut changed = job(id);
        changed.revision = 2;
        changed.state = JobState::Paused;
        let first = Command::SetPolicy {
            id,
            expected_revision: Some(1),
            policy: crate::TransferPolicy {
                mode: crate::TransferMode::Sequential,
                max_streams: 1,
                bytes_per_second: None,
            },
        };
        let second = Command::SetPolicy {
            id,
            expected_revision: Some(1),
            policy: crate::TransferPolicy {
                mode: crate::TransferMode::Manual,
                max_streams: 4,
                bytes_per_second: None,
            },
        };
        let mut edit = PendingControl::new(&first, 6).unwrap();
        changed.policy = crate::TransferPolicy {
            mode: crate::TransferMode::Manual,
            max_streams: 4,
            bytes_per_second: None,
        };
        view.last_control = ControlOutcome::from_reply(&second, 7, Ok(Reply::Job(changed.clone())));
        assert!(!edit.reconcile(&view));
        assert!(edit.is_waiting());
        changed.policy = crate::TransferPolicy {
            mode: crate::TransferMode::Sequential,
            max_streams: 1,
            bytes_per_second: None,
        };
        view.last_control = ControlOutcome::from_reply(&first, 7, Ok(Reply::Job(changed)));
        assert!(edit.reconcile(&view));
        assert_eq!(edit.phase(), ControlPhase::Settled);
        let source = Command::ReplaceSource {
            id,
            expected_revision: Some(1),
            new_url: "https://example.test/file?top-secret=fixture".into(),
        };
        assert!(!format!("{:?}", PendingControl::new(&source, 0).unwrap()).contains("top-secret"));
    }

    #[test]
    fn durable_observation_window_is_bounded_and_a_gap_resets_without_completing_commands() {
        use crate::{DurableEvent, EventChange};
        let id = Uuid::new_v4();
        let mut view = ClientView {
            completed_commands: 7,
            snapshot: Snapshot {
                cursor: 200,
                ..Default::default()
            },
            ..Default::default()
        };
        let events = |first, last| {
            (first..=last)
                .map(|sequence| DurableEvent {
                    sequence,
                    change: EventChange::Job {
                        job: Box::new(job(id)),
                    },
                })
                .collect()
        };
        view.complete_events(Ok(Reply::Events {
            cursor: 128,
            reset_required: false,
            events: events(1, 128),
        }));
        view.complete_events(Ok(Reply::Events {
            cursor: 136,
            reset_required: false,
            events: events(129, 136),
        }));
        assert_eq!(view.events.len(), 128);
        assert_eq!(view.events[0].sequence, 9);
        assert_eq!(view.events_cursor, 136);
        assert_eq!(view.completed_commands, 7);
        view.complete_events(Ok(Reply::Events {
            cursor: 138,
            reset_required: false,
            events: events(138, 138),
        }));
        assert!(view.events.is_empty());
        assert_eq!(view.events_cursor, 200);
        assert_eq!(view.event_reset_epoch, 1);
        assert_eq!(view.completed_commands, 7);
        assert!(view.last_control.is_none());
    }

    #[test]
    fn selected_detail_orders_adoption_reset_by_event_sequence_and_ignores_unsequenced_replay() {
        use crate::{
            DurableEvent, EventChange,
            inspection::{InspectionRecord, RecordDetail},
        };
        let id = Uuid::new_v4();
        let mut original = job(id);
        original.state = JobState::Transferring;
        original.revision = 3;
        original.generation = 2;
        original.received = 4096;
        original.durable_bytes = 4096;
        let mut detail = RecordDetail::default();
        detail.begin(id, 0);
        detail.apply(&InspectionOutcome {
            completed_command: 1,
            id,
            result: Ok(InspectionRecord::Job(Box::new(original.clone()))),
        });
        let snapshot = Snapshot {
            cursor: 10,
            jobs: vec![original.clone()],
            ..Default::default()
        };
        detail.observe(&snapshot);
        let mut reset = original.clone();
        reset.received = 0;
        reset.durable_bytes = 0;
        let mut view = ClientView {
            connected: true,
            snapshot: Snapshot {
                cursor: 11,
                ..Default::default()
            },
            events_cursor: 11,
            events: vec![DurableEvent {
                sequence: 11,
                change: EventChange::Job {
                    job: Box::new(reset.clone()),
                },
            }],
            ..Default::default()
        };
        detail.observe_view(&view);
        assert_eq!(detail.job(id).unwrap().durable_bytes, 0);
        assert!(!detail.uncertain());
        assert!(!detail.observe(&snapshot));
        assert_eq!(detail.job(id).unwrap().durable_bytes, 0);
        detail.begin(id, 1);
        detail.apply(&InspectionOutcome {
            completed_command: 2,
            id,
            result: Ok(InspectionRecord::Job(Box::new(original))),
        });
        assert_eq!(
            detail.job(id).unwrap().durable_bytes,
            0,
            "an equal revision without a watermark does not supersede the event"
        );
        reset.durable_bytes = 256;
        reset.received = 256;
        view.events.push(DurableEvent {
            sequence: 12,
            change: EventChange::Job {
                job: Box::new(reset),
            },
        });
        view.events_cursor = 12;
        view.snapshot.cursor = 12;
        detail.observe_view(&view);
        assert_eq!(detail.job(id).unwrap().durable_bytes, 256);
        let mut contradictory = detail.job(id).unwrap().clone();
        contradictory.state = JobState::Paused;
        view.snapshot.jobs = vec![contradictory.clone()];
        detail.observe_view(&view);
        assert_eq!(
            detail.job(id).unwrap().state,
            JobState::Transferring,
            "a contradictory raw Snapshot cannot become a validated detail"
        );
        let selected = crate::catalog_client::select_catalog_job(
            None,
            &detail,
            &view.snapshot,
            None,
            Some(id),
        )
        .unwrap();
        assert_eq!(selected.state, JobState::Transferring);
        contradictory.state = JobState::Transferring;
        contradictory.generation += 1;
        view.snapshot.jobs = vec![contradictory];
        detail.observe_view(&view);
        assert_eq!(detail.job(id).unwrap().generation, 2);
    }

    #[test]
    fn a_lost_cold_detail_transition_is_uncertain_until_a_post_gap_read_without_acknowledging_control()
     {
        use crate::{
            controls::{ControlOutcome, ControlPhase, PendingControl},
            inspection::{InspectionRecord, RecordDetail},
        };
        let id = Uuid::new_v4();
        let mut observed = job(id);
        observed.state = JobState::Transferring;
        observed.revision = 3;
        observed.generation = 2;
        observed.metrics.useful_bytes_per_second = 12345;
        let mut detail = RecordDetail::default();
        detail.begin(id, 0);
        detail.apply(&InspectionOutcome {
            completed_command: 1,
            id,
            result: Ok(InspectionRecord::Job(Box::new(observed.clone()))),
        });
        let mut view = ClientView {
            connected: true,
            snapshot: Snapshot {
                cursor: 10,
                jobs: vec![observed.clone()],
                ..Default::default()
            },
            events_cursor: 10,
            ..Default::default()
        };
        detail.observe_view(&view);
        assert!(!detail.uncertain());
        detail.begin(id, 1); // This read was issued before the loss became known.
        view.snapshot.jobs.clear();
        view.snapshot.cursor = 11;
        view.events_cursor = 11;
        view.event_reset_epoch = 1;
        detail.observe_view(&view);
        assert!(detail.uncertain());
        assert!(detail.error().is_some());
        assert_eq!(detail.job(id).unwrap().metrics, Default::default());
        detail.apply(&InspectionOutcome {
            completed_command: 2,
            id,
            result: Ok(InspectionRecord::Job(Box::new(observed.clone()))),
        });
        assert!(
            detail.uncertain(),
            "an earlier read cannot conceal a newly observed continuity gap"
        );
        let command = Command::Pause {
            id,
            expected_revision: Some(3),
        };
        let mut pending = PendingControl::new(&command, 2).unwrap();
        let mut pausing = observed.clone();
        pausing.state = JobState::Pausing;
        pausing.revision = 4;
        view.last_control = ControlOutcome::from_reply(&command, 3, Ok(Reply::Job(pausing)));
        pending.reconcile(&view);
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        detail.observe_view(&view);
        pending.reconcile(&view);
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        detail.begin(id, 3);
        observed.state = JobState::Paused;
        observed.revision = 5;
        observed.metrics = Default::default();
        detail.apply(&InspectionOutcome {
            completed_command: 4,
            id,
            result: Ok(InspectionRecord::Job(Box::new(observed))),
        });
        assert!(!detail.uncertain());
        assert!(detail.error().is_none());
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
    }
    #[test]
    fn barrier_observation_is_scoped_and_updates_one_detail_without_snapshot() {
        use crate::controls::{ControlObservation, ControlOutcome, ControlPhase, PendingControl};
        use crate::inspection::RecordDetail;
        let id = Uuid::new_v4();
        let command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let mut actual = job(id);
        actual.revision = 2;
        actual.state = JobState::Pausing;
        let ack = ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(actual.clone()))).unwrap();
        let mut pending = PendingControl::new(&command, 0).unwrap();
        let mut view = ClientView {
            connected: true,
            last_control: Some(ack.clone()),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        actual.revision = 3;
        actual.state = JobState::Paused;
        let mut wrong = ControlObservation::from_reply(&ack, Ok(Reply::Job(actual.clone())), false);
        wrong.command_sequence = 99;
        assert!(!view.complete_control_observation(wrong));
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        let count = view.completed_commands;
        assert!(
            view.complete_control_observation(ControlObservation::from_reply(
                &ack,
                Ok(Reply::Job(actual)),
                false
            ))
        );
        assert_eq!(view.completed_commands, count);
        assert!(view.last_inspection.is_none());
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
        assert!(view.snapshot.jobs.is_empty());
        let mut detail = RecordDetail::default();
        detail.select_id(id);
        assert!(detail.observe_control(&pending));
        assert_eq!(detail.job(id).unwrap().state, JobState::Paused);
    }
    #[test]
    fn lost_ack_remains_indeterminate_until_explicit_fresh_inspection_and_reconnect_never_retries()
    {
        use crate::controls::{ControlObservation, ControlOutcome, ControlPhase, PendingControl};
        use crate::inspection::InspectionRecord;
        let id = Uuid::new_v4();
        let command = Command::Cancel {
            id,
            expected_revision: Some(3),
        };
        let ack = ControlOutcome::from_reply(&command, 4, Err("IPC unavailable".into())).unwrap();
        let mut pending = PendingControl::new(&command, 3).unwrap();
        let mut view = ClientView {
            last_control: Some(ack.clone()),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert!(pending.allows_inspection());
        let mut actual = job(id);
        actual.revision = 5;
        actual.state = JobState::Cancelled;
        view.complete_control_observation(ControlObservation::from_reply(
            &ack,
            Ok(Reply::Job(actual.clone())),
            false,
        ));
        pending.reconcile(&view);
        assert!(
            pending.is_indeterminate(),
            "a read is not the lost original ACK"
        );
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 5,
            id: Uuid::new_v4(),
            result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
        });
        pending.reconcile(&view);
        assert!(pending.is_indeterminate());
        view.last_inspection.as_mut().unwrap().id = id;
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
        assert!(pending.phase().label(true).contains("unproven"));
        pending.connection_replaced(0);
        assert!(pending.is_indeterminate());
        let old_scope = pending.intent().clone();
        pending.reconcile(&ClientView::default());
        assert_eq!(pending.intent(), &old_scope);
        let fresh = ClientView {
            last_inspection: Some(InspectionOutcome {
                completed_command: 1,
                id,
                result: Ok(InspectionRecord::Job(Box::new(actual))),
            }),
            ..Default::default()
        };
        assert!(pending.reconcile(&fresh));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
    }
    #[test]
    fn idempotent_control_revisions_and_terminal_actual_states_are_not_fabricated() {
        use crate::controls::{ControlOutcome, ControlPhase, PendingControl};
        for (command, state, barrier) in [
            (
                Command::Start {
                    id: Uuid::nil(),
                    expected_revision: Some(1),
                },
                JobState::Queued,
                false,
            ),
            (
                Command::Pause {
                    id: Uuid::nil(),
                    expected_revision: Some(1),
                },
                JobState::Paused,
                false,
            ),
            (
                Command::Cancel {
                    id: Uuid::nil(),
                    expected_revision: Some(1),
                },
                JobState::Completed,
                false,
            ),
            (
                Command::Cancel {
                    id: Uuid::nil(),
                    expected_revision: Some(1),
                },
                JobState::Finalizing,
                true,
            ),
        ] {
            let mut record = job(Uuid::nil());
            record.state = state.clone();
            let mut pending = PendingControl::new(&command, 0).unwrap();
            let view = ClientView {
                last_control: ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(record))),
                ..Default::default()
            };
            assert!(pending.reconcile(&view));
            assert_eq!(pending.job().unwrap().state, state);
            assert_eq!(
                pending.phase(),
                if barrier {
                    ControlPhase::AwaitingBarrier
                } else {
                    ControlPhase::Settled
                }
            );
        }
        let command = Command::Retry {
            id: Uuid::new_v4(),
            expected_revision: Some(3),
        };
        let mut pending = PendingControl::new(&command, 0).unwrap();
        let rejected = ClientView {
            last_control: ControlOutcome::from_reply(
                &command,
                1,
                Ok(Reply::Error(crate::Problem::new(
                    "revision_conflict",
                    "Changed",
                    "Refresh before retry",
                ))),
            ),
            ..Default::default()
        };
        pending.reconcile(&rejected);
        assert_eq!(pending.phase(), ControlPhase::Rejected);
        assert!(pending.error().is_some());
        let mut not_sent = PendingControl::new(&command, 0).unwrap();
        not_sent.failed_send("Queue full".into());
        assert_eq!(not_sent.phase(), ControlPhase::Rejected);
        for state in [JobState::Failed, JobState::Interrupted] {
            let id = Uuid::new_v4();
            let command = Command::Cancel {
                id,
                expected_revision: Some(1),
            };
            let mut unchanged = job(id);
            unchanged.state = state;
            let mut pending = PendingControl::new(&command, 0).unwrap();
            let view = ClientView {
                last_control: ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(unchanged))),
                ..Default::default()
            };
            pending.reconcile(&view);
            assert_eq!(pending.phase(), ControlPhase::Indeterminate);
            assert!(
                pending.job().is_none(),
                "unchanged recovery state is not a cancellation acknowledgement"
            );
        }
    }
    #[test]
    fn observation_budget_and_stale_state_do_not_pretend_a_barrier_completed() {
        use crate::controls::{ControlObservation, ControlOutcome, ControlPhase, PendingControl};
        let id = Uuid::new_v4();
        let command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let mut record = job(id);
        record.revision = 2;
        record.state = JobState::Pausing;
        let ack = ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(record.clone()))).unwrap();
        let watch = ControlWatch {
            outcome: ack.clone(),
            started: std::time::Instant::now(),
            attempts: 60,
        };
        assert!(watch.expired());
        let mut pending = PendingControl::new(&command, 0).unwrap();
        let mut view = ClientView {
            last_control: Some(ack.clone()),
            ..Default::default()
        };
        pending.reconcile(&view);
        record.revision = 1;
        record.state = JobState::Paused;
        let observation = ControlObservation::from_reply(&ack, Ok(Reply::Job(record)), true);
        assert!(observation.record.is_err());
        view.complete_control_observation(observation);
        pending.reconcile(&view);
        assert_eq!(pending.phase(), ControlPhase::Indeterminate);
        assert_eq!(pending.job().unwrap().state, JobState::Pausing);
    }
    #[test]
    fn inspection_outcome_is_exact_uuid_and_survives_unrelated_background_observation() {
        use crate::inspection::InspectionRecord;
        let id = Uuid::new_v4();
        let mut view = ClientView::default();
        let command = Command::Inspect { id };
        view.complete_command(&command, Ok(Reply::Job(job(Uuid::new_v4()))));
        assert!(view.last_inspection.as_ref().unwrap().result.is_err());
        view.complete_command(&command, Ok(Reply::Job(job(id))));
        assert!(
            matches!(&view.last_inspection.as_ref().unwrap().result, Ok(InspectionRecord::Job(record)) if record.id==id)
        );
        assert!(view.snapshot.jobs.is_empty());
        let seq = view.last_inspection.as_ref().unwrap().completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_inspection.as_ref().unwrap().completed_command,
            seq
        );
        let receipt = crate::library::RetiredRecord {
            id,
            previous_revision: 1,
            revision: 2,
            sequence: 20,
        };
        view.complete_command(&command, Ok(Reply::RetiredRecord(receipt.clone())));
        assert!(
            matches!(&view.last_inspection.as_ref().unwrap().result, Ok(InspectionRecord::Retired(seen)) if seen==&receipt)
        );
        view.complete_command(&command, Err("Disconnected; refresh this UUID".into()));
        assert!(view.last_inspection.as_ref().unwrap().result.is_err());
    }
    #[test]
    fn one_detail_slot_preserves_absent_records_and_never_rewinds_or_resurrects_a_receipt() {
        use crate::inspection::{InspectionRecord, RecordDetail, select_job};
        let id = Uuid::new_v4();
        let mut detail = RecordDetail::default();
        detail.begin(id, 10);
        let mut record = job(id);
        record.revision = 3;
        let mut outcome = InspectionOutcome {
            completed_command: 10,
            id,
            result: Ok(InspectionRecord::Job(Box::new(record.clone()))),
        };
        assert!(!detail.apply(&outcome));
        outcome.completed_command = 11;
        outcome.id = Uuid::new_v4();
        assert!(!detail.apply(&outcome));
        assert!(detail.pending());
        outcome.id = id;
        outcome.completed_command = 12;
        assert!(
            !detail.apply(&outcome),
            "a later read cannot complete the earlier command slot"
        );
        assert!(detail.pending());
        outcome.completed_command = 11;
        assert!(detail.apply(&outcome));
        assert!(!detail.pending());
        assert!(!detail.observe(&Snapshot::default()));
        assert_eq!(
            select_job(&detail, &Snapshot::default(), Some(id))
                .unwrap()
                .revision,
            3
        );
        record.revision = 4;
        let snapshot = Snapshot {
            jobs: vec![record],
            ..Default::default()
        };
        assert!(detail.observe(&snapshot));
        detail.begin(id, 11);
        outcome.completed_command = 12;
        assert!(detail.apply(&outcome));
        assert!(detail.error().is_some());
        assert_eq!(detail.job(id).unwrap().revision, 4);
        detail.begin(id, 12);
        detail.failed_send("Queue full".into());
        assert!(!detail.pending());
        assert_eq!(detail.job(id).unwrap().revision, 4);
        let receipt = crate::library::RetiredRecord {
            id,
            previous_revision: 4,
            revision: 5,
            sequence: 30,
        };
        assert!(detail.retire(&receipt));
        assert!(!detail.observe(&snapshot));
        assert!(select_job(&detail, &snapshot, Some(id)).is_none());
        detail.begin(id, 13);
        outcome.completed_command = 14;
        assert!(detail.apply(&outcome));
        assert_eq!(detail.receipt(id), Some(&receipt));
        let other = Uuid::new_v4();
        detail.begin(other, 14);
        assert!(detail.job(id).is_none());
        assert!(detail.receipt(id).is_none());
        detail.clear();
        assert!(!detail.pending());
    }
    #[test]
    fn batch_projection_borrows_current_values_without_snapshot_and_receipt_blocks_resurrection() {
        use crate::batch::{BatchEntry, BatchJob, current_job};
        let id = Uuid::new_v4();
        let mut record = job(id);
        record.revision = 4;
        let mut entry = BatchEntry {
            metalink: None,
            current_job: Some(BatchJob::from(&record)),
            retired_record: None,
            placement: Default::default(),
            directory_origin: Default::default(),
            id: 1,
            name: "capture.bin".into(),
            source: "https://example.test".into(),
            destination: "capture.bin".into(),
            selected: true,
            job_id: Some(id),
            problem: None,
            duplicates: vec![],
            total: None,
        };
        let empty = Snapshot::default();
        assert_eq!(current_job(&entry, &empty).unwrap().revision(), 4);
        record.revision = 3;
        let mut snapshot = Snapshot {
            jobs: vec![record],
            ..Default::default()
        };
        assert_eq!(current_job(&entry, &snapshot).unwrap().revision(), 4);
        snapshot.jobs[0].revision = 5;
        assert_eq!(current_job(&entry, &snapshot).unwrap().revision(), 5);
        entry.retired_record = Some(crate::library::RetiredRecord {
            id,
            previous_revision: 5,
            revision: 6,
            sequence: 20,
        });
        assert!(current_job(&entry, &snapshot).is_none());
        let mut batch = batch(Uuid::new_v4());
        batch.entries.push(entry.clone());
        assert!(!batch.projections_valid());
        batch.entries[0].current_job = None;
        assert!(batch.projections_valid());
        batch.entries[0].retired_record.as_mut().unwrap().id = Uuid::new_v4();
        assert!(!batch.projections_valid());
        entry.retired_record = None;
        entry.current_job.as_mut().unwrap().id = Uuid::new_v4();
        assert!(current_job(&entry, &empty).is_none());
    }
    #[test]
    fn batch_outcomes_are_keyed_and_unrelated_commands_do_not_replace_the_completion() {
        let mut view = ClientView::default();
        let key = Uuid::new_v4();
        let id = Uuid::new_v4();
        let create = Command::CreateBatch {
            text: "https://example.test/file".into(),
            name: "Review".into(),
            directory: "downloads".into(),
            idempotency_key: key,
        };
        view.complete_command(&create, Err("IPC timeout".into()));
        assert_eq!(
            view.last_batch.as_ref().unwrap().operation,
            BatchOperation::Create { key }
        );
        let failed_sequence = view.last_batch.as_ref().unwrap().completed_command;
        view.complete_command(&create, Ok(Reply::Batch(batch(id))));
        let completed = view.last_batch.as_ref().unwrap().completed_command;
        assert!(completed > failed_sequence);
        assert_eq!(
            view.last_batch
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .id,
            id
        );
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_batch.as_ref().unwrap().completed_command,
            completed
        );
        view.complete_command(
            &Command::InspectBatch { id },
            Ok(Reply::Batch(batch(Uuid::new_v4()))),
        );
        assert!(
            view.last_batch.as_ref().unwrap().result.is_err(),
            "a correlated RPC must still reference the selected batch"
        );
        let remove = Command::RemoveBatch {
            id,
            expected_revision: 4,
        };
        view.complete_command(&remove, Ok(Reply::BatchRemoved { id: Uuid::new_v4() }));
        assert!(view.last_batch.as_ref().unwrap().result.is_err());
        view.complete_command(&remove, Ok(Reply::BatchRemoved { id }));
        assert!(
            view.last_batch
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn batch_failures_preserve_exact_problems_without_interpreting_diagnostics() {
        use crate::batch::{BatchDirectory, BatchQueueOptions};
        let id = Uuid::new_v4();
        let key = Uuid::new_v4();
        let options = BatchQueueOptions {
            fields: None,
            configuration_stamp: None,
            patch: None,
            selection: crate::queues::Queue::general().selection(),
            priority: crate::queues::Priority::Normal,
            policy_override: None,
        };
        for command in [
            Command::CreateBatch {
                text: "https://example.test/file".into(),
                name: "Review".into(),
                directory: "downloads".into(),
                idempotency_key: key,
            },
            Command::CreateBatchToQueue {
                text: "https://example.test/file".into(),
                name: "Review".into(),
                directory: BatchDirectory::Inherited,
                idempotency_key: key,
                options: options.clone(),
            },
            Command::InspectBatch { id },
            Command::PatchBatch {
                id,
                expected_revision: 4,
                entries: vec![],
            },
            Command::SubmitBatch {
                id,
                expected_revision: 4,
                start_mode: crate::StartMode::Held,
            },
            Command::RemoveBatch {
                id,
                expected_revision: 4,
            },
            Command::ConfigureBatchQueue {
                id,
                expected_revision: 4,
                options,
                inherit_directory: true,
            },
        ] {
            let intent = serde_json::to_vec(&command).unwrap();
            for code in [
                "revision_conflict",
                "another_code",
                "profile_control_indeterminate",
                "schedule_indeterminate",
            ] {
                let mut problem = crate::Problem::new(
                    code,
                    "revision_conflict profile_control_indeterminate schedule_indeterminate are diagnostic text",
                    "Keep this captured intention and inspect the durable batch",
                );
                problem.abbreviated = true;
                let canonical = serde_json::to_vec(&problem).unwrap();
                let mut view = ClientView::default();
                view.complete_command(&command, Ok(Reply::Error(problem.clone())));
                let outcome = view.last_batch.as_ref().unwrap();
                let failure = outcome.result.as_ref().unwrap_err();
                assert_eq!(outcome.completed_command, 1);
                assert_eq!(Some(outcome.operation), batch_operation(&command));
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(
                    !failure.indeterminate,
                    "Explicit batch errors are definitive"
                );
                assert_eq!(
                    serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                    canonical
                );
                assert_eq!(failure.message, problem.to_string());
                assert_eq!(
                    view.command_error.as_deref(),
                    Some(failure.message.as_str())
                );
                assert_eq!(serde_json::to_vec(&command).unwrap(), intent);
            }
        }
    }
    #[test]
    fn lost_batch_response_stays_uncertain_through_reconnection_and_scoped_inspection() {
        let id = Uuid::new_v4();
        for command in [
            Command::SubmitBatch {
                id,
                expected_revision: 4,
                start_mode: crate::StartMode::Held,
            },
            Command::RemoveBatch {
                id,
                expected_revision: 4,
            },
        ] {
            let intent = serde_json::to_vec(&command).unwrap();
            let mut view = ClientView::default();
            let diagnostic = "revision_conflict in transport text; acceptance is unknown";
            view.complete_command(&command, Err(diagnostic.into()));
            let lost = view.last_batch.clone().unwrap();
            let failure = lost.result.as_ref().unwrap_err();
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none() && failure.code().is_none());
            assert_eq!(failure.message, diagnostic);
            assert_eq!(view.command_error.as_deref(), Some(diagnostic));
            assert!(!view.connected);
            let observed = Snapshot {
                batches: vec![crate::batch::BatchSummary {
                    id,
                    revision: 5,
                    name: "Review".into(),
                    entries: 0,
                    selected: 0,
                    accepted: 0,
                }],
                ..Default::default()
            };
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, lost.completed_command);
            view.complete_snapshot(Err("Local observation disconnected".into()));
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            view.complete_command(&Command::List, Ok(Reply::Snapshot(observed)));
            view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
            let retained = view.last_batch.as_ref().unwrap();
            assert_eq!(retained.completed_command, lost.completed_command);
            assert_eq!(retained.operation, lost.operation);
            assert_eq!(retained.result.as_ref().unwrap_err(), failure);
            view.complete_command(&Command::InspectBatch { id }, Ok(Reply::Batch(batch(id))));
            let inspected = view.last_batch.as_ref().unwrap();
            assert_eq!(inspected.operation, BatchOperation::Inspect { id });
            assert_ne!(inspected.operation, lost.operation);
            assert!(inspected.completed_command > lost.completed_command);
            assert!(inspected.result.is_ok());
            let inspection_sequence = inspected.completed_command;
            assert!(lost.result.as_ref().unwrap_err().indeterminate);
            assert_eq!(serde_json::to_vec(&command).unwrap(), intent);
            // Only this later explicit completion belongs to the mutation;
            // an observed summary or Inspect completion cannot acknowledge it.
            let exact = if matches!(&command, Command::RemoveBatch { .. }) {
                Reply::BatchRemoved { id }
            } else {
                Reply::Batch(batch(id))
            };
            view.complete_command(&command, Ok(exact));
            let confirmed = view.last_batch.as_ref().unwrap();
            assert_eq!(confirmed.operation, lost.operation);
            assert!(confirmed.completed_command > inspection_sequence);
            assert!(confirmed.result.is_ok());
        }
    }
    #[test]
    fn incompatible_batch_receipts_keep_local_uncertainty_without_accepting_projections() {
        use crate::batch::{BatchEntry, BatchJob};
        let id = Uuid::new_v4();
        let accepted_id = Uuid::new_v4();
        let mut invalid = batch(id);
        invalid.entries.push(BatchEntry {
            metalink: None,
            current_job: Some(BatchJob::from(&job(Uuid::new_v4()))),
            retired_record: None,
            placement: Default::default(),
            directory_origin: Default::default(),
            id: 1,
            name: "capture.bin".into(),
            source: "https://example.test".into(),
            destination: "capture.bin".into(),
            selected: true,
            job_id: Some(accepted_id),
            problem: None,
            duplicates: vec![],
            total: None,
        });
        assert!(!invalid.projections_valid());
        let command = Command::InspectBatch { id };
        for reply in [
            Reply::Batch(invalid),
            Reply::Batch(batch(Uuid::new_v4())),
            Reply::BatchRemoved { id },
            Reply::Accepted,
        ] {
            let mut view = ClientView::default();
            view.complete_command(&command, Ok(reply));
            let outcome = view.last_batch.as_ref().unwrap();
            let failure = outcome.result.as_ref().unwrap_err();
            assert_eq!(outcome.operation, BatchOperation::Inspect { id });
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none() && failure.code().is_none());
            assert_eq!(
                view.command_error.as_deref(),
                Some(failure.message.as_str())
            );
            let sequence = outcome.completed_command;
            let retained_failure = failure.clone();
            view.complete_snapshot(Ok(Reply::Snapshot(Snapshot::default())));
            assert_eq!(
                view.last_batch.as_ref().unwrap().completed_command,
                sequence
            );
            assert_eq!(
                view.last_batch
                    .as_ref()
                    .unwrap()
                    .result
                    .as_ref()
                    .unwrap_err(),
                &retained_failure
            );
            view.complete_command(&command, Ok(Reply::Batch(batch(id))));
            let recovered = view.last_batch.as_ref().unwrap();
            assert_eq!(recovered.operation, BatchOperation::Inspect { id });
            assert!(recovered.completed_command > sequence);
            assert_eq!(recovered.result.as_ref().unwrap().as_ref().unwrap().id, id);
        }
    }
    #[test]
    fn configured_batch_creation_and_queue_updates_keep_key_revision_and_sequence_identity() {
        use crate::batch::{BatchDirectory, BatchQueueOptions};
        use crate::queues::{Priority, Queue};
        let mut view = ClientView::default();
        let key = Uuid::new_v4();
        let id = Uuid::new_v4();
        let options = BatchQueueOptions {
            fields: None,
            configuration_stamp: None,
            patch: None,
            selection: Queue::general().selection(),
            priority: Priority::Normal,
            policy_override: None,
        };
        let create = Command::CreateBatchToQueue {
            text: "https://example.test/a?private=fixture".into(),
            directory: BatchDirectory::Inherited,
            name: "Review".into(),
            idempotency_key: key,
            options: options.clone(),
        };
        view.complete_command(&create, Err("IPC timeout".into()));
        assert_eq!(
            view.last_batch.as_ref().unwrap().operation,
            BatchOperation::Create { key }
        );
        view.complete_command(&create, Ok(Reply::Batch(batch(id))));
        let create_sequence = view.last_batch.as_ref().unwrap().completed_command;
        let configure = Command::ConfigureBatchQueue {
            id,
            expected_revision: 3,
            options,
            inherit_directory: true,
        };
        view.complete_command(&configure, Ok(Reply::Batch(batch(Uuid::new_v4()))));
        assert!(view.last_batch.as_ref().unwrap().result.is_err());
        assert_eq!(
            view.last_batch.as_ref().unwrap().operation,
            BatchOperation::ConfigureQueue { id, revision: 3 }
        );
        view.complete_command(&configure, Ok(Reply::Batch(batch(id))));
        let completed = view.last_batch.as_ref().unwrap();
        assert!(completed.completed_command > create_sequence);
        assert_eq!(completed.result.as_ref().unwrap().as_ref().unwrap().id, id);
        let sequence = completed.completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_batch.as_ref().unwrap().completed_command,
            sequence
        );
        assert!(
            serde_json::to_string(&configure)
                .unwrap()
                .contains("configure_batch_queue")
        );
        assert!(
            serde_json::from_str::<Command>(&serde_json::to_string(&configure).unwrap()).is_ok()
        );
    }
    #[test]
    fn add_completion_correlates_key_and_sequence_even_when_job_id_repeats() {
        let key = Uuid::new_v4();
        let id = Uuid::new_v4();
        let mut view = ClientView::default();
        view.complete_command(&add(key), Ok(Reply::Job(job(id))));
        let first = view.last_add.clone().unwrap();
        assert_eq!(first.idempotency_key, key);
        assert_eq!(first.result, Ok(crate::library::AddAcceptance::Job(id)));
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_add.as_ref().unwrap().completed_command,
            first.completed_command
        );
        view.complete_command(&add(key), Ok(Reply::Job(job(id))));
        let replay = view.last_add.unwrap();
        assert_eq!(replay.result, first.result);
        assert_eq!(replay.idempotency_key, key);
        assert!(replay.completed_command > first.completed_command);
    }
    #[test]
    fn add_failures_preserve_exact_remote_problems_and_never_classify_diagnostic_text() {
        for code in [
            "invalid_url",
            "another_code",
            "profile_control_indeterminate",
            "schedule_indeterminate",
        ] {
            let key = Uuid::new_v4();
            let mut view = ClientView::default();
            let mut problem = crate::Problem::new(
                code,
                "invalid_url profile_control_indeterminate schedule_indeterminate are diagnostic text",
                "Keep this intention and review the input",
            );
            problem.abbreviated = true;
            let canonical = serde_json::to_vec(&problem).unwrap();
            view.complete_command(&add(key), Ok(Reply::Error(problem.clone())));
            let outcome = view.last_add.as_ref().unwrap();
            let failure = outcome.result.as_ref().unwrap_err();
            assert_eq!(outcome.idempotency_key, key);
            assert_eq!(failure.problem.as_ref(), Some(&problem));
            assert_eq!(failure.code(), Some(code));
            assert!(
                !failure.indeterminate,
                "Add has no indeterminate server code"
            );
            assert_eq!(
                serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                canonical
            );
            assert_eq!(failure.message, problem.to_string());
            assert_eq!(
                view.command_error.as_deref(),
                Some(failure.message.as_str())
            );
        }
    }
    #[test]
    fn lost_add_ack_survives_snapshot_reconnection_and_does_not_ack_an_unrelated_key() {
        let key = Uuid::new_v4();
        let command = add(key);
        let intent_before = serde_json::to_vec(&command).unwrap();
        let diagnostic = "invalid_url profile_control_indeterminate in a transport diagnostic";
        let mut view = ClientView::default();
        view.complete_command(&command, Err(diagnostic.into()));
        let lost = view.last_add.clone().unwrap();
        let failure = lost.result.as_ref().unwrap_err();
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none());
        assert!(failure.code().is_none());
        assert_eq!(failure.message, diagnostic);
        assert!(!view.connected);
        let completed_before = view.completed_commands;
        let observed_job = job(Uuid::new_v4());
        view.complete_snapshot(Ok(Reply::Snapshot(Snapshot {
            jobs: vec![observed_job.clone()],
            ..Default::default()
        })));
        assert!(view.connected);
        assert_eq!(view.completed_commands, completed_before);
        assert_eq!(view.last_add.as_ref().unwrap().result, lost.result);
        assert_eq!(
            view.last_add.as_ref().unwrap().completed_command,
            lost.completed_command
        );
        view.complete_command(
            &Command::Inspect {
                id: observed_job.id,
            },
            Ok(Reply::Job(observed_job.clone())),
        );
        assert_eq!(view.last_add.as_ref().unwrap().result, lost.result);
        let other_key = Uuid::new_v4();
        view.complete_command(&add(other_key), Ok(Reply::Job(observed_job.clone())));
        let unrelated = view.last_add.as_ref().unwrap();
        assert_eq!(unrelated.idempotency_key, other_key);
        assert_ne!(unrelated.idempotency_key, lost.idempotency_key);
        assert!(unrelated.completed_command > lost.completed_command);
        assert_eq!(
            unrelated.result,
            Ok(crate::library::AddAcceptance::Job(observed_job.id))
        );
        assert_eq!(lost.idempotency_key, key);
        assert!(lost.result.as_ref().unwrap_err().indeterminate);
        assert_eq!(serde_json::to_vec(&command).unwrap(), intent_before);
    }
    #[test]
    fn malformed_add_replies_and_invalid_retirement_receipts_cannot_confirm_acceptance() {
        let key = Uuid::new_v4();
        let invalid = crate::library::RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 3,
            revision: 3,
            sequence: 1,
        };
        assert!(!invalid.matches(invalid.id, invalid.previous_revision));
        for reply in [
            Reply::Accepted,
            Reply::Snapshot(Snapshot::default()),
            Reply::RetiredRecord(invalid),
        ] {
            let mut view = ClientView::default();
            view.complete_command(&add(key), Ok(reply));
            let outcome = view.last_add.as_ref().unwrap();
            let failure = outcome.result.as_ref().unwrap_err();
            assert_eq!(outcome.idempotency_key, key);
            assert!(failure.indeterminate);
            assert!(failure.code().is_none());
            assert!(failure.problem.is_none());
            assert_eq!(
                view.command_error.as_deref(),
                Some(failure.message.as_str())
            );
            let retained = outcome.clone();
            view.complete_snapshot(Ok(Reply::Snapshot(Snapshot::default())));
            assert_eq!(
                view.last_add.as_ref().unwrap().completed_command,
                retained.completed_command
            );
            assert_eq!(view.last_add.as_ref().unwrap().result, retained.result);
        }
    }
    #[test]
    fn queue_failures_preserve_exact_problems_without_parsing_diagnostic_codes() {
        use crate::queues::Queue;
        let id = Uuid::new_v4();
        let key = Uuid::new_v4();
        let queue = Queue::general();
        for command in [
            Command::CreateQueue {
                config: queue.config.clone(),
                idempotency_key: key,
            },
            Command::PatchQueue {
                id,
                expected_revision: 3,
                config: queue.config.clone(),
            },
            Command::RemoveQueue {
                id,
                expected_revision: 3,
            },
        ] {
            let intent = serde_json::to_vec(&command).unwrap();
            for code in [
                "revision_conflict",
                "another_code",
                "profile_control_indeterminate",
                "schedule_indeterminate",
            ] {
                let mut problem = crate::Problem::new(
                    code,
                    "revision_conflict profile_control_indeterminate schedule_indeterminate are diagnostic text",
                    "Keep the queue edit and explicitly inspect its current revision",
                );
                problem.abbreviated = true;
                let canonical = serde_json::to_vec(&problem).unwrap();
                let mut view = ClientView::default();
                view.complete_command(&command, Ok(Reply::Error(problem.clone())));
                let outcome = view.last_queue.as_ref().unwrap();
                let failure = outcome.result.as_ref().unwrap_err();
                assert_eq!(outcome.completed_command, 1);
                assert_eq!(Some(outcome.operation), queue_operation(&command));
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(
                    !failure.indeterminate,
                    "Explicit queue errors are definitive"
                );
                assert_eq!(
                    serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                    canonical
                );
                assert_eq!(failure.message, problem.to_string());
                assert_eq!(
                    view.command_error.as_deref(),
                    Some(failure.message.as_str())
                );
                assert_eq!(serde_json::to_vec(&command).unwrap(), intent);
            }
        }
    }
    #[test]
    fn lost_queue_creation_keeps_its_key_through_snapshot_reconnection_and_another_key() {
        use crate::queues::{Queue, QueueOperation};
        let key = Uuid::new_v4();
        let mut queue = Queue::general();
        queue.id = Uuid::new_v4();
        let command = Command::CreateQueue {
            config: queue.config.clone(),
            idempotency_key: key,
        };
        let intent = serde_json::to_vec(&command).unwrap();
        let diagnostic = "revision_conflict in transport text; acceptance is unknown";
        let mut view = ClientView::default();
        view.complete_command(&command, Err(diagnostic.into()));
        let lost = view.last_queue.clone().unwrap();
        let failure = lost.result.as_ref().unwrap_err();
        assert_eq!(lost.operation, QueueOperation::Create { key });
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none() && failure.code().is_none());
        assert_eq!(failure.message, diagnostic);
        assert_eq!(view.command_error.as_deref(), Some(diagnostic));
        assert!(!view.connected);
        let observed = Snapshot {
            queues: vec![crate::queues::QueueSummary {
                resolved: None,
                queue: queue.clone(),
                active: 0,
                waiting: 0,
                held: 0,
                effective_policy: queue.effective_policy(),
                policy_origin: queue.policy_origin(),
            }],
            ..Default::default()
        };
        view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
        assert!(view.connected && view.snapshot_current());
        assert_eq!(view.completed_commands, lost.completed_command);
        view.complete_snapshot(Err("Local observation disconnected".into()));
        view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
        view.complete_command(&Command::List, Ok(Reply::Snapshot(observed)));
        view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
        let retained = view.last_queue.as_ref().unwrap();
        assert_eq!(retained.completed_command, lost.completed_command);
        assert_eq!(retained.operation, lost.operation);
        assert_eq!(retained.result.as_ref().unwrap_err(), failure);
        let other_key = Uuid::new_v4();
        view.complete_command(
            &Command::CreateQueue {
                config: queue.config.clone(),
                idempotency_key: other_key,
            },
            Ok(Reply::Queue(queue.clone())),
        );
        let unrelated = view.last_queue.as_ref().unwrap();
        assert_eq!(
            unrelated.operation,
            QueueOperation::Create { key: other_key }
        );
        assert_ne!(unrelated.operation, lost.operation);
        assert_eq!(unrelated.result.as_ref().unwrap().as_ref(), Some(&queue));
        assert!(unrelated.completed_command > lost.completed_command);
        let unrelated_sequence = unrelated.completed_command;
        assert_eq!(serde_json::to_vec(&command).unwrap(), intent);
        assert!(lost.result.as_ref().unwrap_err().indeterminate);
        // Only this explicit completion is scoped to the original captured key;
        // neither matching visible values nor the other key acknowledges it.
        view.complete_command(&command, Ok(Reply::Queue(queue.clone())));
        let exact = view.last_queue.as_ref().unwrap();
        assert_eq!(exact.operation, lost.operation);
        assert!(exact.completed_command > unrelated_sequence);
        assert_eq!(exact.result.as_ref().unwrap().as_ref(), Some(&queue));
    }
    #[test]
    fn incompatible_queue_receipts_keep_identity_and_local_uncertainty_until_exact_completion() {
        use crate::queues::Queue;
        let mut queue = Queue::general();
        queue.id = Uuid::new_v4();
        queue.revision = 4;
        let mut other = queue.clone();
        other.id = Uuid::new_v4();
        let patch = Command::PatchQueue {
            id: queue.id,
            expected_revision: 3,
            config: queue.config.clone(),
        };
        let remove = Command::RemoveQueue {
            id: queue.id,
            expected_revision: 3,
        };
        for (command, reply) in [
            (patch.clone(), Reply::Queue(other.clone())),
            (patch, Reply::QueueRemoved { id: queue.id }),
            (remove.clone(), Reply::QueueRemoved { id: other.id }),
            (remove, Reply::Queue(queue.clone())),
            (
                Command::CreateQueue {
                    config: queue.config.clone(),
                    idempotency_key: Uuid::new_v4(),
                },
                Reply::Accepted,
            ),
        ] {
            let mut view = ClientView::default();
            view.complete_command(&command, Ok(reply));
            let outcome = view.last_queue.as_ref().unwrap();
            let failure = outcome.result.as_ref().unwrap_err();
            assert_eq!(Some(outcome.operation), queue_operation(&command));
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none() && failure.code().is_none());
            assert_eq!(
                view.command_error.as_deref(),
                Some(failure.message.as_str())
            );
            let sequence = outcome.completed_command;
            let retained_failure = failure.clone();
            view.complete_snapshot(Ok(Reply::Snapshot(Snapshot {
                queues: vec![crate::queues::QueueSummary {
                    resolved: None,
                    queue: queue.clone(),
                    active: 0,
                    waiting: 0,
                    held: 0,
                    effective_policy: queue.effective_policy(),
                    policy_origin: queue.policy_origin(),
                }],
                ..Default::default()
            })));
            assert_eq!(
                view.last_queue.as_ref().unwrap().completed_command,
                sequence
            );
            assert_eq!(
                view.last_queue
                    .as_ref()
                    .unwrap()
                    .result
                    .as_ref()
                    .unwrap_err(),
                &retained_failure
            );
            let exact_reply = if matches!(&command, Command::RemoveQueue { .. }) {
                Reply::QueueRemoved { id: queue.id }
            } else {
                Reply::Queue(queue.clone())
            };
            view.complete_command(&command, Ok(exact_reply));
            let recovered = view.last_queue.as_ref().unwrap();
            assert_eq!(Some(recovered.operation), queue_operation(&command));
            assert!(recovered.completed_command > sequence);
            assert!(recovered.result.is_ok());
        }
    }
    #[test]
    fn queue_outcomes_keep_operation_identity_and_configured_add_uses_the_same_ack_contract() {
        use crate::queues::*;
        let mut view = ClientView::default();
        let key = Uuid::new_v4();
        let queue = Queue::general();
        let create = Command::CreateQueue {
            config: queue.config.clone(),
            idempotency_key: key,
        };
        view.complete_command(&create, Err("IPC timeout".into()));
        assert_eq!(
            view.last_queue.as_ref().unwrap().operation,
            QueueOperation::Create { key }
        );
        view.complete_command(&create, Ok(Reply::Queue(queue.clone())));
        let sequence = view.last_queue.as_ref().unwrap().completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_queue.as_ref().unwrap().completed_command,
            sequence
        );
        let patch = Command::PatchQueue {
            id: queue.id,
            expected_revision: 1,
            config: queue.config.clone(),
        };
        let mut unrelated = queue.clone();
        unrelated.id = Uuid::new_v4();
        view.complete_command(&patch, Ok(Reply::Queue(unrelated)));
        assert!(view.last_queue.as_ref().unwrap().result.is_err());
        let remove = Command::RemoveQueue {
            id: queue.id,
            expected_revision: 1,
        };
        view.complete_command(&remove, Ok(Reply::QueueRemoved { id: Uuid::new_v4() }));
        assert!(view.last_queue.as_ref().unwrap().result.is_err());
        view.complete_command(&remove, Ok(Reply::QueueRemoved { id: queue.id }));
        assert!(
            view.last_queue
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .is_none()
        );
        let configured = Command::AddToQueue {
            start_mode: crate::StartMode::Held,
            url: "https://example.test/file?private=fixture".into(),
            idempotency_key: key,
            expected_sha256: None,
            options: QueueAddOptions {
                fields: None,
                configuration_stamp: None,
                selection: queue.selection(),
                priority: Priority::Normal,
                destination: QueueDestination::Inherited {
                    name: "file.bin".into(),
                },
                policy_override: None,
            },
        };
        let id = Uuid::new_v4();
        view.complete_command(&configured, Ok(Reply::Job(job(id))));
        assert_eq!(view.last_add.as_ref().unwrap().idempotency_key, key);
        assert_eq!(
            view.last_add.as_ref().unwrap().result,
            Ok(crate::library::AddAcceptance::Job(id))
        );
        let mut problem = crate::Problem::new(
            "queue_revision_conflict",
            "Keep this configured intention",
            "Refresh the queue before a new request",
        );
        problem.abbreviated = true;
        view.complete_command(&configured, Ok(Reply::Error(problem.clone())));
        let failure = view.last_add.as_ref().unwrap().result.as_ref().unwrap_err();
        assert_eq!(failure.problem.as_ref(), Some(&problem));
        assert!(!failure.indeterminate);
        view.complete_command(&configured, Ok(Reply::Accepted));
        assert!(
            view.last_add
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .indeterminate
        );
    }
    #[test]
    fn ambiguous_and_rejected_adds_keep_the_original_key_and_unrelated_replies_do_not_ack_them() {
        let key = Uuid::new_v4();
        let mut view = ClientView::default();
        view.complete_command(&add(key), Err("IPC timeout".into()));
        assert_eq!(view.last_add.as_ref().unwrap().idempotency_key, key);
        assert_eq!(
            view.last_add.as_ref().unwrap().result,
            Err(crate::controls::ControlFailure::transport("IPC timeout"))
        );
        let sequence = view.last_add.as_ref().unwrap().completed_command;
        view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
        assert_eq!(view.last_add.as_ref().unwrap().completed_command, sequence);
        view.complete_command(
            &add(key),
            Ok(Reply::Error(crate::Problem::new(
                "invalid_url",
                "Invalid URL",
                "Edit the URL",
            ))),
        );
        assert_eq!(view.last_add.as_ref().unwrap().idempotency_key, key);
        assert_eq!(
            view.last_add
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .code(),
            Some("invalid_url")
        );
        assert!(view.last_add.as_ref().unwrap().completed_command > sequence);
        view.complete_command(&add(key), Ok(Reply::Accepted));
        assert!(
            view.last_add
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err()
                .message
                .contains("Unexpected Add response")
        );
        assert!(view.command_error.is_some());
    }

    fn library_cases() -> [(Command, Reply); 4] {
        use crate::library::{
            ArtifactTarget, LibraryEntry, LibraryPage, LibraryQuery, RetiredRecord,
        };
        let id = Uuid::new_v4();
        let revision = (1u64 << 53) + 1;
        let mut record = job(id);
        record.revision = revision;
        record.state = JobState::Completed;
        let request_id = Uuid::new_v4();
        let query = LibraryQuery::default();
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision,
            total: 1,
            entries: vec![LibraryEntry {
                job: record.clone(),
                ordinal: revision - 1,
                recorded_at: None,
                can_open: false,
                can_retire: true,
            }],
            offset: 0,
            older: None,
            newer: None,
            retired_record: None,
        };
        assert!(page.matches(request_id, &query));
        let destination = if cfg!(windows) {
            PathBuf::from(r"C:\fixture\retained.bin")
        } else {
            PathBuf::from("/fixture/retained.bin")
        };
        [
            (Command::Inspect { id }, Reply::Job(record)),
            (
                Command::ListLibrary { request_id, query },
                Reply::Library(page),
            ),
            (
                Command::RetireRecord {
                    id,
                    expected_revision: revision,
                },
                Reply::RetiredRecord(RetiredRecord {
                    id,
                    previous_revision: revision,
                    revision: revision + 1,
                    sequence: revision + 2,
                }),
            ),
            (
                Command::ArtifactTarget {
                    id,
                    expected_revision: revision,
                },
                Reply::ArtifactTarget(ArtifactTarget {
                    id,
                    revision,
                    destination,
                    published: true,
                    identity: None,
                    length: Some(9),
                }),
            ),
        ]
    }

    fn library_failure<'a>(view: &'a ClientView, command: &Command) -> (u64, &'a ControlFailure) {
        match command {
            Command::Inspect { id } => {
                let outcome = view.last_inspection.as_ref().unwrap();
                assert_eq!(outcome.id, *id);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            Command::ListLibrary { request_id, .. } => {
                let outcome = view.last_library.as_ref().unwrap();
                assert_eq!(outcome.request_id, *request_id);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            Command::RetireRecord {
                id,
                expected_revision,
            } => {
                let outcome = view.last_retirement.as_ref().unwrap();
                assert_eq!(outcome.id, *id);
                assert_eq!(outcome.expected_revision, *expected_revision);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            Command::ArtifactTarget {
                id,
                expected_revision,
            } => {
                let outcome = view.last_artifact.as_ref().unwrap();
                assert_eq!(outcome.id, *id);
                assert_eq!(outcome.expected_revision, *expected_revision);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            _ => panic!("test covers the four Library/inspection outcomes"),
        }
    }
    fn library_success_sequence(view: &ClientView, command: &Command) -> u64 {
        match command {
            Command::Inspect { .. } => {
                let outcome = view.last_inspection.as_ref().unwrap();
                assert!(outcome.result.is_ok());
                outcome.completed_command
            }
            Command::ListLibrary { .. } => {
                let outcome = view.last_library.as_ref().unwrap();
                assert!(outcome.result.is_ok());
                outcome.completed_command
            }
            Command::RetireRecord { .. } => {
                let outcome = view.last_retirement.as_ref().unwrap();
                assert!(outcome.result.is_ok());
                outcome.completed_command
            }
            Command::ArtifactTarget { .. } => {
                let outcome = view.last_artifact.as_ref().unwrap();
                assert!(outcome.result.is_ok());
                outcome.completed_command
            }
            _ => panic!("test covers the four Library/inspection outcomes"),
        }
    }
    #[test]
    fn library_failures_keep_full_public_problem_and_never_parse_diagnostic_codes() {
        let prefix = "library_cursor_stale profile_control_indeterminate schedule_indeterminate ";
        let message = prefix.to_owned() + &"m".repeat(512 - prefix.len());
        let action = "a".repeat(512);
        for (command, _) in library_cases() {
            for code in [
                "library_cursor_stale",
                "another_code",
                "profile_control_indeterminate",
                "schedule_indeterminate",
            ] {
                let mut problem = crate::Problem::new(code, &message, &action);
                problem.abbreviated = true;
                let canonical = serde_json::to_vec(&problem).unwrap();
                let intention = serde_json::to_vec(&command).unwrap();
                let mut view = ClientView::default();
                view.complete_command(&command, Ok(Reply::Error(problem.clone())));
                let (sequence, failure) = library_failure(&view, &command);
                assert_eq!(sequence, 1);
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(
                    !failure.indeterminate,
                    "These handlers have no indeterminate server code"
                );
                assert_eq!(failure.problem.as_ref().unwrap().message.len(), 512);
                assert_eq!(failure.problem.as_ref().unwrap().action.len(), 512);
                assert_eq!(
                    serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                    canonical
                );
                assert_eq!(
                    view.command_error.as_deref(),
                    Some(failure.message.as_str())
                );
                assert_eq!(serde_json::to_vec(&command).unwrap(), intention);
            }
        }
    }
    #[test]
    fn lost_library_responses_survive_observation_and_reconnection_without_command_ack() {
        for (command, exact) in library_cases() {
            let intention = serde_json::to_vec(&command).unwrap();
            let mut view = ClientView::default();
            let diagnostic =
                "library_cursor_stale in a transport diagnostic; completion is unknown";
            view.complete_command(&command, Err(diagnostic.into()));
            let (sequence, failure) = library_failure(&view, &command);
            let lost = failure.clone();
            assert!(lost.indeterminate);
            assert!(lost.code().is_none() && lost.problem.is_none());
            assert_eq!(lost.message, diagnostic);
            assert!(!view.connected);
            let mut observed = Snapshot::default();
            if let Reply::Job(job) = &exact {
                observed.jobs.push(job.clone());
                observed.catalog.total = 1;
                observed.catalog.resident = 1;
            }
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, sequence);
            view.complete_snapshot(Err("Local observation disconnected".into()));
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            view.complete_command(&Command::List, Ok(Reply::Snapshot(observed)));
            view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
            let (retained_sequence, retained) = library_failure(&view, &command);
            assert_eq!(retained_sequence, sequence);
            assert_eq!(retained, &lost);
            assert_eq!(serde_json::to_vec(&command).unwrap(), intention);
            // Only a later explicit completion belongs to the captured command.
            view.complete_command(&command, Ok(exact));
            assert!(library_success_sequence(&view, &command) > sequence);
        }
    }
    #[test]
    fn foreign_library_receipts_and_large_integer_cas_never_establish_success() {
        for (command, exact) in library_cases() {
            let encoded = serde_json::to_vec(&command).unwrap();
            let decoded: Command = serde_json::from_slice(&encoded).unwrap();
            assert_eq!(serde_json::to_vec(&decoded).unwrap(), encoded);
            let wrong = match &exact {
                Reply::Job(record) => {
                    let mut record = record.clone();
                    record.id = Uuid::new_v4();
                    Reply::Job(record)
                }
                Reply::Library(page) => {
                    let mut page = page.clone();
                    page.request_id = Uuid::new_v4();
                    Reply::Library(page)
                }
                Reply::RetiredRecord(receipt) => {
                    assert!(receipt.previous_revision > (1u64 << 53));
                    let mut receipt = receipt.clone();
                    receipt.previous_revision -= 1;
                    receipt.revision -= 1;
                    Reply::RetiredRecord(receipt)
                }
                Reply::ArtifactTarget(target) => {
                    assert!(target.revision > (1u64 << 53));
                    let mut target = target.clone();
                    target.revision -= 1;
                    Reply::ArtifactTarget(target)
                }
                _ => unreachable!("four exact replies"),
            };
            let mut view = ClientView::default();
            view.complete_command(&command, Ok(wrong));
            let (sequence, failure) = library_failure(&view, &command);
            let retained = failure.clone();
            assert!(retained.indeterminate);
            assert!(retained.problem.is_none() && retained.code().is_none());
            assert_eq!(
                view.command_error.as_deref(),
                Some(retained.message.as_str())
            );
            view.complete_snapshot(Ok(Reply::Snapshot(Snapshot::default())));
            assert_eq!(library_failure(&view, &command), (sequence, &retained));
            view.complete_command(&command, Ok(exact));
            assert!(library_success_sequence(&view, &command) > sequence);
        }
    }
    #[test]
    fn library_pages_and_retirement_ack_keep_scope_identity_and_exact_revision() {
        use crate::library::*;
        let request_id = Uuid::new_v4();
        let id = Uuid::new_v4();
        let query = LibraryQuery::default();
        let command = Command::ListLibrary {
            request_id,
            query: query.clone(),
        };
        let mut completed = job(id);
        completed.state = JobState::Completed;
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 3,
            total: 1,
            entries: vec![LibraryEntry {
                job: completed,
                ordinal: 8,
                recorded_at: None,
                can_open: false,
                can_retire: true,
            }],
            offset: 0,
            older: None,
            newer: None,
            retired_record: None,
        };
        let mut view = ClientView::default();
        view.complete_command(&command, Ok(Reply::Library(page.clone())));
        assert!(view.last_library.as_ref().unwrap().result.is_ok());
        let mut invalid = page.clone();
        invalid.request_id = Uuid::new_v4();
        view.complete_command(&command, Ok(Reply::Library(invalid)));
        assert!(view.last_library.as_ref().unwrap().result.is_err());
        let mut invalid = page.clone();
        invalid.query.filter = LibraryFilter::History;
        view.complete_command(&command, Ok(Reply::Library(invalid)));
        assert!(view.last_library.as_ref().unwrap().result.is_err());
        let mut invalid = page.clone();
        invalid.entries.push(invalid.entries[0].clone());
        view.complete_command(&command, Ok(Reply::Library(invalid)));
        assert!(view.last_library.as_ref().unwrap().result.is_err());
        let mut invalid = page.clone();
        invalid.entries[0].job.state = JobState::Transferring;
        view.complete_command(&command, Ok(Reply::Library(invalid)));
        assert!(view.last_library.as_ref().unwrap().result.is_err());
        let receipt = RetiredRecord {
            id,
            previous_revision: 4,
            revision: 5,
            sequence: 17,
        };
        let lookup_query = LibraryQuery {
            search: id.to_string(),
            ..LibraryQuery::default()
        };
        let lookup_command = Command::ListLibrary {
            request_id,
            query: lookup_query.clone(),
        };
        let mut receipt_page = LibraryPage {
            request_id,
            query: lookup_query,
            revision: 5,
            total: 0,
            entries: vec![],
            offset: 0,
            older: None,
            newer: None,
            retired_record: Some(receipt.clone()),
        };
        view.complete_command(&lookup_command, Ok(Reply::Library(receipt_page.clone())));
        assert_eq!(
            view.last_library
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap()
                .retired_record,
            Some(receipt.clone())
        );
        receipt_page.retired_record.as_mut().unwrap().id = Uuid::new_v4();
        view.complete_command(&lookup_command, Ok(Reply::Library(receipt_page)));
        assert!(view.last_library.as_ref().unwrap().result.is_err());
        let retire = Command::RetireRecord {
            id,
            expected_revision: 4,
        };
        for wrong in [
            RetiredRecord {
                id: Uuid::new_v4(),
                ..receipt.clone()
            },
            RetiredRecord {
                revision: 4,
                ..receipt.clone()
            },
            RetiredRecord {
                revision: 6,
                ..receipt.clone()
            },
            RetiredRecord {
                sequence: 0,
                ..receipt.clone()
            },
        ] {
            view.complete_command(&retire, Ok(Reply::RetiredRecord(wrong)));
            assert!(view.last_retirement.as_ref().unwrap().result.is_err());
        }
        view.complete_command(&retire, Ok(Reply::RetiredRecord(receipt.clone())));
        assert_eq!(
            view.last_retirement.as_ref().unwrap().result,
            Ok(receipt.clone())
        );
        let retirement_seq = view.last_retirement.as_ref().unwrap().completed_command;
        let page_seq = view.last_library.as_ref().unwrap().completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_retirement.as_ref().unwrap().completed_command,
            retirement_seq
        );
        assert_eq!(
            view.last_library.as_ref().unwrap().completed_command,
            page_seq
        );
        view.complete_command(
            &retire,
            Err("IPC timeout; inspect this UUID before retrying".into()),
        );
        assert!(view.last_retirement.as_ref().unwrap().result.is_err());
        let key = Uuid::new_v4();
        view.complete_command(&add(key), Ok(Reply::RetiredRecord(receipt.clone())));
        assert_eq!(
            view.last_add.as_ref().unwrap().result,
            Ok(AddAcceptance::Retired(receipt))
        );
        assert_eq!(view.last_add.as_ref().unwrap().idempotency_key, key);
    }

    #[test]
    fn artifact_target_ack_requires_the_requested_job_and_revision_and_redacts_location() {
        use crate::library::ArtifactTarget;
        let directory = tempfile::tempdir().unwrap();
        let id = Uuid::new_v4();
        let target = ArtifactTarget {
            id,
            revision: 3,
            destination: directory.path().join("private-file.txt"),
            published: true,
            identity: None,
            length: Some(5),
        };
        assert!(!format!("{target:?}").contains("private-file"));
        let command = Command::ArtifactTarget {
            id,
            expected_revision: 3,
        };
        let mut view = ClientView::default();
        for wrong in [
            ArtifactTarget {
                id: Uuid::new_v4(),
                ..target.clone()
            },
            ArtifactTarget {
                revision: 4,
                ..target.clone()
            },
            ArtifactTarget {
                destination: PathBuf::from("relative.txt"),
                ..target.clone()
            },
        ] {
            view.complete_command(&command, Ok(Reply::ArtifactTarget(wrong)));
            assert!(view.last_artifact.as_ref().unwrap().result.is_err());
        }
        view.complete_command(&command, Ok(Reply::Accepted));
        assert!(view.last_artifact.as_ref().unwrap().result.is_err());
        view.complete_command(&command, Ok(Reply::ArtifactTarget(target.clone())));
        assert_eq!(view.last_artifact.as_ref().unwrap().result, Ok(target));
        let sequence = view.last_artifact.as_ref().unwrap().completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        assert_eq!(
            view.last_artifact.as_ref().unwrap().completed_command,
            sequence
        );
    }

    fn resource_policy_failure(view: &ClientView, quota_edit: bool) -> (u64, u64, &ControlFailure) {
        if quota_edit {
            let outcome = view.last_storage_quotas.as_ref().unwrap();
            (
                outcome.completed_command,
                outcome.expected_revision,
                outcome.result.as_ref().unwrap_err(),
            )
        } else {
            let outcome = view.last_limits.as_ref().unwrap();
            (
                outcome.completed_command,
                outcome.expected_revision,
                outcome.result.as_ref().unwrap_err(),
            )
        }
    }

    #[test]
    fn resource_policy_rejections_retain_exact_problem_without_interpreting_diagnostics() {
        for (quota_edit, command) in [
            (
                false,
                Command::SetLimits {
                    limits: Default::default(),
                    expected_revision: 7,
                },
            ),
            (
                true,
                Command::SetStorageQuotas {
                    quotas: Default::default(),
                    expected_revision: 7,
                },
            ),
        ] {
            for code in [
                "revision_conflict",
                "another_code",
                "profile_control_indeterminate",
                "schedule_indeterminate",
            ] {
                let mut view = ClientView::default();
                let mut problem = crate::Problem::new(
                    code,
                    "revision_conflict profile_control_indeterminate schedule_indeterminate are diagnostic text",
                    "Keep the edited limits and explicitly review the observed revision",
                );
                problem.abbreviated = true;
                let canonical = serde_json::to_vec(&problem).unwrap();
                let original_command = serde_json::to_vec(&command).unwrap();
                view.complete_command(&command, Ok(Reply::Error(problem.clone())));
                let (sequence, expected_revision, failure) =
                    resource_policy_failure(&view, quota_edit);
                assert_eq!(sequence, 1);
                assert_eq!(expected_revision, 7);
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(
                    !failure.indeterminate,
                    "These mutations have no indeterminate server code"
                );
                assert_eq!(
                    serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                    canonical
                );
                assert_eq!(failure.message, problem.to_string());
                assert_eq!(
                    view.command_error.as_deref(),
                    Some(failure.message.as_str())
                );
                assert_eq!(serde_json::to_vec(&command).unwrap(), original_command);
                assert_eq!(view.last_limits.is_none(), quota_edit);
                assert_eq!(view.last_storage_quotas.is_none(), !quota_edit);
            }
        }
    }

    #[test]
    fn lost_resource_policy_response_stays_unknown_through_snapshot_reconnection() {
        for (quota_edit, command, exact_reply) in [
            (
                false,
                Command::SetLimits {
                    limits: Default::default(),
                    expected_revision: 7,
                },
                Reply::Limits {
                    limits: Default::default(),
                    revision: 8,
                },
            ),
            (
                true,
                Command::SetStorageQuotas {
                    quotas: Default::default(),
                    expected_revision: 7,
                },
                Reply::StorageQuotas {
                    quotas: Default::default(),
                    revision: 8,
                },
            ),
        ] {
            let mut view = ClientView::default();
            let original_command = serde_json::to_vec(&command).unwrap();
            let diagnostic = "revision_conflict in transport text; acceptance is unknown";
            view.complete_command(&command, Err(diagnostic.into()));
            let (sequence, expected_revision, failure) = resource_policy_failure(&view, quota_edit);
            let lost = failure.clone();
            assert_eq!(expected_revision, 7);
            assert!(lost.indeterminate);
            assert!(lost.problem.is_none());
            assert!(lost.code().is_none());
            assert_eq!(lost.message, diagnostic);
            assert!(!view.connected);
            let mut observed = Snapshot {
                limits_revision: 8,
                ..Snapshot::default()
            };
            observed.storage_budget.revision = 8;
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, sequence);
            assert_eq!(resource_policy_failure(&view, quota_edit).2, &lost);
            view.complete_snapshot(Err("Local observation disconnected".into()));
            assert!(!view.connected);
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, sequence);
            view.complete_command(&Command::List, Ok(Reply::Snapshot(observed)));
            view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
            let (still_sequence, still_expected, still_failure) =
                resource_policy_failure(&view, quota_edit);
            assert_eq!(still_sequence, sequence);
            assert_eq!(still_expected, 7);
            assert_eq!(still_failure, &lost);
            assert_eq!(serde_json::to_vec(&command).unwrap(), original_command);
            // Only a later explicit completion for this mutation can acknowledge
            // exact values and expected+1. An observation never becomes its ACK.
            view.complete_command(&command, Ok(exact_reply));
            let (completed, applied_revision) = if quota_edit {
                let outcome = view.last_storage_quotas.as_ref().unwrap();
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap().revision,
                )
            } else {
                let outcome = view.last_limits.as_ref().unwrap();
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap().revision,
                )
            };
            assert!(completed > sequence);
            assert_eq!(applied_revision, 8);
        }
    }

    #[test]
    fn resource_limits_ack_matches_every_field_and_exactly_one_revision() {
        let wanted = crate::GlobalLimits {
            active_jobs: 3,
            global_streams: 12,
            host_streams: 6,
            volume_writers: 2,
            global_bytes_per_second: Some(1_000_000),
            host_bytes_per_second: Some(500_000),
        };
        let command = Command::SetLimits {
            limits: wanted.clone(),
            expected_revision: 7,
        };
        let mut view = ClientView::default();
        for field in 0..6 {
            let mut different = wanted.clone();
            match field {
                0 => different.active_jobs += 1,
                1 => different.global_streams += 1,
                2 => different.host_streams += 1,
                3 => different.volume_writers += 1,
                4 => different.global_bytes_per_second = None,
                _ => different.host_bytes_per_second = None,
            }
            view.complete_command(
                &command,
                Ok(Reply::Limits {
                    limits: different,
                    revision: 8,
                }),
            );
            let failure = view
                .last_limits
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err();
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none());
            assert!(view.command_error.is_some());
        }
        for revision in [0, 6, 7, 9, u64::MAX] {
            view.complete_command(
                &command,
                Ok(Reply::Limits {
                    limits: wanted.clone(),
                    revision,
                }),
            );
            let failure = view
                .last_limits
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .unwrap_err();
            assert!(failure.indeterminate);
            assert!(failure.problem.is_none());
        }
        view.complete_command(
            &command,
            Ok(Reply::Limits {
                limits: wanted.clone(),
                revision: 8,
            }),
        );
        let outcome = view.last_limits.as_ref().unwrap();
        assert_eq!(outcome.expected_revision, 7);
        assert_eq!(outcome.completed_command, 12);
        let applied = outcome.result.as_ref().unwrap();
        assert_eq!(applied.limits, wanted);
        assert_eq!(applied.revision, 8);
        assert!(view.command_error.is_none());

        view.complete_command(
            &Command::SetLimits {
                limits: wanted.clone(),
                expected_revision: u64::MAX,
            },
            Ok(Reply::Limits {
                limits: wanted,
                revision: 0,
            }),
        );
        assert!(view.last_limits.as_ref().unwrap().result.is_err());
    }

    #[test]
    fn resource_limits_failures_are_not_acknowledged_by_poll_or_unrelated_commands() {
        let command = Command::SetLimits {
            limits: crate::GlobalLimits::default(),
            expected_revision: 1,
        };
        let mut view = ClientView::default();
        let conflict = crate::Problem::new("revision_conflict", "Conflict", "Refresh revision");
        for (reply, indeterminate) in [
            (Ok(Reply::Accepted), true),
            (Ok(Reply::Snapshot(Snapshot::default())), true),
            (Ok(Reply::Error(conflict)), false),
            (Err("IPC timeout; commit is unknown".into()), true),
        ] {
            view.complete_command(&command, reply);
            let outcome = view.last_limits.as_ref().unwrap();
            assert_eq!(outcome.expected_revision, 1);
            assert_eq!(outcome.completed_command, view.completed_commands);
            assert_eq!(
                outcome.result.as_ref().unwrap_err().indeterminate,
                indeterminate
            );
            assert!(view.command_error.is_some());
        }
        let sequence = view.last_limits.as_ref().unwrap().completed_command;
        view.complete_command(&Command::List, Ok(Reply::Snapshot(Snapshot::default())));
        view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
        // Polling uses the same snapshot assignment, independently of commands.
        view.snapshot = Snapshot {
            limits_revision: 2,
            ..Snapshot::default()
        };
        let outcome = view.last_limits.as_ref().unwrap();
        assert_eq!(outcome.completed_command, sequence);
        assert!(outcome.result.is_err());
    }

    fn transfer_edit_cases() -> [(Command, Reply); 3] {
        use crate::{options::*, queues::Queue};
        let id = Uuid::new_v4();
        let request_id = Uuid::new_v4();
        let profile = TransferProfile {
            id: Uuid::new_v4(),
            revision: 1,
            config: TransferProfileConfig {
                name: "Recipe".into(),
                overrides: Default::default(),
            },
        };
        let resolved = ResolvedOptions {
            policy: Default::default(),
            origins: PolicyOrigins::uniform(crate::queues::OptionOrigin::GlobalRevision {
                revision: 1,
            }),
            directory: None,
            directory_origin: crate::queues::OptionOrigin::GlobalRevision { revision: 1 },
            stamp: ConfigurationStamp {
                global_revision: 1,
                queue: Queue::general().selection(),
                profile: None,
            },
        };
        let mut applied = job(id);
        applied.revision = 8;
        [
            (
                Command::CreateTransferProfile {
                    config: profile.config.clone(),
                    idempotency_key: Uuid::new_v4(),
                },
                Reply::TransferProfile(profile),
            ),
            (
                Command::PreviewJobOptions {
                    request_id,
                    id,
                    expected_revision: 7,
                    patch: Default::default(),
                },
                Reply::Options(OptionsPreview {
                    request_id,
                    job_id: Some(id),
                    job_revision: Some(7),
                    batch_id: None,
                    batch_revision: None,
                    destination: None,
                    resolved: resolved.clone(),
                }),
            ),
            (
                Command::ApplyJobOptions {
                    id,
                    expected_revision: 7,
                    patch: Default::default(),
                    stamp: resolved.stamp,
                },
                Reply::Job(applied),
            ),
        ]
    }

    fn transfer_edit_failure<'a>(
        view: &'a ClientView,
        command: &Command,
    ) -> (u64, &'a ControlFailure) {
        match command {
            Command::CreateTransferProfile {
                idempotency_key, ..
            } => {
                let outcome = view.last_configuration.as_ref().unwrap();
                assert_eq!(
                    outcome.operation,
                    crate::options::ConfigurationOperation::CreateProfile {
                        key: *idempotency_key
                    }
                );
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            Command::PreviewJobOptions { request_id, .. } => {
                let outcome = view.last_options.as_ref().unwrap();
                assert_eq!(outcome.request_id, *request_id);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            Command::ApplyJobOptions {
                id,
                expected_revision,
                ..
            } => {
                let outcome = view.last_job_options.as_ref().unwrap();
                assert_eq!(outcome.job_id, *id);
                assert_eq!(outcome.expected_revision, *expected_revision);
                (
                    outcome.completed_command,
                    outcome.result.as_ref().unwrap_err(),
                )
            }
            _ => panic!("test covers three distinct transfer edit outcome types"),
        }
    }

    #[test]
    fn transfer_edit_failures_preserve_canonical_problems_without_parsing_diagnostics() {
        for (command, _) in transfer_edit_cases() {
            for code in [
                "revision_conflict",
                "another_code",
                "profile_control_indeterminate",
                "schedule_indeterminate",
            ] {
                let mut problem = crate::Problem::new(
                    code,
                    "revision_conflict profile_control_indeterminate schedule_indeterminate are diagnostic text",
                    "Keep the draft and explicitly inspect this same intention",
                );
                problem.abbreviated = true;
                let canonical = serde_json::to_vec(&problem).unwrap();
                let intention = serde_json::to_vec(&command).unwrap();
                let mut view = ClientView::default();
                view.complete_command(&command, Ok(Reply::Error(problem.clone())));
                let (sequence, failure) = transfer_edit_failure(&view, &command);
                assert_eq!(sequence, 1);
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(
                    !failure.indeterminate,
                    "These handlers have no indeterminate server code"
                );
                assert_eq!(
                    serde_json::to_vec(failure.problem.as_ref().unwrap()).unwrap(),
                    canonical
                );
                assert_eq!(failure.message, problem.to_string());
                assert_eq!(
                    view.command_error.as_deref(),
                    Some(failure.message.as_str())
                );
                assert_eq!(serde_json::to_vec(&command).unwrap(), intention);
            }
        }
    }

    #[test]
    fn lost_transfer_edit_response_keeps_its_identity_through_snapshot_and_reconnection() {
        for (command, exact_reply) in transfer_edit_cases() {
            let intention = serde_json::to_vec(&command).unwrap();
            let mut view = ClientView::default();
            let diagnostic = "revision_conflict in transport text; acceptance is unknown";
            view.complete_command(&command, Err(diagnostic.into()));
            let (sequence, failure) = transfer_edit_failure(&view, &command);
            let lost = failure.clone();
            assert!(lost.indeterminate);
            assert!(lost.problem.is_none());
            assert!(lost.code().is_none());
            assert_eq!(lost.message, diagnostic);
            assert!(!view.connected);
            let mut observed = Snapshot::default();
            match &exact_reply {
                Reply::TransferProfile(profile) => {
                    observed
                        .transfer_profiles
                        .push(crate::options::TransferProfileSummary {
                            profile: profile.clone(),
                            policy: Default::default(),
                            origins: crate::options::PolicyOrigins::uniform(
                                crate::queues::OptionOrigin::GlobalRevision { revision: 1 },
                            ),
                            directory: None,
                            directory_origin: crate::queues::OptionOrigin::GlobalRevision {
                                revision: 1,
                            },
                        });
                }
                Reply::Job(job) => {
                    observed.jobs.push(job.clone());
                    observed.catalog.total = 1;
                    observed.catalog.resident = 1;
                }
                Reply::Options(preview) => {
                    observed.transfer_defaults.policy = preview.resolved.policy.clone();
                    observed.transfer_defaults.revision = preview.resolved.stamp.global_revision;
                }
                _ => unreachable!("three exact transfer edit receipts"),
            }
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, sequence);
            assert_eq!(transfer_edit_failure(&view, &command).1, &lost);
            view.complete_snapshot(Err("Local observation disconnected".into()));
            assert!(!view.connected);
            view.complete_snapshot(Ok(Reply::Snapshot(observed.clone())));
            assert!(view.connected && view.snapshot_current());
            assert_eq!(view.completed_commands, sequence);
            view.complete_command(&Command::List, Ok(Reply::Snapshot(observed)));
            view.complete_command(&Command::Shutdown, Ok(Reply::Accepted));
            let (still_sequence, still_failure) = transfer_edit_failure(&view, &command);
            assert_eq!(still_sequence, sequence);
            assert_eq!(still_failure, &lost);
            assert_eq!(serde_json::to_vec(&command).unwrap(), intention);
            // This is a later explicit completion, never a background poll or
            // an automatic retry inferred from matching visible values.
            view.complete_command(&command, Ok(exact_reply));
            let completed = match &command {
                Command::CreateTransferProfile { .. } => {
                    let outcome = view.last_configuration.as_ref().unwrap();
                    assert_eq!(
                        outcome.operation,
                        configuration_operation(&command).unwrap()
                    );
                    assert!(outcome.result.is_ok());
                    outcome.completed_command
                }
                Command::PreviewJobOptions { request_id, .. } => {
                    let outcome = view.last_options.as_ref().unwrap();
                    assert_eq!(outcome.request_id, *request_id);
                    assert!(outcome.result.is_ok());
                    outcome.completed_command
                }
                Command::ApplyJobOptions {
                    id,
                    expected_revision,
                    ..
                } => {
                    let outcome = view.last_job_options.as_ref().unwrap();
                    assert_eq!(outcome.job_id, *id);
                    assert_eq!(outcome.expected_revision, *expected_revision);
                    assert!(outcome.result.is_ok());
                    outcome.completed_command
                }
                _ => unreachable!("three transfer edit outcomes"),
            };
            assert!(completed > sequence);
        }
    }

    #[test]
    fn transfer_configuration_ack_requires_operation_identity_and_a_new_revision() {
        use crate::options::*;
        let mut view = ClientView::default();
        let id = Uuid::new_v4();
        let profile = TransferProfile {
            id,
            revision: 3,
            config: TransferProfileConfig {
                name: "Recipe".into(),
                overrides: Default::default(),
            },
        };
        let command = Command::PatchTransferProfile {
            id,
            expected_revision: 3,
            config: profile.config.clone(),
        };
        view.complete_command(&command, Ok(Reply::TransferProfile(profile.clone())));
        let failure = view
            .last_configuration
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none());
        let mut updated = profile.clone();
        updated.revision = 4;
        view.complete_command(&command, Ok(Reply::TransferProfile(updated)));
        let acknowledged = view.last_configuration.as_ref().unwrap().completed_command;
        assert!(view.last_configuration.as_ref().unwrap().result.is_ok());
        view.complete_command(&Command::List, Ok(Reply::Accepted));
        assert_eq!(
            view.last_configuration.as_ref().unwrap().completed_command,
            acknowledged
        );
        view.complete_command(
            &Command::RemoveTransferProfile {
                id,
                expected_revision: 4,
            },
            Ok(Reply::TransferProfileRemoved { id: Uuid::new_v4() }),
        );
        assert!(view.last_configuration.as_ref().unwrap().result.is_err());
        let defaults = TransferDefaults::default();
        view.complete_command(
            &Command::SetTransferDefaults {
                defaults: defaults.clone(),
                expected_revision: 1,
            },
            Ok(Reply::TransferDefaults(defaults)),
        );
        assert!(view.last_configuration.as_ref().unwrap().result.is_err());
    }

    #[test]
    fn options_preview_and_apply_keep_scope_request_revision_and_sequence() {
        use crate::{options::*, queues::Queue};
        let mut view = ClientView::default();
        let id = Uuid::new_v4();
        let request_id = Uuid::new_v4();
        let queue = Queue::general();
        let resolved = ResolvedOptions {
            policy: Default::default(),
            origins: PolicyOrigins::uniform(crate::queues::OptionOrigin::GlobalRevision {
                revision: 1,
            }),
            directory: None,
            directory_origin: crate::queues::OptionOrigin::GlobalRevision { revision: 1 },
            stamp: ConfigurationStamp {
                global_revision: 1,
                queue: queue.selection(),
                profile: None,
            },
        };
        let mut preview = OptionsPreview {
            request_id,
            job_id: Some(id),
            job_revision: Some(1),
            batch_id: None,
            batch_revision: None,
            resolved: resolved.clone(),
            destination: None,
        };
        let command = Command::PreviewJobOptions {
            request_id,
            id,
            expected_revision: 1,
            patch: Default::default(),
        };
        preview.request_id = Uuid::new_v4();
        view.complete_command(&command, Ok(Reply::Options(preview.clone())));
        let failure = view
            .last_options
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none());
        preview.request_id = request_id;
        preview.batch_id = Some(Uuid::new_v4());
        view.complete_command(&command, Ok(Reply::Options(preview.clone())));
        let failure = view
            .last_options
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none());
        preview.batch_id = None;
        view.complete_command(&command, Ok(Reply::Options(preview)));
        assert!(view.last_options.as_ref().unwrap().result.is_ok());
        let preview_sequence = view.last_options.as_ref().unwrap().completed_command;
        let apply = Command::ApplyJobOptions {
            id,
            expected_revision: 1,
            patch: Default::default(),
            stamp: resolved.stamp,
        };
        let mut result = job(id);
        result.revision = 1;
        view.complete_command(&apply, Ok(Reply::Job(result.clone())));
        let failure = view
            .last_job_options
            .as_ref()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err();
        assert!(failure.indeterminate);
        assert!(failure.problem.is_none());
        result.revision = 2;
        view.complete_command(&apply, Ok(Reply::Job(result)));
        assert!(view.last_job_options.as_ref().unwrap().result.is_ok());
        assert_eq!(
            view.last_options.as_ref().unwrap().completed_command,
            preview_sequence
        );
    }
}
