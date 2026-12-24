//! Prepare the files and HKCU values for an external Windows packager.
//! This operation does not mutate the registry, copy or elevate an executable.
use super::{
    binding::{Binding, FILE_NAME, HOST_NAME, valid_path},
    windows_binding,
};
use crate::transport::profile_dir;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{self, Read, Seek, SeekFrom},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const HELP: &str = "package --profile NAME --intake EXISTING_DIRECTORY";
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, HELP)
}
pub(super) fn hex(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut text = String::with_capacity(data.len() * 2);
    for b in data {
        write!(text, "{b:02x}").expect("String");
    }
    text
}
fn check_ancestors(path: &Path) -> io::Result<()> {
    for dir in path.ancestors() {
        let m = fs::symlink_metadata(dir)?;
        if !m.is_dir()
            || m.file_attributes()
                & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
                != 0
        {
            return Err(io::Error::other(
                "select a local directory outside reparse points",
            ));
        }
    }
    Ok(())
}
fn inspect_host(path: &Path) -> io::Result<String> {
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
    };
    check_ancestors(path.parent().ok_or_else(invalid)?)?;
    let mut f = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let m = f.metadata()?;
    if !m.is_file()
        || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || !(64..=128 * 1024 * 1024).contains(&m.len())
    {
        return Err(io::Error::other("expected a Windows PE host up to 128 MiB"));
    }
    let mut header = [0; 64];
    f.read_exact(&mut header)?;
    let pos = u64::from(u32::from_le_bytes(
        header[60..64].try_into().expect("DOS header"),
    ));
    if &header[..2] != b"MZ" || pos > m.len() - 4 {
        return Err(io::Error::other("invalid Windows PE host"));
    }
    f.seek(SeekFrom::Start(pos))?;
    let mut signature = [0; 4];
    f.read_exact(&mut signature)?;
    if &signature != b"PE\0\0" {
        return Err(io::Error::other("invalid PE signature"));
    }
    f.rewind()?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > m.len() {
            return Err(io::Error::other("host changed while reading"));
        }
        sha.update(&buf[..n]);
    }
    if size != m.len() {
        return Err(io::Error::other("host changed while reading"));
    }
    Ok(hex(&sha.finalize()))
}
pub fn plan(mut args: impl Iterator<Item = OsString>) -> io::Result<Value> {
    if args.next().as_deref() != Some(std::ffi::OsStr::new("package")) {
        return Err(invalid());
    }
    let (mut profile, mut intake) = (None, None);
    while let Some(key) = args.next() {
        let value = args.next().ok_or_else(invalid)?;
        match key.to_str() {
            Some("--profile") if profile.is_none() => {
                profile = Some(value.into_string().map_err(|_| invalid())?)
            }
            Some("--intake") if intake.is_none() => intake = Some(PathBuf::from(value)),
            _ => return Err(invalid()),
        }
    }
    let profile = profile.ok_or_else(invalid)?;
    let intake = intake.ok_or_else(invalid)?;
    let host = std::env::current_exe()?.with_file_name("liquid-native-host.exe");
    review(&profile, &intake, &host)
}

pub use super::windows_binding::open_binding;

/// Materialize the packaging plan for a stable host path. The encrypted value
/// is freshly sealed by DPAPI, so compare the binding ID in a reviewed intent.
pub fn review(profile: &str, intake: &Path, host: &Path) -> io::Result<Value> {
    // Windows may return the extended absolute drive spelling for current_exe.
    let text = host.to_str().ok_or_else(invalid)?;
    let host = PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text));
    let appdata = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(invalid)?);
    if !valid_path(&host) || !valid_path(&appdata) || !valid_path(intake) || !intake.is_dir() {
        return Err(invalid());
    }
    check_ancestors(intake)?;
    check_ancestors(&appdata)?;
    let host_sha = inspect_host(&host)?;
    let base = appdata.join("Liquid").join("native-host");
    let chromium = base.join("chromium").join(FILE_NAME);
    let firefox = base.join("firefox").join(FILE_NAME);
    #[derive(Deserialize)]
    struct Ids {
        chromium_origin: String,
        firefox_addon_id: String,
    }
    let ids: Ids = serde_json::from_str(include_str!(
        "../../../../apps/browser-extension/development-identity.json"
    ))?;
    let mut binding = Binding {
        v: 1,
        binding_id: String::new(),
        profile_directory: profile_dir(profile)?,
        profile: profile.into(),
        intake_directory: intake.into(),
        chromium_origin: ids.chromium_origin,
        firefox_addon_id: ids.firefox_addon_id,
        firefox_manifest_path: firefox.clone(),
    };
    binding.binding_id = binding.fingerprint().ok_or_else(invalid)?;
    if !binding.valid() {
        return Err(invalid());
    }
    let sealed = windows_binding::seal(&binding)?;
    Ok(
        json!({"version":1,"operation":"package","host":host,"host_sha256":host_sha,"binding_id":binding.binding_id,
        "profile":binding.profile,"intake":binding.intake_directory,
        "manifests":[{"path":chromium,"contents":binding.manifest(host.clone(),true)},
                     {"path":firefox,"contents":binding.manifest(host.clone(),false)}],
        "registry":{"hive":"HKEY_CURRENT_USER","view":64,"values":[
            {"key":windows_binding::KEY,"name":windows_binding::VALUE,"type":"REG_BINARY","hex":hex(&sealed)},
            {"key":format!(r"Software\Chromium\NativeMessagingHosts\{HOST_NAME}"),"name":"","type":"REG_SZ","value":chromium},
            {"key":format!(r"Software\Mozilla\NativeMessagingHosts\{HOST_NAME}"),"name":"","type":"REG_SZ","value":firefox}
        ]}}),
    )
}
