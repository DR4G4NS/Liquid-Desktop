//! Permissions specific to Darwin. BSD mode bits alone do not cover inherited ACLs.
use std::{ffi::c_void, fs::File, io, os::fd::AsRawFd, ptr};

type Acl = *mut c_void;
type Entry = *mut c_void;

// <sys/acl.h>, Apple Libc/posix1e. These functions are part of libSystem.
unsafe extern "C" {
    fn acl_get_fd_np(fd: libc::c_int, kind: libc::c_uint) -> Acl;
    fn acl_get_entry(acl: Acl, position: libc::c_int, entry: *mut Entry) -> libc::c_int;
    fn acl_get_tag_type(entry: Entry, tag: *mut libc::c_uint) -> libc::c_int;
    fn acl_free(acl: Acl) -> libc::c_int;
}

struct OwnedAcl(Acl);
impl Drop for OwnedAcl {
    fn drop(&mut self) {
        // Our sole allocation is the non-null result returned for this fd.
        unsafe { acl_free(self.0) };
    }
}

pub(super) fn check_acl(file: &File) -> io::Result<()> {
    let acl = unsafe { acl_get_fd_np(file.as_raw_fd(), 0x100) }; // ACL_TYPE_EXTENDED
    if acl.is_null() {
        let e = io::Error::last_os_error();
        return if e.raw_os_error() == Some(libc::ENOENT) {
            Ok(())
        } else {
            Err(e)
        };
    }
    let acl = OwnedAcl(acl);
    let mut position = 0; // ACL_FIRST_ENTRY
    loop {
        let mut entry = ptr::null_mut();
        // The entry pointer is borrowed from the still-live owned ACL.
        if unsafe { acl_get_entry(acl.0, position, &mut entry) } != 0 {
            let e = io::Error::last_os_error();
            // Apple Libc uses EINVAL after the last entry of a valid ACL.
            return if e.raw_os_error() == Some(libc::EINVAL) {
                Ok(())
            } else {
                Err(e)
            };
        }
        let mut tag = 0;
        if unsafe { acl_get_tag_type(entry, &mut tag) } != 0 {
            return Err(io::Error::last_os_error());
        }
        if tag != 2 {
            // ACL_EXTENDED_DENY
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "explicit allow ACL requires manual inspection",
            ));
        }
        position = -1; // ACL_NEXT_ENTRY
    }
}

pub(super) fn source_metadata(file: &File, ancestors: bool) -> io::Result<()> {
    check_acl(file)?;
    if !ancestors {
        // Preserve resource forks, signatures and origin metadata by refusing
        // a byte-only installation of any executable carrying attributes.
        let size = unsafe { libc::flistxattr(file.as_raw_fd(), ptr::null_mut(), 0, 0) };
        if size < 0 {
            return Err(io::Error::last_os_error());
        }
        if size > 0 {
            return Err(io::Error::other(
                "source carries extended attributes; use a locally built host",
            ));
        }
        return Ok(());
    }
    for name in [c"com.apple.quarantine", c"com.apple.provenance"] {
        let size =
            unsafe { libc::fgetxattr(file.as_raw_fd(), name.as_ptr(), ptr::null_mut(), 0, 0, 0) };
        if size >= 0 {
            return Err(io::Error::other(
                "source directory carries macOS origin metadata; use a locally built host",
            ));
        }
        let e = io::Error::last_os_error();
        if e.raw_os_error() != Some(libc::ENOATTR) {
            return Err(e);
        }
    }
    Ok(())
}
