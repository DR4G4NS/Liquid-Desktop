use super::binding::valid_path;
use sha2::{Digest, Sha256};
use std::ffi::{CStr, CString};
use std::fs::{File, Metadata};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path};

pub const LIMIT: u64 = 128 * 1024 * 1024;
pub const TAG: &CStr = c"user.liquid.native-install.v1";
pub fn error(s: &'static str) -> io::Error {
    io::Error::other(s)
}
fn fd(raw: i32) -> io::Result<File> {
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    // The kernel just returned an owned descriptor.
    Ok(unsafe { File::from_raw_fd(raw) })
}
pub fn uid() -> u32 {
    unsafe { libc::geteuid() }
}
fn child_dir(parent: &File, component: &CStr) -> io::Result<File> {
    // One validated component, pinned parent and no symlink traversal.
    fd(unsafe {
        libc::openat(
            parent.as_raw_fd(),
            component.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW,
        )
    })
}
/// Ancestors may be shared system directories. Liquid's own two protected
/// directories must already be private, or be newly created with 0700.
pub fn directory(path: &Path, private_root: &Path) -> io::Result<Option<File>> {
    walk(path, private_root, |_, _| Ok(false))
}
/// The installer can provision missing components. Snapshot callers only use
/// directory(), whose callback always stops the walk at the first missing name.
pub fn walk(
    path: &Path,
    private_root: &Path,
    mut missing: impl FnMut(&File, &CStr) -> io::Result<bool>,
) -> io::Result<Option<File>> {
    if !valid_path(path) {
        return Err(error("invalid absolute directory"));
    }
    let mut dir = File::open("/")?;
    let mut prefix = std::path::PathBuf::from("/");
    for component in path.components() {
        let Component::Normal(name) = component else {
            continue;
        };
        let name_c = CString::new(name.as_bytes())?;
        prefix.push(name);
        dir = match child_dir(&dir, &name_c) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if !missing(&dir, &name_c)? {
                    return Ok(None);
                }
                child_dir(&dir, &name_c)?
            }
            Err(e) => return Err(e),
        };
        #[cfg(target_os = "macos")]
        super::darwin::check_acl(&dir)?;
        let m = dir.metadata()?;
        let trusted_owner = m.uid() == 0 || m.uid() == uid();
        let sticky_root = m.uid() == 0 && m.mode() & 0o1000 != 0;
        if !trusted_owner || m.mode() & 0o022 != 0 && !sticky_root {
            return Err(error("unsafe directory owner or write permissions"));
        }
        if prefix.starts_with(private_root) && (m.uid() != uid() || m.mode() & 0o7777 != 0o700) {
            return Err(error(
                "Liquid configuration directories require owner and mode 0700",
            ));
        }
        if prefix == path && m.uid() != uid() {
            return Err(error("installation directory is not owned by this user"));
        }
    }
    Ok(Some(dir))
}
pub fn lock(dir: &File, shared: bool) -> io::Result<()> {
    let mode = if shared { libc::LOCK_SH } else { libc::LOCK_EX };
    // Bound to the open descriptor; never wait for another client/installer.
    if unsafe { libc::flock(dir.as_raw_fd(), mode | libc::LOCK_NB) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(target_os = "linux")]
pub fn read(dir: &File, name: &CStr) -> io::Result<Option<File>> {
    // Inspect a pinned inode before opening its data. O_PATH does not open
    // devices, block on FIFOs, or traverse the final symlink.
    let raw = unsafe {
        libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            libc::O_PATH | libc::O_CLOEXEC | libc::O_NOFOLLOW,
        )
    };
    match fd(raw) {
        Ok(f) if f.metadata()?.is_file() => {
            File::open(format!("/proc/self/fd/{}", f.as_raw_fd())).map(Some)
        }
        Ok(f) => Ok(Some(f)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
#[cfg(target_os = "macos")]
pub fn read(dir: &File, name: &CStr) -> io::Result<Option<File>> {
    // Inspect a single component relative to a pinned, trusted directory.
    let mut before = std::mem::MaybeUninit::<libc::stat>::uninit();
    if unsafe {
        libc::fstatat(
            dir.as_raw_fd(),
            name.as_ptr(),
            before.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } < 0
    {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::NotFound {
            Ok(None)
        } else {
            Err(error)
        };
    }
    let before = unsafe { before.assume_init() };
    if before.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err(io::Error::from_raw_os_error(libc::ENXIO));
    }
    let file = fd(unsafe {
        libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NOCTTY | libc::O_NONBLOCK,
        )
    })?;
    super::darwin::check_acl(&file)?;
    let after = file.metadata()?;
    if !after.is_file() || after.dev() != before.st_dev as u64 || after.ino() != before.st_ino {
        return Err(error("directory entry changed during inspection"));
    }
    Ok(Some(file))
}

pub fn structured_file(m: &Metadata, mode: u32) -> bool {
    m.is_file()
        && m.uid() == uid()
        && m.mode() & 0o7777 == mode
        && m.nlink() == 1
        && m.len() <= LIMIT
}
pub fn bound_tag(f: &File, prefix: &str) -> io::Result<String> {
    let m = f.metadata()?;
    Ok(format!("{prefix}:{}:{}", m.dev(), m.ino()))
}
pub fn tag(f: &File) -> io::Result<Option<Vec<u8>>> {
    let mut bytes = [0u8; 256];
    // A short fixed buffer bounds even a preexisting unrelated attribute.
    #[cfg(target_os = "linux")]
    let n = unsafe {
        libc::fgetxattr(
            f.as_raw_fd(),
            TAG.as_ptr(),
            bytes.as_mut_ptr().cast(),
            bytes.len(),
        )
    };
    #[cfg(target_os = "macos")]
    let n = unsafe {
        libc::fgetxattr(
            f.as_raw_fd(),
            TAG.as_ptr(),
            bytes.as_mut_ptr().cast(),
            bytes.len(),
            0,
            0,
        )
    };
    #[cfg(target_os = "macos")]
    const ABSENT: i32 = libc::ENOATTR;
    #[cfg(target_os = "linux")]
    const ABSENT: i32 = libc::ENODATA;
    if n < 0 {
        let e = io::Error::last_os_error();
        return match e.raw_os_error() {
            Some(ABSENT | libc::ERANGE) => Ok(None),
            _ => Err(e),
        };
    }
    Ok(Some(bytes[..n as usize].to_vec()))
}
pub fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        use std::fmt::Write;
        write!(text, "{byte:02x}").expect("writing to String");
    }
    text
}
pub fn copy_digest(reader: impl Read, mut destination: impl Write) -> io::Result<(String, u64)> {
    let mut sha = Sha256::new();
    let mut n = 0u64;
    let mut reader = reader.take(LIMIT + 1);
    let mut buf = [0u8; 64 * 1024];
    loop {
        let got = reader.read(&mut buf)?;
        if got == 0 {
            break;
        }
        n += got as u64;
        if n > LIMIT {
            return Err(error("file exceeds 128 MiB"));
        }
        sha.update(&buf[..got]);
        destination.write_all(&buf[..got])?;
    }
    Ok((hex(&sha.finalize()), n))
}
