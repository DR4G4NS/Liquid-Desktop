use crate::{Hello, MAX_FRAME, PROTOCOL_VERSION, Welcome};
#[cfg(unix)]
use interprocess::local_socket::tokio::prelude::*;
use interprocess::local_socket::{ListenerOptions, Name};
use serde::{Serialize, de::DeserializeOwned};
use sha2::Sha256;
use std::{io, path::PathBuf, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const RPC_TIMEOUT: Duration = Duration::from_secs(10);

/// Metadata extraction can involve a bounded version probe and an extractor process.
/// Keep the shorter deadline on the handshake and ordinary profile operations.
pub fn operation_timeout(command: &crate::Command) -> Duration {
    use crate::media_stream::MediaRequest;
    match command {
        crate::Command::Media(
            MediaRequest::ExtractFormats { .. }
            | MediaRequest::Components
            | MediaRequest::Inspect { .. },
        ) => Duration::from_secs(45),
        crate::Command::Torrent(_)
        | crate::Command::FileTransfer(_)
        | crate::Command::Upload(_)
        | crate::Command::Sharing(_)
        | crate::Command::Workflow(_)
        | crate::Command::Automation(_) => Duration::from_secs(45),
        _ => RPC_TIMEOUT,
    }
}

pub fn profile_dir(profile: &str) -> io::Result<PathBuf> {
    if profile.is_empty()
        || profile.len() > 40
        || !profile
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "profile must contain 1–40 letters, digits, '-' or '_'",
        ));
    }
    let base = if let Some(path) = std::env::var_os("LIQUID_DATA_DIR") {
        PathBuf::from(path)
    } else if cfg!(windows) {
        windows_data_dir()?
    } else if cfg!(target_os = "macos") {
        PathBuf::from(
            std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is unavailable"))?,
        )
        .join("Library/Application Support/Liquid")
    } else if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(path).join("liquid")
    } else {
        PathBuf::from(
            std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME is unavailable"))?,
        )
        .join(".local/share/liquid")
    };
    Ok(base.join("profiles").join(profile))
}

#[cfg(windows)]
#[path = "portable.rs"]
mod portable;
#[cfg(windows)]
use portable::portable_data_dir;

fn windows_data_dir() -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        // A browser launches the registered host directly, without the ZIP's
        // launcher environment. Resolve the installation once, never per RPC.
        static PORTABLE: std::sync::OnceLock<io::Result<Option<PathBuf>>> =
            std::sync::OnceLock::new();
        match PORTABLE.get_or_init(|| portable_data_dir(&std::env::current_exe()?)) {
            Ok(Some(dir)) => return Ok(dir.clone()),
            Ok(None) => {}
            Err(e) => return Err(io::Error::new(e.kind(), portable::INVALID_MARKER)),
        }
    }
    Ok(PathBuf::from(
        std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?,
    )
    .join("Liquid"))
}

pub fn prepare_profile(profile: &str) -> io::Result<PathBuf> {
    let path = profile_dir(profile)?;
    // App data stays local, independently of the destination volume.
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&path)?;
        if std::fs::symlink_metadata(&path)?.file_type().is_symlink() {
            return Err(io::Error::other("profile cannot be a symlink"));
        }
        let metadata = std::fs::metadata(&path)?;
        if metadata.mode() & 0o077 != 0 {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        std::fs::create_dir_all(&path)?;
        if std::fs::symlink_metadata(&path)?.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("profile cannot be a reparse point"));
        }
        protect_windows_directory(&path)?;
    }
    std::fs::canonicalize(path)
}

#[cfg(windows)]
fn protect_windows_directory(path: &std::path::Path) -> io::Result<()> {
    use interprocess::os::windows::security_descriptor::{
        AsSecurityDescriptor, SecurityDescriptor,
    };
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::{
        Authorization::{SE_FILE_OBJECT, SetNamedSecurityInfoW},
        DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, PROTECTED_DACL_SECURITY_INFORMATION,
    };
    let sddl = widestring::U16CString::from_str("D:P(A;OICI;FA;;;OW)(A;OICI;FA;;;SY)")
        .map_err(io::Error::other)?;
    let descriptor = SecurityDescriptor::deserialize(&sddl)?;
    let mut present = 0;
    let mut defaulted = 0;
    let mut acl = std::ptr::null_mut();
    let mut path_utf16: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: descriptor owns a valid absolute SD; out-pointers are valid for
    // this call and its ACL stays alive until SetNamedSecurityInfoW returns.
    // The path is NUL-terminated and neither API retains any borrowed pointer.
    unsafe {
        if GetSecurityDescriptorDacl(
            descriptor.as_sd() as *mut _,
            &mut present,
            &mut acl,
            &mut defaulted,
        ) == 0
            || present == 0
            || acl.is_null()
        {
            return Err(io::Error::last_os_error());
        }
        let result = SetNamedSecurityInfoW(
            path_utf16.as_mut_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            acl,
            std::ptr::null_mut(),
        );
        if result != 0 {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
    }
    Ok(())
}

#[cfg(windows)]
fn windows_endpoint(path: &std::path::Path) -> io::Result<Name<'static>> {
    use interprocess::local_socket::{GenericNamespaced, ToNsName};
    use sha2::Digest;

    // The launcher, an already running desktop and the browser can all spell
    // the same directory differently. Ask the filesystem for the spelling of
    // the *existing* directory. Lowercasing would conflate distinct profiles
    // on case-sensitive volumes. Keep the established DOS-path hash when possible.
    let directory = std::fs::canonicalize(path)?;
    let bytes = directory.as_os_str().as_encoded_bytes();
    let identity = bytes
        .strip_prefix(br"\\?\")
        .filter(|s| s.get(1..3) == Some(br":\"))
        .unwrap_or(bytes);
    let digest = Sha256::digest(identity);
    let hash: String = digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("liquid-v1-{hash}")
        .to_ns_name::<GenericNamespaced>()
        .map(Name::into_owned)
}

pub fn endpoint(profile: &str) -> io::Result<Name<'static>> {
    let path = profile_dir(profile)?;
    #[cfg(windows)]
    {
        windows_endpoint(&path)
    }
    #[cfg(unix)]
    {
        use interprocess::local_socket::GenericFilePath;
        path.join("control.sock")
            .to_fs_name::<GenericFilePath>()
            .map(Name::into_owned)
    }
}

pub fn listener(profile: &str) -> io::Result<interprocess::local_socket::tokio::Listener> {
    let options = ListenerOptions::new().name(endpoint(profile)?);
    #[cfg(windows)]
    let options = {
        use interprocess::os::windows::{
            local_socket::ListenerOptionsExt, security_descriptor::SecurityDescriptor,
        };
        // Owner rights only. Network logons explicitly denied; no Everyone/Users ACE.
        let sddl = widestring::U16CString::from_str("D:P(D;;GA;;;NU)(A;;GA;;;OW)")
            .map_err(io::Error::other)?;
        options.security_descriptor(SecurityDescriptor::deserialize(&sddl)?)
    };
    #[cfg(unix)]
    let options = options.try_overwrite(true);
    options.create_tokio()
}

pub async fn read_frame<T: DeserializeOwned>(
    reader: &mut (impl AsyncRead + Unpin),
) -> io::Result<T> {
    let len = reader.read_u32_le().await? as usize;
    if len == 0 || len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid control frame length",
        ));
    }
    let mut bytes = vec![0; len];
    reader.read_exact(&mut bytes).await?;
    serde_json::from_slice(&bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid control message"))
}

pub async fn write_frame<T: Serialize>(
    writer: &mut (impl AsyncWrite + Unpin),
    value: &T,
) -> io::Result<()> {
    let bytes = encode_frame(value)?;
    writer.write_u32_le(bytes.len() as u32).await?;
    writer.write_all(&bytes).await?;
    writer.flush().await
}

/// Stop serialization before exceeding the frame budget, including escaping.
/// Checking after to_vec would allocate an arbitrarily large control message.
fn encode_frame<T: Serialize>(value: &T) -> io::Result<Vec<u8>> {
    struct FrameBuffer(Vec<u8>);
    impl std::io::Write for FrameBuffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let required = self
                .0
                .len()
                .checked_add(bytes.len())
                .filter(|length| *length <= MAX_FRAME)
                .ok_or_else(|| io::Error::other("control frame exceeds limit"))?;
            if required > self.0.capacity() {
                let target = self
                    .0
                    .capacity()
                    .saturating_mul(2)
                    .max(4096)
                    .max(required)
                    .min(MAX_FRAME);
                self.0
                    .try_reserve_exact(target - self.0.len())
                    .map_err(io::Error::other)?;
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut buffer = FrameBuffer(Vec::new());
    serde_json::to_writer(&mut buffer, value)
        .map_err(|_| io::Error::other("cannot encode control message within frame limit"))?;
    Ok(buffer.0)
}

pub async fn server_handshake(
    stream: &interprocess::local_socket::tokio::Stream,
    profile: &str,
) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let owner = std::fs::metadata(profile_dir(profile)?)?.uid();
        if stream.peer_creds()?.euid() != Some(owner) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "peer owner mismatch",
            ));
        }
    }
    let hello: Hello = read_frame(&mut &*stream).await?;
    if hello.version != PROTOCOL_VERSION || hello.profile != profile {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incompatible protocol or profile",
        ));
    }
    let key = read_auth_key(profile)?;
    use hmac::Mac;
    let proof = handshake_mac(&key, &hello).finalize().into_bytes().to_vec();
    write_frame(
        &mut &*stream,
        &Welcome {
            version: PROTOCOL_VERSION,
            profile: profile.into(),
            capabilities: [
                "http_sequential",
                "appearance",
                "add",
                "hold_and_start",
                "durable_link_batches",
                "batch_packages",
                "product_queues",
                "reviewed_job_selection",
                "batch_queue_snapshots",
                "transfer_profiles_field_overrides",
                "legacy_add_intent_replay",
                "bounded_library_pages",
                "retirement_receipts",
                "artifact_action_targets",
                "retained_inspection",
                "batch_current_job_projection",
                "list",
                "inspect",
                "cancel",
                "pause",
                "resume_strong_etag",
                "retry_preserving_partial",
                "sha256_reference",
                "replace_source_restart",
                "renew_source_same_resource",
                "bounded_range_scheduler",
                "durable_block_ledger",
                "hierarchical_limits",
                "reference_gated_mirror_restart",
                "observe",
                "provider_resolution",
                "provider_account_vault",
                "signed_descriptor_plugins",
                "scoped_site_discovery",
                "metalink4_sha256",
                "media_segment_ledger",
                "media_component_inventory",
                "workflow_rules",
                "local_automation",
                "torrent_control",
                "file_protocol_control",
                "upload_destinations",
                "lan_pairing",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            proof,
        },
    )
    .await
}

pub fn handshake_mac(key: &[u8; 32], hello: &Hello) -> hmac::Hmac<Sha256> {
    use hmac::{KeyInit, Mac};
    let mut mac = hmac::Hmac::<Sha256>::new_from_slice(key).expect("fixed HMAC key size");
    mac.update(b"liquid-server-v1\0");
    mac.update(&hello.version.to_le_bytes());
    mac.update(hello.profile.as_bytes());
    mac.update(&hello.challenge);
    mac
}

/// Persistent local IPC secret, never sent over the pipe. It authenticates the
/// server before a client discloses an Add command to a potentially squatted name.
pub fn create_auth_key(profile: &str) -> io::Result<()> {
    use std::io::Write;
    let path = profile_dir(profile)?.join("ipc.key");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(path) {
        Ok(mut file) => {
            let mut bytes = [0; 32];
            bytes[..16].copy_from_slice(crate::Uuid::new_v4().as_bytes());
            bytes[16..].copy_from_slice(crate::Uuid::new_v4().as_bytes());
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            read_auth_key(profile)?;
        }
        Err(error) => return Err(error),
    }
    Ok(())
}
pub fn read_auth_key(profile: &str) -> io::Result<[u8; 32]> {
    use std::io::Read;
    let mut file = std::fs::File::open(profile_dir(profile)?.join("ipc.key"))?;
    if file.metadata()?.len() != 32 {
        return Err(io::Error::other(
            "invalid local IPC key; preserve profile for diagnosis",
        ));
    }
    let mut key = [0; 32];
    file.read_exact(&mut key)?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_serialization_checks_escaped_size_before_growing_beyond_limit() {
        let value = "\"".repeat(MAX_FRAME / 2 - 1);
        assert_eq!(encode_frame(&value).unwrap().len(), MAX_FRAME);
        assert!(encode_frame(&(value + "\"")).is_err());
    }

    #[tokio::test]
    async fn failed_serialization_sends_no_partial_frame() {
        let (mut writer, mut reader) = tokio::io::duplex(1);
        assert!(
            write_frame(&mut writer, &"\\".repeat(MAX_FRAME))
                .await
                .is_err()
        );
        drop(writer);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await.unwrap();
        assert!(bytes.is_empty());
    }
    #[tokio::test]
    async fn rejects_oversized_frame_before_allocation() {
        let (mut writer, mut reader) = tokio::io::duplex(16);
        writer.write_u32_le(MAX_FRAME as u32 + 1).await.unwrap();
        assert!(read_frame::<Hello>(&mut reader).await.is_err());
    }
    #[test]
    fn rejects_profile_traversal() {
        for input in ["../escape", "a/b", "", "a\\b"] {
            assert!(profile_dir(input).is_err());
        }
    }
    #[cfg(windows)]
    #[test]
    fn same_profile_directory_has_one_pipe_across_windows_launchers() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Liquid á 東京");
        let path = root.join("data/profiles/default");
        assert_eq!(
            windows_endpoint(&path).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        std::fs::create_dir_all(&path).unwrap();
        let name = windows_endpoint(&path).unwrap();
        let alias = temp
            .path()
            .join("liquid á 東京")
            .join("DATA/profiles/default");
        if alias.is_dir() {
            assert_eq!(name, windows_endpoint(&alias).unwrap());
        }
        assert_eq!(
            name,
            windows_endpoint(&path.canonicalize().unwrap()).unwrap()
        );
        let second = root.join("data/profiles/second");
        std::fs::create_dir(&second).unwrap();
        assert_ne!(name, windows_endpoint(&second).unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn portable_defaults_require_an_exact_sibling_marker_in_bin() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Liquid á 東京");
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let host = bin.join("liquid-native-host.exe");
        let marker = bin.join("liquid.portable");
        let contents = b"Liquid portable v1\n";
        std::fs::write(root.join("liquid.portable"), contents).unwrap();
        assert!(portable_data_dir(&host).unwrap().is_none());
        assert!(
            portable_data_dir(&root.join("liquid.exe"))
                .unwrap()
                .is_none()
        );
        std::fs::write(&marker, b"other folder").unwrap();
        assert_eq!(
            portable_data_dir(&host).unwrap_err().to_string(),
            portable::INVALID_MARKER
        );
        std::fs::write(&marker, b"Liquid portable v2\n").unwrap();
        assert!(portable_data_dir(&host).is_err());
        std::fs::write(&marker, contents).unwrap();
        for dir in [bin.clone(), bin.canonicalize().unwrap()] {
            for name in ["liquid.exe", "liquid-native-host.exe", "liquidd.exe"] {
                assert_eq!(
                    portable_data_dir(&dir.join(name)).unwrap(),
                    Some(root.join("data"))
                );
            }
        }
    }
    #[test]
    fn server_proof_binds_profile_version_and_challenge() {
        use hmac::Mac;
        let hello = Hello {
            version: PROTOCOL_VERSION,
            profile: "test".into(),
            challenge: [1; 32],
        };
        let proof = handshake_mac(&[7; 32], &hello).finalize().into_bytes();
        assert!(handshake_mac(&[7; 32], &hello).verify_slice(&proof).is_ok());
        assert!(
            handshake_mac(&[8; 32], &hello)
                .verify_slice(&proof)
                .is_err()
        );
        let other = Hello {
            challenge: [2; 32],
            ..hello
        };
        assert!(
            handshake_mac(&[7; 32], &other)
                .verify_slice(&proof)
                .is_err()
        );
    }
}
