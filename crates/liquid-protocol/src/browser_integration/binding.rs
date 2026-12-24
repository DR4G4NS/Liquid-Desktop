//! The installed binding fixes the profile and destination outside browser input.
use crate::transport::profile_dir;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::ffi::CString;
use std::ffi::OsString;
#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::{self, Read};
#[cfg(unix)]
use std::os::fd::{AsRawFd, FromRawFd};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(unix)]
use std::path::Component;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const BATCH_NAME: &str = "Desde el navegador";
pub const HOST_NAME: &str = "liquid.native_host";
pub const FILE_NAME: &str = "liquid.native_host.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub v: u8,
    pub binding_id: String,
    pub profile: String,
    pub profile_directory: PathBuf,
    pub intake_directory: PathBuf,
    pub chromium_origin: String,
    pub firefox_addon_id: String,
    pub firefox_manifest_path: PathBuf,
}

#[cfg(unix)]
pub fn valid_path(p: &Path) -> bool {
    p.to_str().is_some_and(|s| {
        s.starts_with('/')
            && s.len() <= 4096
            && !s.chars().any(char::is_control)
            && s[1..]
                .split('/')
                .all(|c| !c.is_empty() && c != "." && c != "..")
    })
}

#[cfg(windows)]
pub fn valid_path(p: &Path) -> bool {
    let Some(s) = p.to_str() else { return false };
    let bytes = s.as_bytes();
    if !(4..=4096).contains(&bytes.len())
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1..3] != *b":\\"
    {
        return false;
    }
    s[3..].split('\\').all(|component| {
        !component.is_empty()
            && !component.ends_with(['.', ' '])
            && !component
                .chars()
                .any(|c| c.is_control() || "<>:\"/|?*".contains(c))
            && !crate::file_identity::is_windows_reserved_name(component)
    })
}

#[cfg(target_os = "macos")]
pub const CONFIG_NAME: &str = "Liquid";
#[cfg(target_os = "linux")]
pub const CONFIG_NAME: &str = "liquid";

#[cfg(target_os = "macos")]
pub fn config_root() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
    valid_path(&root).then_some(root)
}

#[cfg(target_os = "linux")]
pub fn config_root() -> Option<PathBuf> {
    let root = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    valid_path(&root).then_some(root)
}

impl Binding {
    pub fn fingerprint(&self) -> Option<String> {
        let fields = [
            &self.profile,
            self.profile_directory.to_str()?,
            self.intake_directory.to_str()?,
            &self.chromium_origin,
            &self.firefox_addon_id,
            self.firefox_manifest_path.to_str()?,
            BATCH_NAME,
        ];
        let mut sha = Sha256::new();
        sha.update(b"Liquid/native-host/binding-v1\0");
        sha.update(serde_json::to_vec(&fields).ok()?);
        let mut bytes: [u8; 16] = sha.finalize()[..16].try_into().ok()?;
        bytes[6] = (bytes[6] & 0x0f) | 0x80;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Some(Uuid::from_bytes(bytes).to_string())
    }
    pub fn valid(&self) -> bool {
        self.valid_shape()
            && profile_dir(&self.profile)
                .ok()
                .is_some_and(|p| p.as_os_str() == self.profile_directory.as_os_str())
    }
    pub(super) fn valid_shape(&self) -> bool {
        let chromium_id = self
            .chromium_origin
            .strip_prefix("chrome-extension://")
            .and_then(|s| s.strip_suffix('/'));
        self.v == 1
            && self.fingerprint().as_deref() == Some(&self.binding_id)
            && [
                self.profile_directory.as_path(),
                &self.intake_directory,
                &self.firefox_manifest_path,
            ]
            .into_iter()
            .all(valid_path)
            && super::validate_profile(&self.profile).is_ok()
            && chromium_id
                .is_some_and(|s| s.len() == 32 && s.bytes().all(|b| (b'a'..=b'p').contains(&b)))
            && !self.firefox_addon_id.is_empty()
            && self.firefox_addon_id.len() <= 128
            && self
                .firefox_addon_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"@._-{}".contains(&b))
    }
    pub fn accepts(&self, args: &[OsString]) -> bool {
        match args {
            [origin] => origin == self.chromium_origin.as_str(),
            #[cfg(windows)]
            [origin, window] if origin == self.chromium_origin.as_str() => window
                .to_str()
                .and_then(|s| s.strip_prefix("--parent-window="))
                .is_some_and(|s| {
                    !s.is_empty()
                        && s.bytes().all(|c| c.is_ascii_digit())
                        && s.parse::<usize>().is_ok()
                }),
            [manifest, id] => {
                manifest == self.firefox_manifest_path.as_os_str()
                    && id == self.firefox_addon_id.as_str()
            }
            _ => false,
        }
    }
    #[cfg(windows)]
    pub fn load() -> Result<Self, &'static str> {
        super::windows_binding::load()
    }
    #[cfg(unix)]
    pub fn load() -> Result<Self, &'static str> {
        let root = config_root().ok_or("binding_invalid")?;
        let mut dir = File::open("/").map_err(|_| "binding_unavailable")?;
        for component in root.components() {
            if let Component::Normal(name) = component {
                dir = open_child(&dir, name.as_bytes(), true).map_err(|_| "binding_unavailable")?;
                #[cfg(target_os = "macos")]
                super::darwin::check_acl(&dir).map_err(|_| "binding_invalid")?;
            }
        }
        for name in [CONFIG_NAME.as_bytes(), b"native-host"] {
            dir = open_child(&dir, name, true).map_err(|_| "binding_unavailable")?;
            require_private(&dir, true)?;
        }
        let file = open_child(&dir, b"binding.json", false).map_err(|_| "binding_unavailable")?;
        require_private(&file, false)?;
        let mut bytes = Vec::new();
        file.take(16385)
            .read_to_end(&mut bytes)
            .map_err(|_| "binding_invalid")?;
        if bytes.len() > 16384 {
            return Err("binding_invalid");
        }
        let binding: Self = serde_json::from_slice(&bytes).map_err(|_| "binding_invalid")?;
        binding.valid().then_some(binding).ok_or("binding_invalid")
    }
}

#[cfg(unix)]
fn open_child(parent: &File, name: &[u8], directory: bool) -> io::Result<File> {
    let name = CString::new(name)?;
    let flags = libc::O_CLOEXEC
        | libc::O_NOFOLLOW
        | libc::O_NONBLOCK
        | if directory { libc::O_DIRECTORY } else { 0 };
    // Owned parent descriptor pins its directory. name is exactly one NUL-terminated component.
    let fd = unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // openat returned a fresh descriptor owned by this File.
    Ok(unsafe { File::from_raw_fd(fd) })
}

#[cfg(unix)]
fn require_private(file: &File, directory: bool) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    super::darwin::check_acl(file).map_err(|_| "binding_invalid")?;
    let m = file.metadata().map_err(|_| "binding_invalid")?;
    // geteuid has no pointer arguments or preconditions.
    let uid = unsafe { libc::geteuid() };
    if m.uid() != uid
        || (if directory {
            !m.is_dir() || m.mode() & 0o7777 != 0o700
        } else {
            !m.is_file() || m.nlink() != 1 || m.len() > 16384 || m.mode() & 0o7777 != 0o600
        })
    {
        return Err("binding_invalid");
    }
    Ok(())
}
#[derive(Serialize)]
pub struct Manifest<'a> {
    name: &'static str,
    #[serde(rename = "type")]
    transport: &'static str,
    path: PathBuf,
    description: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    allowed_origins: Option<[&'a str; 1]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allowed_extensions: Option<[&'a str; 1]>,
}

impl Binding {
    pub fn manifest(&self, host: PathBuf, chromium: bool) -> Manifest<'_> {
        Manifest {
            name: HOST_NAME,
            transport: "stdio",
            path: host,
            description: "Liquid link review",
            allowed_origins: chromium.then_some([self.chromium_origin.as_str()]),
            allowed_extensions: (!chromium).then_some([self.firefox_addon_id.as_str()]),
        }
    }
}
