//! Write-once Linux fixture installer. No default home, browser ID or destination.
#[cfg(target_os = "linux")]
mod linux {
    use liquid_native_host::binding::{Binding, FILE_NAME, HOST_NAME, config_root, valid_path};
    use liquid_protocol::transport::profile_dir;
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::ffi::CString;
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};

    fn fail() -> io::Error {
        io::Error::other("invalid_fixture_installation")
    }
    fn real(path: &Path) -> bool {
        valid_path(path)
            && path
                .canonicalize()
                .is_ok_and(|p| p.as_os_str() == path.as_os_str())
    }
    fn private(file: &File) -> io::Result<()> {
        let m = file.metadata()?;
        // geteuid requires no input.
        if !m.is_dir() || m.mode() & 0o7777 != 0o700 || m.uid() != unsafe { libc::geteuid() } {
            return Err(fail());
        }
        Ok(())
    }
    fn child(parent: &File, name: &str) -> io::Result<File> {
        // Fixed, single-component name and pinned private parent directory.
        let n = CString::new(name)?;
        let rc = unsafe { libc::mkdirat(parent.as_raw_fd(), n.as_ptr(), 0o700) };
        if rc == -1 && io::Error::last_os_error().kind() != io::ErrorKind::AlreadyExists {
            return Err(io::Error::last_os_error());
        }
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        let fd = unsafe { libc::openat(parent.as_raw_fd(), n.as_ptr(), flags) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // Take ownership of the new fd exactly once.
        let file = unsafe { File::from_raw_fd(fd) };
        private(&file)?;
        parent.sync_all()?;
        Ok(file)
    }
    fn write_new(parent: &File, name: &str, value: &Value) -> io::Result<()> {
        let n = CString::new(name)?;
        let flags =
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC | libc::O_NOFOLLOW;
        // O_EXCL installs only a fresh file in the pinned directory.
        let fd = unsafe { libc::openat(parent.as_raw_fd(), n.as_ptr(), flags, 0o600) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let mut file = unsafe { File::from_raw_fd(fd) };
        serde_json::to_writer_pretty(&mut file, value)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        parent.sync_all()
    }

    pub fn install() -> io::Result<Value> {
        let mut args = std::env::args().skip(1);
        let mut map = BTreeMap::new();
        while let Some(key) = args.next() {
            if ![
                "--fixture-home",
                "--host",
                "--profile",
                "--intake",
                "--chromium-id",
                "--firefox-id",
            ]
            .contains(&key.as_str())
                || map.insert(key, args.next().ok_or_else(fail)?).is_some()
            {
                return Err(fail());
            }
        }
        let get = |key: &str| map.get(key).ok_or_else(fail);
        let home = PathBuf::from(get("--fixture-home")?);
        if !real(&home)
            || std::env::var_os("HOME").as_deref() != Some(home.as_os_str())
            || config_root().as_deref() != Some(home.join(".config").as_path())
        {
            return Err(fail());
        }
        let home_dir = File::open(&home)?;
        private(&home_dir)?;
        let intake = PathBuf::from(get("--intake")?);
        if !real(&intake) || !intake.starts_with(&home) || intake == home {
            return Err(fail());
        }
        private(&File::open(&intake)?)?;
        let host = PathBuf::from(get("--host")?);
        if !real(&host) || !host.is_file() || host.metadata()?.mode() & 0o111 == 0 {
            return Err(fail());
        }
        let data = std::env::var_os("LIQUID_DATA_DIR")
            .map(PathBuf::from)
            .ok_or_else(fail)?;
        if !valid_path(&data) || !data.starts_with(&home) || data == home {
            return Err(fail());
        }
        for ancestor in data.ancestors().take_while(|p| p != &home) {
            match std::fs::symlink_metadata(ancestor) {
                Ok(m) if m.is_dir() => (),
                Ok(_) => return Err(fail()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
        }
        let config_path = home.join(".config/liquid/native-host/binding.json");
        let chromium_path = home
            .join(".config/chromium/NativeMessagingHosts")
            .join(FILE_NAME);
        let firefox_path = home.join(".mozilla/native-messaging-hosts").join(FILE_NAME);
        let profile = get("--profile")?.to_owned();
        let mut binding = Binding {
            v: 1,
            binding_id: String::new(),
            profile_directory: profile_dir(&profile)?,
            profile,
            intake_directory: intake,
            chromium_origin: format!("chrome-extension://{}/", get("--chromium-id")?),
            firefox_addon_id: get("--firefox-id")?.to_owned(),
            firefox_manifest_path: firefox_path.clone(),
        };
        binding.binding_id = binding.fingerprint().ok_or_else(fail)?;
        if !binding.valid() {
            return Err(fail());
        }
        let config = child(&home_dir, ".config")?;
        let binding_dir = child(&child(&config, "liquid")?, "native-host")?;
        let chromium_dir = child(&child(&config, "chromium")?, "NativeMessagingHosts")?;
        let firefox_dir = child(&child(&home_dir, ".mozilla")?, "native-messaging-hosts")?;
        for path in [&config_path, &chromium_path, &firefox_path] {
            match std::fs::symlink_metadata(path) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                _ => return Err(fail()),
            }
        }
        let common =
            json!({"name":HOST_NAME,"type":"stdio","path":host,"description":"Liquid link review"});
        let mut chromium = common.clone();
        chromium["allowed_origins"] = json!([binding.chromium_origin]);
        let mut firefox = common;
        firefox["allowed_extensions"] = json!([binding.firefox_addon_id]);
        write_new(&chromium_dir, FILE_NAME, &chromium)?;
        write_new(&firefox_dir, FILE_NAME, &firefox)?;
        write_new(
            &binding_dir,
            "binding.json",
            &serde_json::to_value(&binding)?,
        )?;
        Ok(
            json!({"scope":"linux-laboratory-only","binding_id":binding.binding_id,"config":config_path,"chromium_manifest":chromium_path,"firefox_manifest":firefox_path,"browser_execution_verified":false}),
        )
    }
}
#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    match linux::install() {
        Ok(paths) => {
            println!("{paths}");
            std::process::ExitCode::SUCCESS
        }
        Err(_) => {
            eprintln!("fixture_installation_failed");
            std::process::ExitCode::FAILURE
        }
    }
}
#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("native_platform_unsupported");
    std::process::ExitCode::FAILURE
}
