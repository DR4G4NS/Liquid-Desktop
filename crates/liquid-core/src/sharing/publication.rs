//! Publish from the already verified open file without replacing a destination.
#[cfg(target_os = "linux")]
pub(super) use crate::publication_linux::link_verified as publish_new;
#[cfg(windows)]
pub(super) use crate::publication_windows::link_verified as publish_new;
#[cfg(not(any(windows, target_os = "linux")))]
use std::{fs::File, io, path::Path};

#[cfg(target_os = "macos")]
pub(super) fn publish_new(file: &File, dest: &Path) -> io::Result<()> {
    use std::{
        ffi::CString,
        os::{fd::AsRawFd, unix::ffi::OsStrExt},
    };
    let parent = File::open(dest.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let name = CString::new(
        dest.file_name()
            .ok_or(io::ErrorKind::InvalidInput)?
            .as_bytes(),
    )?;
    // fclonefileat clones the held descriptor and fails with EEXIST. APFS or
    // another volume implementing clonefile is required; no pathname fallback.
    // SAFETY: file, directory descriptor, and terminated name live across the call.
    if unsafe { libc::fclonefileat(file.as_raw_fd(), parent.as_raw_fd(), name.as_ptr(), 0) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub(super) fn publish_new(_file: &File, _dest: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
