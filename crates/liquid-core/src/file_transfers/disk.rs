use super::*;
use liquid_protocol::file_identity::{LocalFileIdentity, identify};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
};
pub(super) const CHUNK: usize = 64 * 1024;
pub(super) const OVERLAP: usize = 8192;

pub(super) fn fresh_path(output: &Path) -> Result<PathBuf, Problem> {
    Ok(output
        .parent()
        .ok_or_else(invalid)?
        .join(format!(".liquid-{}.part", Uuid::new_v4())))
}
pub(super) fn synchronise_parent(path: &Path) -> Result<(), Problem> {
    #[cfg(unix)]
    File::open(path.parent().ok_or_else(storage)?)
        .and_then(|f| f.sync_all())
        .map_err(|_| storage())?;
    // Windows flushes the writable handle for both checkpoint and link.
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}
fn open(path: &Path, new: bool, write: bool) -> Result<File, Problem> {
    #[cfg(windows)]
    if write {
        return crate::publication_windows::open_stage(path, new).map_err(|_| storage());
    }
    let mut op = OpenOptions::new();
    op.read(true).write(write).create_new(new);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        op.mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        op.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = op.open(path).map_err(|_| storage())?;
    #[cfg(windows)]
    crate::publication_windows::regular(&file).map_err(|_| changed())?;
    if !file.metadata().map_err(|_| storage())?.is_file() {
        return Err(changed());
    }
    Ok(file)
}
pub(super) struct Prepared {
    pub file: File,
    pub hash: Sha256,
    pub tail: Vec<u8>,
}
pub(super) fn prepare(r: &mut Record, cancel: &CancellationToken) -> Result<Prepared, Problem> {
    let mut f = if let Some(id) = &r.identity {
        let f = open(&r.stage, false, true)?;
        if &identify(&f).map_err(|_| storage())? != id {
            return Err(changed());
        }
        f
    } else {
        // Only a persisted identity authorizes reuse. A crash before the first commit may leave an empty file.
        r.stage = fresh_path(&r.spec.output)?;
        let f = open(&r.stage, true, true)?;
        f.sync_all().map_err(|_| storage())?;
        synchronise_parent(&r.stage)?;
        r.identity = Some(identify(&f).map_err(|_| storage())?);
        f
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if f.metadata().map_err(|_| storage())?.nlink() != 1 {
            return Err(changed());
        }
    }
    #[cfg(windows)]
    if !crate::publication_windows::single_link(&f).map_err(|_| storage())? {
        return Err(changed());
    }
    if r.restart {
        f.set_len(0)
            .and_then(|_| f.sync_all())
            .map_err(|_| storage())?;
        r.job.durable_bytes = 0;
        r.prefix_sha = digest(&Sha256::new());
        r.restart = false;
    }
    let mut remaining = r.job.durable_bytes;
    if f.metadata().map_err(|_| storage())?.len() < remaining {
        return Err(changed());
    }
    let mut hash = Sha256::new();
    let mut buf = [0; CHUNK];
    while remaining != 0 {
        if cancel.is_cancelled() {
            return Err(paused());
        }
        let length = remaining.min(CHUNK as u64) as usize;
        f.read_exact(&mut buf[..length]).map_err(|_| changed())?;
        hash.update(&buf[..length]);
        remaining -= length as u64;
    }
    if digest(&hash) != r.prefix_sha {
        return Err(changed());
    }
    // Any post-checkpoint suffix was unconfirmed by the previous worker.
    if f.metadata().map_err(|_| storage())?.len() > r.job.durable_bytes {
        f.set_len(r.job.durable_bytes)
            .and_then(|_| f.sync_all())
            .map_err(|_| storage())?;
    }
    let len = r.job.durable_bytes.min(OVERLAP as u64) as usize;
    let mut tail = vec![0; len];
    f.seek(SeekFrom::Start(r.job.durable_bytes - len as u64))
        .and_then(|_| f.read_exact(&mut tail))
        .map_err(|_| storage())?;
    Ok(Prepared {
        file: f,
        hash,
        tail,
    })
}
pub(super) fn publish(r: &Record, cancel: &CancellationToken) -> Result<(), Problem> {
    let mut stage = open(&r.stage, false, cfg!(windows))?;
    let id = identify(&stage).map_err(|_| storage())?;
    if Some(&id) != r.identity.as_ref()
        || stage.metadata().map_err(|_| storage())?.len() != r.job.durable_bytes
    {
        return Err(changed());
    }
    let mut h = Sha256::new();
    let mut buf = [0; CHUNK];
    loop {
        if cancel.is_cancelled() {
            return Err(paused());
        }
        let n = stage.read(&mut buf).map_err(|_| storage())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    if digest(&h) != r.prefix_sha
        || r.spec
            .expected_sha256
            .as_ref()
            .is_some_and(|sha| sha != &r.prefix_sha)
    {
        return Err(changed());
    }
    #[cfg(any(windows, target_os = "linux"))]
    {
        #[cfg(target_os = "linux")]
        use crate::publication_linux::link_verified;
        #[cfg(windows)]
        use crate::publication_windows::link_verified;
        match link_verified(&stage, &r.spec.output) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if open(&r.spec.output, false, false)
                    .and_then(|f| identify(&f).map_err(|_| storage()))
                    .ok()
                    .as_ref()
                    != Some(&id)
                {
                    return Err(err(
                        "file_output_exists",
                        "La ruta final ya está ocupada",
                        "Conserva el archivo existente y mueve la colisión antes de reintentar la publicación",
                    ));
                }
                #[cfg(windows)]
                stage.sync_all().map_err(|_| storage())?;
            }
            Err(_) => return Err(storage()),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = id;
        return Err(platform());
    }
    #[cfg(any(windows, target_os = "linux"))]
    synchronise_parent(&r.spec.output)
}
pub(super) fn release_stage(path: &Path, id: &LocalFileIdentity) -> Result<(), Problem> {
    if open(path, false, false)
        .and_then(|f| identify(&f).map_err(|_| storage()))
        .as_ref()
        .ok()
        == Some(id)
    {
        #[cfg(windows)]
        crate::publication_windows::remove_verified(path, id).map_err(|_| storage())?;
        #[cfg(not(windows))]
        std::fs::remove_file(path).map_err(|_| storage())?;
        synchronise_parent(path)?;
    }
    Ok(())
}
