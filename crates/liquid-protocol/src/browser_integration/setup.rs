//! Review and explicitly apply user-local Native Messaging registration.
use serde::Serialize;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct Review {
    pub profile: String,
    pub intake: PathBuf,
    pub paths: Vec<PathBuf>,
    pub plan_id: String,
    pub applicable: bool,
}

#[derive(Clone, Debug)]
pub enum Operation {
    Plan { intake: PathBuf },
    Apply(Review),
    ReviewRemoval,
    Remove { installation_id: Uuid },
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum Outcome {
    Plan(Review),
    Removal { installation_id: Uuid },
    Installed,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupError {
    Unsupported,
    InvalidProfile,
    InvalidDirectory,
    HostMissing,
    Busy,
    Changed,
    Unavailable,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn install_options(
    profile: &str,
    intake: &std::path::Path,
) -> Result<super::install::Options, SetupError> {
    use super::binding::valid_path;
    if !valid_path(intake) || !intake.is_dir() {
        return Err(SetupError::InvalidDirectory);
    }
    let host = std::env::current_exe()
        .map_err(|_| SetupError::HostMissing)?
        .with_file_name("liquid-native-host");
    if !host.is_file() || !valid_path(&host) {
        return Err(SetupError::HostMissing);
    }
    #[derive(serde::Deserialize)]
    struct ExtensionIdentity {
        chromium_id: String,
        firefox_addon_id: String,
    }
    let identity: ExtensionIdentity = serde_json::from_str(include_str!(
        "../../../../apps/browser-extension/development-identity.json"
    ))
    .map_err(|_| SetupError::Unavailable)?;
    Ok([
        ("--profile", profile.to_owned()),
        (
            "--intake",
            intake.to_str().ok_or(SetupError::InvalidDirectory)?.into(),
        ),
        (
            "--host",
            host.to_str().ok_or(SetupError::HostMissing)?.into(),
        ),
        ("--chromium-id", identity.chromium_id),
        ("--firefox-id", identity.firefox_addon_id),
    ]
    .into_iter()
    .map(|(key, value)| (key.into(), value))
    .collect())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn execute(profile: &str, operation: Operation) -> Result<Outcome, SetupError> {
    use super::install;
    use std::io::ErrorKind;
    let error = |e: std::io::Error| match e.kind() {
        ErrorKind::WouldBlock => SetupError::Busy,
        ErrorKind::NotFound
        | ErrorKind::PermissionDenied
        | ErrorKind::AlreadyExists
        | ErrorKind::InvalidInput
        | ErrorKind::Other => SetupError::Changed,
        _ => SetupError::Unavailable,
    };
    super::validate_profile(profile).map_err(|_| SetupError::InvalidProfile)?;
    match operation {
        Operation::Plan { intake } => {
            let report = install::execute("plan", install_options(profile, &intake)?, None)
                .map_err(error)?;
            #[derive(serde::Deserialize)]
            struct Target {
                path: PathBuf,
            }
            #[derive(serde::Deserialize)]
            struct Preview {
                plan_id: String,
                applicable: bool,
                targets: Vec<Target>,
            }
            let preview: Preview =
                serde_json::from_value(report).map_err(|_| SetupError::Unavailable)?;
            Ok(Outcome::Plan(Review {
                profile: profile.into(),
                intake,
                paths: preview.targets.into_iter().map(|t| t.path).collect(),
                plan_id: preview.plan_id,
                applicable: preview.applicable,
            }))
        }
        Operation::Apply(review) => {
            if !review.applicable || profile != review.profile {
                return Err(SetupError::Changed);
            }
            let mut args = install_options(profile, &review.intake)?;
            args.insert("--plan".into(), review.plan_id);
            install::execute("apply", args, None).map_err(error)?;
            Ok(Outcome::Installed)
        }
        Operation::ReviewRemoval => {
            let report = install::execute("doctor", install::Options::new(), Some(profile))
                .map_err(error)?;
            let id = report["installation_id"]
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or(SetupError::Changed)?;
            Ok(Outcome::Removal {
                installation_id: id,
            })
        }
        Operation::Remove { installation_id } => {
            let args =
                install::Options::from([("--installation-id".into(), installation_id.to_string())]);
            install::execute("remove", args, Some(profile)).map_err(error)?;
            Ok(Outcome::Removed)
        }
    }
}

#[cfg(windows)]
pub fn execute(profile: &str, operation: Operation) -> Result<Outcome, SetupError> {
    super::windows_registration::execute(profile, operation)
}
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn execute(_: &str, _: Operation) -> Result<Outcome, SetupError> {
    Err(SetupError::Unsupported)
}

#[derive(Default)]
pub struct Setup {
    pending: Option<Receiver<Result<Outcome, SetupError>>>,
}

impl Setup {
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub fn start(&mut self, profile: &str, operation: Operation) -> Result<(), SetupError> {
        if self.busy() {
            return Err(SetupError::Busy);
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let profile = profile.to_owned();
        std::thread::Builder::new()
            .name("liquid-browser-setup".into())
            .spawn(move || {
                let _ = tx.send(execute(&profile, operation));
            })
            .map_err(|_| SetupError::Unavailable)?;
        self.pending = Some(rx);
        Ok(())
    }

    pub fn poll(&mut self) -> Option<Result<Outcome, SetupError>> {
        match self.pending.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => None,
            result => {
                self.pending = None;
                Some(result.unwrap_or(Err(SetupError::Unavailable)))
            }
        }
    }
}
