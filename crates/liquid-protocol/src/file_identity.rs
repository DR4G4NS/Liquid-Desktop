//! Identity of an already-open local file, independent of its path or bytes.
//!
//! Identity must be checked together with the checkpoint's content hashes.
//! It neither proves durable storage nor authorizes adoption of an arbitrary
//! file. Filesystems can reuse identifiers after an object is deleted.

use std::{fs::File, io};

use serde::{Deserialize, Serialize};

/// Win32 reserved DOS component names, including the superscript digits
/// documented by Microsoft. Shared by accepting and opening local artifacts.
pub fn is_windows_reserved_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && (stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit()
            || matches!(stem.get(3..), Some("¹" | "²" | "³"))))
}

/// A filesystem identity, kept platform-tagged so unlike schemes never match.
/// Windows IDs remain opaque bytes; they are not GUIDs or native-endian ints.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LocalFileIdentity {
    Windows { volume: u64, id: [u8; 16] },
    Unix { device: u64, inode: u64 },
}

/// Identify the object held by `file`, without reopening or resolving its path.
///
/// On Windows, an unsupported `FileIdInfo` query returns its OS error; there is
/// no 64-bit fallback. The caller remains responsible for checking file type,
/// exclusive writer ownership, content hashes and the remote representation.
#[cfg(windows)]
pub fn identify(file: &File) -> io::Result<LocalFileIdentity> {
    use std::os::windows::io::{AsHandle, AsRawHandle};

    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ID_INFO, FileIdInfo, GetFileInformationByHandleEx,
    };

    let handle = file.as_handle();
    let mut information = FILE_ID_INFO::default();
    let buffer_size = u32::try_from(std::mem::size_of::<FILE_ID_INFO>()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "file identity buffer too large",
        )
    })?;

    // SAFETY: `handle` borrows a live File for this synchronous call. The
    // initialized repr(C) output has the required size/alignment and is
    // exclusively borrowed. Win32 does not retain the pointer or take handle
    // ownership. No output is interpreted unless the call succeeds.
    let succeeded = unsafe {
        GetFileInformationByHandleEx(
            handle.as_raw_handle(),
            FileIdInfo,
            std::ptr::from_mut(&mut information).cast(),
            buffer_size,
        )
    };
    if succeeded == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(LocalFileIdentity::Windows {
        volume: information.VolumeSerialNumber,
        id: information.FileId.Identifier,
    })
}

#[cfg(unix)]
pub fn identify(file: &File) -> io::Result<LocalFileIdentity> {
    use std::os::unix::fs::MetadataExt;

    let metadata = file.metadata()?;
    Ok(LocalFileIdentity::Unix {
        device: metadata.dev(),
        inode: metadata.ino(),
    })
}

#[cfg(not(any(windows, unix)))]
pub fn identify(_file: &File) -> io::Result<LocalFileIdentity> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "local file identity is unavailable on this platform",
    ))
}
