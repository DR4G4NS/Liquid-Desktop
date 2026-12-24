//! Client-side inspection of the local browser bridge installation. This is
//! independent of daemon IPC, permission grants and browser availability.
use serde::Serialize;
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[doc(hidden)]
pub mod binding;
#[cfg(target_os = "macos")]
mod darwin;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[doc(hidden)]
pub mod files;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[doc(hidden)]
pub mod install;
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[doc(hidden)]
pub mod receipt;
pub mod setup;
#[cfg(windows)]
mod windows_binding;
#[cfg(windows)]
pub mod windows_package;
#[cfg(windows)]
pub mod windows_registration;
#[cfg(all(test, not(windows)))]
#[path = "browser_integration/windows_registration/model.rs"]
#[allow(dead_code)]
mod windows_registration_model;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallPhase {
    Unsupported,
    Absent,
    Partial,
    Installed,
    Conflict,
    Removing,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactState {
    Missing,
    Owned,
    Foreign,
    Modified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactRole {
    Executable,
    ChromiumManifest,
    FirefoxManifest,
    Binding,
}
impl std::fmt::Display for ArtifactRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Executable => "executable",
            Self::ChromiumManifest => "chromium_manifest",
            Self::FirefoxManifest => "firefox_manifest",
            Self::Binding => "binding",
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BrowserArtifact {
    pub role: ArtifactRole,
    pub state: ArtifactState,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BrowserStatus {
    pub phase: InstallPhase,
    pub artifacts: Vec<BrowserArtifact>,
    /// Compares the durable intent with the profile the client has selected.
    pub profile_matches: Option<bool>,
    /// Tests the receipt's binding against the current process environment.
    pub environment_matches: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticError {
    Busy,
    InvalidProfile,
    InvalidInstallation,
    PermissionDenied,
    Unavailable,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn diagnose(e: std::io::Error) -> DiagnosticError {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::WouldBlock => DiagnosticError::Busy,
        ErrorKind::PermissionDenied => DiagnosticError::PermissionDenied,
        ErrorKind::InvalidData | ErrorKind::NotADirectory | ErrorKind::Other => {
            DiagnosticError::InvalidInstallation
        }
        _ if e.raw_os_error() == Some(libc::ELOOP) => DiagnosticError::InvalidInstallation,
        _ => DiagnosticError::Unavailable,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn platform_status(profile: &str) -> Result<BrowserStatus, DiagnosticError> {
    use receipt::{Layout, inventory, phase, read_receipts};
    let l = Layout::new().map_err(diagnose)?;
    let dir = files::directory(&l.dir(), &l.own).map_err(diagnose)?;
    if let Some(d) = &dir {
        files::lock(d, true).map_err(diagnose)?;
    }
    let (active, removing) = read_receipts(dir.as_ref(), &l).map_err(diagnose)?;
    let r = active.as_ref().or(removing.as_ref());
    let states = inventory(&l, r).map_err(diagnose)?;
    // The very first install can create the directory after our initial lookup.
    // Do not return a mixture of its new targets with an absent receipt.
    if dir.is_none()
        && files::directory(&l.dir(), &l.own)
            .map_err(diagnose)?
            .is_some()
    {
        return Err(DiagnosticError::Busy);
    }
    let phase = phase(active.is_some(), removing.is_some(), &states);
    Ok(BrowserStatus {
        phase,
        artifacts: l
            .targets()
            .into_iter()
            .zip(states)
            .map(|(t, state)| BrowserArtifact {
                role: t.role,
                state,
            })
            .collect(),
        profile_matches: r.map(|r| r.plan.binding.profile == profile),
        environment_matches: r.map(|r| r.plan.binding.valid()),
    })
}

#[cfg(windows)]
fn platform_status(profile: &str) -> Result<BrowserStatus, DiagnosticError> {
    windows_registration::status(profile).map_err(|e| match e.kind() {
        std::io::ErrorKind::WouldBlock => DiagnosticError::Busy,
        std::io::ErrorKind::PermissionDenied => DiagnosticError::PermissionDenied,
        std::io::ErrorKind::InvalidData => DiagnosticError::InvalidInstallation,
        _ => DiagnosticError::Unavailable,
    })
}
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn platform_status(_: &str) -> Result<BrowserStatus, DiagnosticError> {
    Ok(BrowserStatus {
        phase: InstallPhase::Unsupported,
        artifacts: Vec::new(),
        profile_matches: None,
        environment_matches: None,
    })
}

/// Blocking local disk inspection. Do not call from an interactive render
/// path. No command, database or browser process is opened by this function.
pub fn inspect(profile: &str) -> Result<BrowserStatus, DiagnosticError> {
    validate_profile(profile)?;
    platform_status(profile)
}
fn validate_profile(profile: &str) -> Result<(), DiagnosticError> {
    match crate::transport::profile_dir(profile) {
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
            Err(DiagnosticError::InvalidProfile)
        }
        _ => Ok(()),
    }
}

#[derive(Default)]
pub struct DiagnosticWorker {
    pending: Option<Receiver<Result<BrowserStatus, DiagnosticError>>>,
}
impl DiagnosticWorker {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn start(&mut self, profile: &str) -> Result<(), DiagnosticError> {
        validate_profile(profile)?;
        let profile = profile.to_owned();
        self.launch(move || platform_status(&profile))
    }
    fn launch(
        &mut self,
        read: impl FnOnce() -> Result<BrowserStatus, DiagnosticError> + Send + 'static,
    ) -> Result<(), DiagnosticError> {
        if self.is_busy() {
            return Err(DiagnosticError::Busy);
        }
        let (send, receive) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("liquid-browser-status".into())
            .spawn(move || {
                let _ = send.send(read());
            })
            .map_err(|_| DiagnosticError::Unavailable)?;
        self.pending = Some(receive);
        Ok(())
    }
    pub fn take_result(&mut self) -> Option<Result<BrowserStatus, DiagnosticError>> {
        let result = match self.pending.as_ref()?.try_recv() {
            Ok(value) => value,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(DiagnosticError::Unavailable),
        };
        self.pending = None;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_worker_owns_one_request_until_its_result_is_consumed() {
        let mut worker = DiagnosticWorker::new();
        let (release, gate) = mpsc::sync_channel(1);
        worker
            .launch(move || {
                gate.recv().unwrap();
                Err(DiagnosticError::PermissionDenied)
            })
            .unwrap();
        assert_eq!(worker.start("test"), Err(DiagnosticError::Busy));
        assert!(worker.take_result().is_none());
        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while worker.is_busy() {
            if let Some(result) = worker.take_result() {
                assert_eq!(result, Err(DiagnosticError::PermissionDenied));
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(worker.start("../bad"), Err(DiagnosticError::InvalidProfile));
        assert!(!worker.is_busy());
    }
}
