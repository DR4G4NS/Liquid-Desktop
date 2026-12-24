//! Publish the exact object already hashed by the worker. The temporary
//! pathname may have been renamed while the descriptor was open.
use std::{
    ffi::CString,
    fs::File,
    io,
    os::{fd::AsRawFd, unix::ffi::OsStrExt},
    path::Path,
};

pub(crate) fn link_verified(file: &File, destination: &Path) -> io::Result<()> {
    let destination = CString::new(destination.as_os_str().as_bytes())?;
    let fd = file.as_raw_fd();
    // SAFETY: file holds fd through the call and both NUL-terminated buffers
    // live until return. linkat fails with EEXIST instead of replacing.
    if unsafe {
        libc::linkat(
            fd,
            c"".as_ptr(),
            libc::AT_FDCWD,
            destination.as_ptr(),
            libc::AT_EMPTY_PATH,
        )
    } == 0
    {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    // AT_EMPTY_PATH may require CAP_DAC_READ_SEARCH. Linux also documents
    // following the procfs fd link for an unprivileged hard link.
    if !matches!(
        error.raw_os_error(),
        Some(libc::EPERM | libc::ENOENT | libc::EINVAL)
    ) {
        return Err(error);
    }
    let held = CString::new(format!("/proc/self/fd/{fd}"))?;
    // SAFETY: both pointers are valid C strings, AT_FDCWD needs no ownership.
    if unsafe {
        libc::linkat(
            libc::AT_FDCWD,
            held.as_ptr(),
            libc::AT_FDCWD,
            destination.as_ptr(),
            libc::AT_SYMLINK_FOLLOW,
        )
    } == 0
    {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::MetadataExt};

    #[test]
    fn replaced_name_cannot_publish_a_different_inode() {
        let dir = tempfile::tempdir().unwrap();
        let temporary = dir.path().join("temporary");
        let destination = dir.path().join("published");
        fs::write(&temporary, b"verified").unwrap();
        let held = File::open(&temporary).unwrap();
        fs::rename(&temporary, dir.path().join("original")).unwrap();
        fs::write(&temporary, b"replaced").unwrap();
        link_verified(&held, &destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"verified");
        assert_eq!(
            held.metadata().unwrap().ino(),
            destination.metadata().unwrap().ino()
        );
        assert_eq!(
            link_verified(&held, &destination).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(temporary).unwrap(), b"replaced");
    }

    #[test]
    fn removed_inode_is_never_replaced_by_reopening_the_name() {
        let dir = tempfile::tempdir().unwrap();
        let temporary = dir.path().join("temp");
        let destination = dir.path().join("final");
        fs::write(&temporary, b"verified").unwrap();
        let held = File::open(&temporary).unwrap();
        fs::remove_file(&temporary).unwrap();
        fs::write(&temporary, b"other").unwrap();
        assert!(link_verified(&held, &destination).is_err());
        assert!(!destination.exists());
    }
}
