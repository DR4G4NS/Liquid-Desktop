use crate::browser_integration::files::{self, TAG, bound_tag};
pub use crate::browser_integration::files::{LIMIT, copy_digest, error, uid};
use std::{
    ffi::{CStr, CString},
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::PermissionsExt,
    },
    path::Path,
};
pub fn directory(path: &Path, create: bool, private_root: &Path) -> io::Result<Option<File>> {
    files::walk(path, private_root, |parent, name| {
        if !create {
            return Ok(false);
        }
        // parent pins the verified ancestor and name is one validated component.
        if unsafe { libc::mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o700) } < 0
            && io::Error::last_os_error().kind() != io::ErrorKind::AlreadyExists
        {
            return Err(io::Error::last_os_error());
        }
        parent.sync_all()?;
        Ok(true)
    })
}
pub fn lock(dir: &File, shared: bool) -> io::Result<()> {
    files::lock(dir, shared).map_err(|e| {
        if e.kind() == io::ErrorKind::WouldBlock {
            error("another installer or diagnostic is active")
        } else {
            e
        }
    })
}
fn fd(raw: i32) -> io::Result<File> {
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    // The kernel just returned an owned descriptor.
    Ok(unsafe { File::from_raw_fd(raw) })
}
#[cfg(target_os = "linux")]
pub fn publish(
    dir: &File,
    name: &CStr,
    tag: &str,
    mode: u32,
    reader: impl Read,
    expected: &str,
) -> io::Result<()> {
    // O_TMPFILE keeps incomplete bytes unreachable. On unsupported storage
    // return a capability error instead of using a racy named temporary.
    let mut tmp = fd(unsafe {
        libc::openat(
            dir.as_raw_fd(),
            c".".as_ptr(),
            libc::O_TMPFILE | libc::O_WRONLY | libc::O_CLOEXEC,
            0o600,
        )
    })?;
    if copy_digest(reader, &mut tmp)?.0 != expected {
        return Err(error("source changed after plan"));
    }
    let tag = bound_tag(&tmp, tag)?;
    tmp.set_permissions(std::fs::Permissions::from_mode(mode))?;
    if unsafe {
        libc::fsetxattr(
            tmp.as_raw_fd(),
            TAG.as_ptr(),
            tag.as_ptr().cast(),
            tag.len(),
            libc::XATTR_CREATE,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }
    tmp.sync_all()?;
    // /proc/self/fd resolves to this open unnamed inode; AT_SYMLINK_FOLLOW
    // permits an unprivileged link without the CAP_DAC_READ_SEARCH prerequisite
    // of AT_EMPTY_PATH. linkat never replaces a competing directory entry.
    let proc_fd = CString::new(format!("/proc/self/fd/{}", tmp.as_raw_fd()))?;
    if unsafe {
        libc::linkat(
            libc::AT_FDCWD,
            proc_fd.as_ptr(),
            dir.as_raw_fd(),
            name.as_ptr(),
            libc::AT_SYMLINK_FOLLOW,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }
    dir.sync_all()
}
pub fn move_new(dir: &File, from: &CStr, to: &CStr) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    let rc = unsafe {
        libc::renameat2(
            dir.as_raw_fd(),
            from.as_ptr(),
            dir.as_raw_fd(),
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    #[cfg(target_os = "macos")]
    let rc = unsafe {
        libc::renameatx_np(
            dir.as_raw_fd(),
            from.as_ptr(),
            dir.as_raw_fd(),
            to.as_ptr(),
            libc::RENAME_EXCL,
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    dir.sync_all()
}
pub fn unlink(dir: &File, name: &CStr) -> io::Result<()> {
    if unsafe { libc::unlinkat(dir.as_raw_fd(), name.as_ptr(), 0) } < 0 {
        return Err(io::Error::last_os_error());
    }
    dir.sync_all()
}

#[cfg(target_os = "macos")]
pub fn publish(
    dir: &File,
    name: &CStr,
    tag: &str,
    mode: u32,
    reader: impl Read,
    expected: &str,
) -> io::Result<()> {
    // One recoverable staging name per target bounds residue after power loss.
    // RENAME_EXCL publishes the completed sibling without replacing other files.
    const STAGE_TAG: &CStr = c"org.liquid.native-install.stage.v1";
    let staging = CString::new(format!(".liquid-{}.partial", name.to_string_lossy()))?;
    let prefix = format!("liquid-stage-v1:{}", name.to_string_lossy());
    if let Some(left) = files::read(dir, &staging)? {
        let metadata = left.metadata()?;
        let expected_tag = bound_tag(&left, &prefix)?;
        let mut marker = [0u8; 256];
        // A stored inode+role distinguishes an owned interrupted write from a
        // copied or unrelated staging file even if all bytes are identical.
        let n = unsafe {
            libc::fgetxattr(
                left.as_raw_fd(),
                STAGE_TAG.as_ptr(),
                marker.as_mut_ptr().cast(),
                marker.len(),
                0,
                0,
            )
        };
        if ![0o600, mode]
            .into_iter()
            .any(|m| files::structured_file(&metadata, m))
            || usize::try_from(n).ok().and_then(|n| marker.get(..n))
                != Some(expected_tag.as_bytes())
        {
            return Err(error(
                "unrecognised .liquid-*.partial staging file retained; inspect the target directory",
            ));
        }
        unlink(dir, &staging)?;
    }
    let mut tmp = fd(unsafe {
        libc::openat(
            dir.as_raw_fd(),
            staging.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            0o600 as libc::c_int,
        )
    })?;
    let result = (|| {
        crate::browser_integration::darwin::check_acl(&tmp)?;
        let stage_tag = bound_tag(&tmp, &prefix)?;
        if unsafe {
            libc::fsetxattr(
                tmp.as_raw_fd(),
                STAGE_TAG.as_ptr(),
                stage_tag.as_ptr().cast(),
                stage_tag.len(),
                0,
                libc::XATTR_CREATE,
            )
        } < 0
        {
            return Err(io::Error::last_os_error());
        }
        if copy_digest(reader, &mut tmp)?.0 != expected {
            return Err(error("source changed after plan"));
        }
        let value = bound_tag(&tmp, tag)?;
        tmp.set_permissions(std::fs::Permissions::from_mode(mode))?;
        if unsafe {
            libc::fsetxattr(
                tmp.as_raw_fd(),
                TAG.as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                0,
                libc::XATTR_CREATE,
            )
        } < 0
        {
            return Err(io::Error::last_os_error());
        }
        tmp.sync_all()?;
        // Both entries are in the same verified directory and the input fd
        // stays open until after the exclusive atomic rename.
        move_new(dir, &staging, name)
    })();
    if result.is_err() {
        // The installation lock excludes other Liquid writers. Remove only
        // the sibling still referring to this open, unique staging inode.
        use std::os::unix::fs::MetadataExt;
        if let (Ok(Some(entry)), Ok(m)) = (files::read(dir, &staging), tmp.metadata())
            && let Ok(n) = entry.metadata()
            && n.dev() == m.dev()
            && n.ino() == m.ino()
        {
            let _ = unlink(dir, &staging);
        }
    }
    result
}
