use super::{
    blocked,
    model::{FileId, Stage, file_state},
};
use crate::browser_integration::ArtifactState;
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    ptr,
};
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{GENERIC_READ, GENERIC_WRITE},
    Storage::FileSystem::*,
};

/// Pin each existing directory, including the ancestors of LOCALAPPDATA, against
/// rename. Reject junctions in the chain. Only create strictly beneath the base.
pub(super) fn pin(base: &Path, dir: &Path, create: bool) -> io::Result<Vec<File>> {
    if !dir.starts_with(base) {
        return Err(blocked());
    }
    let mut held = Vec::new();
    for part in dir.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let options = || {
            let mut o = OpenOptions::new();
            o.access_mode(FILE_READ_ATTRIBUTES)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
            o
        };
        let handle = match options().open(part) {
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    && part != base
                    && part.starts_with(base) =>
            {
                if !create {
                    break;
                }
                match std::fs::create_dir(part) {
                    Ok(()) => (),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                    Err(e) => return Err(e),
                }
                options().open(part)?
            }
            r => r?,
        };
        let m = handle.metadata()?;
        if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(blocked());
        }
        held.push(handle);
    }
    Ok(held)
}
pub(super) fn lock(dir: &Path) -> io::Result<File> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dir.join("registration-v1.lock"))
        .map_err(|e| {
            if e.raw_os_error() == Some(32) {
                io::Error::from(io::ErrorKind::WouldBlock)
            } else {
                e
            }
        })?;
    if !lock.metadata()?.is_file()
        || lock.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    {
        return Err(blocked());
    }
    Ok(lock)
}
fn identity(f: &File) -> io::Result<FileId> {
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut i) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if i.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
        return Err(blocked());
    }
    let number = (u64::from(i.nFileIndexHigh) << 32) | u64::from(i.nFileIndexLow);
    if number == 0 {
        return Err(blocked());
    }
    Ok(FileId {
        volume: i.dwVolumeSerialNumber,
        number,
    })
}
pub(super) fn inspect(
    path: &Path,
    expected: &[u8],
    proof: Option<&Stage>,
    delete: bool,
) -> io::Result<(ArtifactState, Option<File>)> {
    let access = GENERIC_READ | if delete { DELETE } else { 0 };
    let f = match OpenOptions::new()
        .access_mode(access)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((ArtifactState::Missing, None)),
        Err(e) => return Err(e),
    };
    let id = identity(&f)?;
    let mut b = Vec::new();
    if f.metadata()?.len() == expected.len() as u64 {
        (&f).take(expected.len() as u64 + 1).read_to_end(&mut b)?;
    }
    let state = file_state(Some((id, b == expected)), proof.map(|s| s.file));
    Ok((state, Some(f)))
}
pub(super) fn stage_path(dir: &Path, nonce: Uuid) -> PathBuf {
    dir.join(format!(".liquid-{nonce}.stage"))
}
pub(super) fn prepare(dir: &Path, bytes: &[u8]) -> io::Result<(Stage, File)> {
    let nonce = Uuid::new_v4();
    let mut f = OpenOptions::new()
        // Rust validates create_new against its write flag before CreateFileW.
        // The explicit access mask still determines the actual handle rights.
        .write(true)
        .access_mode(GENERIC_READ | GENERIC_WRITE | DELETE)
        .create_new(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(stage_path(dir, nonce))?;
    // A killed writer cannot leave a partial public manifest. Before journaling
    // this unguessable stage, request deletion on handle close, including crash.
    disposition(&f, true)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok((
        Stage {
            nonce,
            file: identity(&f)?,
        },
        f,
    ))
}
pub(super) fn disposition(f: &File, delete: bool) -> io::Result<()> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: delete };
    if unsafe {
        SetFileInformationByHandle(
            f.as_raw_handle(),
            FileDispositionInfo,
            ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
pub(super) fn publish(f: &File, path: &Path) -> io::Result<()> {
    // Rename the verified handle, never a pathname another writer could replace.
    // A false ReplaceIfExists field makes an occupied destination a conflict.
    let name: Vec<u16> = path.as_os_str().encode_wide().collect();
    if name.is_empty() || name.len() >= 32767 || name.contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let offset = offset_of!(FILE_RENAME_INFO, FileName);
    let name_bytes = name.len() * size_of::<u16>();
    // FileNameLength excludes the NUL. Allocate it explicitly even when the
    // last character ends on an alignment boundary, as for directory renames.
    let bytes = (offset + name_bytes + size_of::<u16>()).max(size_of::<FILE_RENAME_INFO>());
    let mut storage = vec![0usize; bytes.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: the aligned, zeroed allocation includes the fixed fields, all
    // UTF-16 units and a final zero. The synchronous call borrows the live
    // handle and storage. RootDirectory and ReplaceIfExists stay zero.
    unsafe {
        (*info).FileNameLength = name_bytes as u32;
        ptr::copy_nonoverlapping(
            name.as_ptr(),
            storage.as_mut_ptr().cast::<u8>().add(offset).cast::<u16>(),
            name.len(),
        );
        if SetFileInformationByHandle(f.as_raw_handle(), FileRenameInfo, info.cast(), bytes as u32)
            == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_stage_and_foreign_manifest_preserve_files_in_a_private_directory() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join("Recepción 東京");
        std::fs::create_dir(&dir).unwrap();
        let bytes = b"verified manifest";
        let (scratch, scratch_handle) = prepare(&dir, bytes).unwrap();
        let scratch_path = stage_path(&dir, scratch.nonce);
        drop(scratch_handle);
        assert!(!scratch_path.exists(), "uncommitted stage must disappear");
        let (stored, managed) = prepare(&dir, bytes).unwrap();
        disposition(&managed, false).unwrap();
        drop(managed); // simulate exit after the journal recorded this identity
        let stage = stage_path(&dir, stored.nonce);
        let (state, found) = inspect(&stage, bytes, Some(&stored), true).unwrap();
        assert_eq!(state, ArtifactState::Owned);
        let found = found.unwrap();
        // Exercise the boundary where rounding the payload to whole words
        // leaves no spare byte for the terminating UTF-16 zero.
        let mut target = dir.join("liquid.native_host.json");
        while !(offset_of!(FILE_RENAME_INFO, FileName)
            + target.as_os_str().encode_wide().count() * size_of::<u16>())
        .is_multiple_of(size_of::<usize>())
        {
            target.as_mut_os_string().push("x");
        }
        std::fs::write(&target, bytes).unwrap();
        assert!(publish(&found, &target).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), bytes);
        assert_eq!(
            inspect(&target, bytes, Some(&stored), false).unwrap().0,
            ArtifactState::Foreign
        );
        std::fs::remove_file(&target).unwrap(); // test-owned conflicting file
        publish(&found, &target).unwrap();
        drop(found);
        let (state, published) = inspect(&target, bytes, Some(&stored), true).unwrap();
        assert_eq!(state, ArtifactState::Owned);
        disposition(&published.unwrap(), true).unwrap();
        assert!(!stage.exists() && !target.exists());
    }
}
