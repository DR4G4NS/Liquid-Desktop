use super::{
    CHUNK, MAX_FILE, Result, bad, changed, hex, io_error, limit, stopped,
    store::{Download, Source},
    wire,
};
use liquid_protocol::{
    Uuid,
    file_identity::{LocalFileIdentity, identify},
    sharing::{Grant, Offer},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
fn options() -> OpenOptions {
    let mut op = OpenOptions::new();
    op.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        op.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        op.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    op
}
pub fn path_ok(p: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if !matches!(p.components().next(),Some(Component::Prefix(v)) if matches!(v.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))
        {
            return false;
        }
        for component in p.components() {
            if let Component::Normal(n) = component {
                let Some(n) = n.to_str() else { return false };
                if n.contains([':', '*', '?', '"', '<', '>', '|'])
                    || n.ends_with(['.', ' '])
                    || liquid_protocol::file_identity::is_windows_reserved_name(n)
                {
                    return false;
                }
            }
        }
    }
    p.is_absolute()
        && p.file_name().is_some()
        && p.to_str()
            .is_some_and(|s| s.len() <= 2048 && !s.chars().any(super::forbidden_label_char))
}
fn writable() -> OpenOptions {
    let mut op = options();
    op.write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        op.share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ);
    }
    op
}
pub fn regular(path: &Path) -> Result<(File, LocalFileIdentity)> {
    let f = options().open(path).map_err(|_| io_error())?;
    let info = f.metadata().map_err(|_| io_error())?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if info.file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
            != 0
        {
            return Err(bad());
        }
    }
    if !info.is_file() {
        return Err(bad());
    }
    let id = identify(&f).map_err(|_| io_error())?;
    Ok((f, id))
}
// Exclude the live identity database and SQLite companions, even when a
// second path names the same file. The WAL can rotate during the session.
pub fn identity_files(profile: &Path) -> Result<Vec<LocalFileIdentity>> {
    let mut ids = Vec::new();
    for name in [
        "sharing.sqlite",
        "sharing.sqlite-wal",
        "sharing.sqlite-shm",
        "sharing.sqlite-journal",
    ] {
        match options().open(profile.join(name)) {
            Ok(f) => ids.push(identify(&f).map_err(|_| io_error())?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err(io_error()),
        }
    }
    Ok(ids)
}
pub async fn inspect(
    file: PathBuf,
    id: Uuid,
    fp: String,
    ttl: u32,
    cancel: CancellationToken,
    profile: PathBuf,
) -> Result<(Source, Vec<u8>)> {
    tokio::task::spawn_blocking(move || {
        if !path_ok(&file) {
            return Err(bad());
        }
        let name = file
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty() && s.len() <= 192)
            .ok_or_else(bad)?
            .to_owned();
        let (mut f, identity) = regular(&file)?;
        if identity_files(&profile)?.contains(&identity) {
            return Err(super::denied());
        }
        let (size, sha256, digests) = hash_file(&mut f, &cancel)?;
        let offer = Offer {
            id,
            name,
            bytes: size,
            sha256,
            expires_at: super::now()? + u64::from(ttl),
        };
        Ok((
            Source {
                path: file,
                identity,
                ttl,
                grant: Grant {
                    folder: None,
                    fingerprint: fp,
                    offer,
                },
            },
            digests,
        ))
    })
    .await
    .map_err(|_| io_error())?
}
pub fn hash_file(f: &mut File, cancel: &CancellationToken) -> Result<(u64, String, Vec<u8>)> {
    let size = f.metadata().map_err(|_| io_error())?.len();
    if size > MAX_FILE {
        return Err(limit());
    }
    let mut digests = Vec::with_capacity(size.div_ceil(CHUNK as u64) as usize * 32);
    let mut sha = Sha256::new();
    let mut buf = vec![0; CHUNK];
    let mut left = size;
    while left > 0 {
        if cancel.is_cancelled() {
            return Err(stopped());
        }
        let n = left.min(CHUNK as u64) as usize;
        f.read_exact(&mut buf[..n]).map_err(|_| changed())?;
        sha.update(&buf[..n]);
        digests.extend_from_slice(&wire::digest(&buf[..n]));
        left -= n as u64;
    }
    if f.read(&mut buf[..1]).map_err(|_| io_error())? != 0 {
        return Err(changed());
    }
    Ok((size, hex(&sha.finalize()), digests))
}
pub fn sync_parent(path: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(path.parent().ok_or_else(bad)?)
        .and_then(|f| f.sync_all())
        .map_err(|_| io_error())?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}
pub fn create(path: &Path) -> Result<(File, LocalFileIdentity)> {
    let f = writable()
        .create_new(true)
        .open(path)
        .map_err(|_| io_error())?;
    let id = identify(&f).map_err(|_| io_error())?;
    f.sync_all().map_err(|_| io_error())?;
    sync_parent(path)?;
    Ok((f, id))
}
pub async fn resume_file(d: Download, cancel: CancellationToken) -> Result<(File, Sha256)> {
    tokio::task::spawn_blocking(move || {
        let mut f = writable().open(&d.stage).map_err(|_| io_error())?;
        if Some(identify(&f).map_err(|_| io_error())?) != d.identity
            || !f.metadata().map_err(|_| io_error())?.is_file()
        {
            return Err(changed());
        }
        #[cfg(windows)]
        {
            crate::publication_windows::regular(&f).map_err(|_| changed())?;
            if d.view.total != Some(d.view.durable)
                && !crate::publication_windows::single_link(&f).map_err(|_| io_error())?
            {
                return Err(changed());
            }
        }
        let size = f.metadata().map_err(|_| io_error())?.len();
        if d.view.durable > MAX_FILE || size < d.view.durable {
            return Err(changed());
        }
        let mut sha = Sha256::new();
        let mut remaining = d.view.durable;
        let mut buf = vec![0; CHUNK];
        while remaining > 0 {
            if cancel.is_cancelled() {
                return Err(stopped());
            }
            let n = remaining.min(CHUNK as u64) as usize;
            f.read_exact(&mut buf[..n]).map_err(|_| io_error())?;
            sha.update(&buf[..n]);
            remaining -= n as u64;
        }
        if hex(&sha.clone().finalize()) != d.prefix {
            return Err(changed());
        }
        if size != d.view.durable && d.view.total == Some(d.view.durable) {
            return Err(changed());
        }
        if size != d.view.durable {
            f.set_len(d.view.durable)
                .and_then(|()| f.sync_all())
                .map_err(|_| io_error())?
        }
        f.seek(SeekFrom::Start(d.view.durable))
            .map_err(|_| io_error())?;
        Ok((f, sha))
    })
    .await
    .map_err(|_| io_error())?
}
pub async fn publish(d: Download, cancel: CancellationToken) -> Result<()> {
    let (file, hash) = resume_file(d.clone(), cancel).await?;
    if Some(hex(&hash.finalize())) != d.view.sha256 || Some(d.view.durable) != d.view.total {
        return Err(changed());
    }
    tokio::task::spawn_blocking(move || {
        let linked = super::publication::publish_new(&file, &d.view.output);
        match linked {
            Ok(()) => {
                // Flush the link metadata on the verified handle (NTFS) or the
                // freshly cloned file (APFS). The parent is synced on Unix.
                file.sync_all().map_err(|_| io_error())?;
                #[cfg(target_os = "macos")]
                regular(&d.view.output)?
                    .0
                    .sync_all()
                    .map_err(|_| io_error())?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let (_, id) = regular(&d.view.output)?;
                if Some(id) != d.identity {
                    return Err(super::problem(
                        "sharing_destination_exists",
                        "El destino ya está ocupado",
                        "Guarda en un nombre libre y conserva el archivo existente",
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Unsupported => return Err(super::platform()),
            Err(_) => return Err(io_error()),
        }
        sync_parent(&d.view.output)?;
        Ok(())
    })
    .await
    .map_err(|_| io_error())?
}
pub fn remove_owned(d: &Download) -> Result<()> {
    if let Some(expected) = &d.identity {
        let (_, actual) = regular(&d.stage)?;
        if &actual != expected {
            return Err(changed());
        }
        #[cfg(windows)]
        crate::publication_windows::remove_verified(&d.stage, expected).map_err(|_| io_error())?;
        #[cfg(not(windows))]
        std::fs::remove_file(&d.stage).map_err(|_| io_error())?;
        sync_parent(&d.stage)?;
    }
    Ok(())
}
