//! NTFS publication and removal always operate on the verified handle.
//! The directory chain is pinned without delete sharing and never follows
//! reparse points. File flushes cannot certify power loss on the device.
use crate::file_identity::{LocalFileIdentity, identify};
use std::{
    fs::{File, OpenOptions},
    io,
    mem::{offset_of, size_of, size_of_val},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, Prefix},
};
use windows_sys::{
    Wdk::Storage::FileSystem::{FILE_LINK_INFORMATION, FileLinkInformation, NtSetInformationFile},
    Win32::{
        Foundation::RtlNtStatusToDosError,
        Storage::FileSystem::{
            DELETE, FILE_ADD_FILE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
            FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_STANDARD_INFO, FILE_TRAVERSE,
            FileDispositionInfo, FileRenameInfo, FileStandardInfo, GetFileInformationByHandleEx,
            SetFileInformationByHandle,
        },
        System::IO::IO_STATUS_BLOCK,
    },
};

fn invalid() -> io::Error {
    io::ErrorKind::InvalidInput.into()
}

pub(crate) fn valid_path(path: &Path) -> bool {
    path.is_absolute()
        && path.components().all(|part| match part {
            Component::Prefix(prefix) => matches!(
                prefix.kind(),
                Prefix::Disk(_)
                    | Prefix::VerbatimDisk(_)
                    | Prefix::UNC(_, _)
                    | Prefix::VerbatimUNC(_, _)
            ),
            Component::RootDir => true,
            Component::Normal(part) => part.to_str().is_some_and(|s| {
                s.encode_utf16().count() <= 255
                    && !s.ends_with(['.', ' '])
                    && !s.contains([':', '*', '?', '"', '<', '>', '|', '/'])
                    && !s.chars().any(char::is_control)
                    && !liquid_protocol::file_identity::is_windows_reserved_name(s)
            }),
            _ => false,
        })
}

/// Keep the returned handles alive through the last path-dependent operation.
pub(crate) fn pin_directory(path: &Path) -> io::Result<Vec<File>> {
    if !valid_path(path) || path.components().count() > 128 {
        return Err(invalid());
    }
    let mut guards = Vec::new();
    for dir in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let handle = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(dir)?;
        let metadata = handle.metadata()?;
        if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(invalid());
        }
        guards.push(handle);
    }
    Ok(guards)
}

pub(crate) fn regular(file: &File) -> io::Result<()> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(invalid());
    }
    Ok(())
}

/// Verify the source directory by its full FileIdInfo, then rename the same
/// handle. Neither a swapped source nor a pre-existing target can be adopted.
pub(crate) fn rename_directory(
    source: &Path,
    dest: &Path,
    expected: &LocalFileIdentity,
) -> io::Result<()> {
    if !valid_path(source) || !valid_path(dest) || source.parent() != dest.parent() {
        return Err(invalid());
    }
    let _pinned = pin_directory(dest.parent().ok_or_else(invalid)?)?;
    let dir = OpenOptions::new()
        .access_mode(DELETE | FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(source)?;
    let metadata = dir.metadata()?;
    if !metadata.is_dir()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || identify(&dir)? != *expected
    {
        return Err(invalid());
    }
    let name: Vec<_> = dest.as_os_str().encode_wide().collect();
    if name.len() >= 32767 {
        return Err(invalid());
    }
    let bytes = name.len() * size_of::<u16>();
    let len = (offset_of!(FILE_RENAME_INFO, FileName) + bytes + size_of::<u16>())
        .max(size_of::<FILE_RENAME_INFO>());
    let mut storage = vec![0usize; len.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: the pointer-aligned buffer includes the absolute UTF-16 name
    // and terminator. RootDirectory and ReplaceIfExists remain zero. The
    // live DELETE handle and allocation are borrowed synchronously.
    let ok = unsafe {
        (*info).FileNameLength = bytes as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            name.len(),
        );
        SetFileInformationByHandle(dir.as_raw_handle(), FileRenameInfo, info.cast(), len as u32)
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(crate) fn open_stage(path: &Path, new: bool) -> io::Result<File> {
    if !valid_path(path) {
        return Err(invalid());
    }
    let _pinned = pin_directory(path.parent().ok_or_else(invalid)?)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(new)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    regular(&file)?;
    Ok(file)
}

/// A checkpoint reopened for writes must not already have a published name.
pub(crate) fn single_link(file: &File) -> io::Result<bool> {
    let mut info = FILE_STANDARD_INFO::default();
    // SAFETY: a live borrowed file and initialized output of the documented size
    // are held throughout the synchronous GetFileInformationByHandleEx call.
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileStandardInfo,
            std::ptr::from_mut(&mut info).cast(),
            size_of_val(&info) as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(info.NumberOfLinks == 1 && !info.DeletePending && !info.Directory)
}

pub(crate) fn link_verified(file: &File, dest: &Path) -> io::Result<()> {
    if !valid_path(dest) {
        return Err(invalid());
    }
    regular(file)?;
    let dir = dest.parent().ok_or_else(invalid)?;
    let _pinned = pin_directory(dir)?;
    let parent = OpenOptions::new()
        .access_mode(FILE_ADD_FILE | FILE_TRAVERSE)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dir)?;
    let name: Vec<u16> = dest
        .file_name()
        .ok_or_else(invalid)?
        .encode_wide()
        .collect();
    let bytes = name.len() * size_of::<u16>();
    let len = (offset_of!(FILE_LINK_INFORMATION, FileName) + bytes)
        .max(size_of::<FILE_LINK_INFORMATION>());
    // Pointer-aligned storage includes the variable-length UTF-16 suffix.
    // Zeroed flags prohibit replacement, even when the names have equal bytes.
    let mut storage = vec![0usize; len.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<FILE_LINK_INFORMATION>();
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY: storage covers the ABI header and the non-NUL-terminated name.
    // Both handles are synchronous, borrowed and live for this call.
    let rc = unsafe {
        (*info).RootDirectory = parent.as_raw_handle();
        (*info).FileNameLength = bytes as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            name.len(),
        );
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            info.cast(),
            len as u32,
            FileLinkInformation,
        )
    };
    if rc < 0 {
        // SAFETY: this status translation does not dereference pointers.
        return Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(rc) } as i32,
        ));
    }
    file.sync_all()
}

/// Delete the matching *name* only, keeping any other hard links intact.
pub(crate) fn remove_verified(path: &Path, expected: &LocalFileIdentity) -> io::Result<()> {
    if !valid_path(path) {
        return Err(invalid());
    }
    let _pinned = pin_directory(path.parent().ok_or_else(invalid)?)?;
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES | DELETE)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    regular(&file)?;
    if identify(&file)? != *expected {
        return Err(invalid());
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the live DELETE handle names exactly the object compared above.
    // Windows copies this fixed-size structure before returning.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            std::ptr::from_ref(&disposition).cast(),
            size_of_val(&disposition) as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write};

    #[test]
    fn only_the_hashed_handle_can_publish_and_cleanup_the_stage() {
        let dir = tempfile::tempdir().unwrap();
        let stage = dir.path().join("working");
        let output = dir.path().join("vídeo 東京.tmp");
        let mut file = open_stage(&stage, true).unwrap();
        file.write_all(b"bound bytes").unwrap();
        file.sync_all().unwrap();
        let id = identify(&file).unwrap();
        assert!(single_link(&file).unwrap());
        assert!(fs::rename(&stage, dir.path().join("other")).is_err());
        assert!(OpenOptions::new().write(true).open(&stage).is_err());
        link_verified(&file, &output).unwrap();
        assert_eq!(
            link_verified(&file, &output).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(!single_link(&file).unwrap());
        drop(file);
        assert_eq!(identify(&File::open(&output).unwrap()).unwrap(), id);
        remove_verified(&stage, &id).unwrap();
        assert!(!stage.exists());
        fs::write(&stage, b"bound bytes").unwrap();
        assert!(remove_verified(&stage, &id).is_err());
        assert_eq!(fs::read(&stage).unwrap(), b"bound bytes");
        assert_eq!(fs::read(&output).unwrap(), b"bound bytes");
    }

    #[test]
    fn directory_publication_requires_the_original_identity_and_a_free_name() {
        let tmp = tempfile::tempdir().unwrap();
        let stage = tmp.path().join("temporal");
        let output = tmp.path().join("vídeos 東京");
        fs::create_dir(&stage).unwrap();
        fs::create_dir(&output).unwrap();
        let id = identify(pin_directory(&stage).unwrap().last().unwrap()).unwrap();
        assert!(rename_directory(&stage, &output, &id).is_err());
        assert!(rename_directory(&output, &tmp.path().join("other"), &id).is_err());
        fs::remove_dir(&output).unwrap();
        rename_directory(&stage, &output, &id).unwrap();
        assert!(!stage.exists());
        assert_eq!(
            identify(pin_directory(&output).unwrap().last().unwrap()).unwrap(),
            id
        );
    }

    #[test]
    fn destination_components_and_parent_renames_are_checked() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("private");
        fs::create_dir(&folder).unwrap();
        let _pin = pin_directory(&folder).unwrap();
        assert!(fs::rename(&folder, dir.path().join("renamed")).is_err());
        for bad in [
            "lpt¹.txt",
            "file:stream",
            "CON",
            "part.",
            "../file",
            "bad|name",
        ] {
            assert!(!valid_path(&folder.join(bad)));
        }
    }
}
