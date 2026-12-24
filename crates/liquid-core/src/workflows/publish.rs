use super::*;
#[cfg(windows)]
use crate::publication_windows as win;
use liquid_protocol::file_identity::{LocalFileIdentity, identify};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs::{self, File, OpenOptions},
    io::Read,
};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Publication {
    root: LocalFileIdentity,
    staging: Uuid,
    identity: LocalFileIdentity,
    pub signature: Option<String>,
}
pub(super) struct Area {
    parent: File,
    #[cfg(windows)]
    _pins: Vec<File>,
    pub(super) dir: File,
    pub path: PathBuf,
    pub published: bool,
}
pub(super) fn dir(path: &Path) -> Result<File, Problem> {
    let mut op = OpenOptions::new();
    op.read(true);
    #[cfg(unix)]
    op.custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY | libc::O_NONBLOCK);
    #[cfg(windows)]
    let _guards = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        };
        op.custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
        win::pin_directory(path).map_err(|_| changed())?
    };
    let f = op.open(path).map_err(|_| changed())?;
    if !f.metadata().map_err(|_| disk())?.is_dir() {
        return Err(changed());
    }
    Ok(f)
}
#[cfg(target_os = "linux")]
fn anchored(f: &File, _: &Path) -> PathBuf {
    use std::os::fd::AsRawFd;
    PathBuf::from(format!("/proc/self/fd/{}", f.as_raw_fd()))
}
#[cfg(not(target_os = "linux"))]
fn anchored(_: &File, path: &Path) -> PathBuf {
    // Windows holds the reviewed ancestor handles without delete sharing.
    path.to_owned()
}

fn sync_dir(dir: &File) -> Result<(), Problem> {
    #[cfg(windows)]
    {
        // Extracted files have already been flushed. There is no supported
        // FlushFileBuffers equivalent for an ordinary directory handle.
        identify(dir).map(|_| ()).map_err(|_| disk())
    }
    #[cfg(not(windows))]
    dir.sync_all().map_err(|_| disk())
}

fn parent(p: &Path) -> Result<File, Problem> {
    if !cfg!(any(target_os = "linux", windows)) {
        return Err(execute::platform());
    }
    #[cfg(not(windows))]
    if p.canonicalize().map_err(|_| disk())? != p {
        return Err(changed());
    }
    dir(p)
}
fn staging(id: Uuid) -> String {
    format!(".liquid-stage-{id}")
}
pub(super) fn target(run: Uuid) -> String {
    format!("liquid-{run}")
}
pub(super) fn prepare(dest: &Path) -> Result<Publication, Problem> {
    #[cfg(windows)]
    let _pins = win::pin_directory(dest).map_err(|_| changed())?;
    let parent = parent(dest)?;
    let root = identify(&parent).map_err(|_| disk())?;
    let staging_id = Uuid::new_v4();
    let p = anchored(&parent, dest).join(staging(staging_id));
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&p)
            .map_err(|_| disk())?;
    }
    #[cfg(not(unix))]
    fs::create_dir(&p).map_err(|_| disk())?;
    let file = dir(&p)?;
    sync_dir(&file)?;
    sync_dir(&parent)?;
    Ok(Publication {
        root,
        staging: staging_id,
        identity: identify(&file).map_err(|_| disk())?,
        signature: None,
    })
}
impl Publication {
    pub(super) fn discard_staging(&self, dest: &Path, run: Uuid) -> Result<(), Problem> {
        #[cfg(windows)]
        let _pins = win::pin_directory(dest).map_err(|_| changed())?;
        let parent = parent(dest)?;
        if identify(&parent).map_err(|_| disk())? != self.root {
            return Err(changed());
        }
        let path = anchored(&parent, dest).join(staging(self.staging));
        if matches!(fs::symlink_metadata(&path),Err(e) if e.kind()==std::io::ErrorKind::NotFound) {
            return Ok(());
        }
        let area = self.open(dest, run)?;
        area.clear()?;
        if identify(&dir(&path)?).map_err(|_| disk())? != self.identity {
            return Err(changed());
        }
        fs::remove_dir(path).map_err(|_| disk())?;
        sync_dir(&parent)
    }
    pub(super) fn open(&self, dest: &Path, run: Uuid) -> Result<Area, Problem> {
        #[cfg(windows)]
        let pins = win::pin_directory(dest).map_err(|_| changed())?;
        let parent = parent(dest)?;
        if identify(&parent).map_err(|_| disk())? != self.root {
            return Err(changed());
        }
        let base = anchored(&parent, dest);
        let staging = base.join(staging(self.staging));
        let published = match fs::symlink_metadata(&staging) {
            Ok(_) => false,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && self.signature.is_some() => true,
            Err(_) => return Err(changed()),
        };
        let named = if published {
            base.join(target(run))
        } else {
            staging
        };
        let f = dir(&named)?;
        if identify(&f).map_err(|_| disk())? != self.identity {
            return Err(changed());
        }
        let path = anchored(&f, &named);
        Ok(Area {
            parent,
            #[cfg(windows)]
            _pins: pins,
            dir: f,
            path,
            published,
        })
    }
    pub(super) fn commit(&self, dest: &Path, run: Uuid, area: &Area) -> Result<(), Problem> {
        let now = self.open(dest, run)?;
        if identify(&area.dir).map_err(|_| disk())? != self.identity {
            return Err(changed());
        }
        if now.published {
            return Ok(());
        }
        if self.signature.is_none() {
            return Err(changed());
        }
        #[cfg(target_os = "linux")]
        {
            use std::ffi::CString;
            use std::os::fd::AsRawFd;
            let from = CString::new(staging(self.staging)).map_err(|_| bad())?;
            let to = CString::new(target(run)).map_err(|_| bad())?;
            let descriptor = area.parent.as_raw_fd();
            // Both names are single generated components of the pinned directory.
            // RENAME_NOREPLACE leaves any unrelated destination untouched.
            if unsafe {
                libc::renameat2(
                    descriptor,
                    from.as_ptr(),
                    descriptor,
                    to.as_ptr(),
                    libc::RENAME_NOREPLACE,
                )
            } < 0
            {
                return Err(problem(
                    "extraction_collision",
                    "No se pudo publicar la carpeta de extracción sin reemplazar el destino",
                    "Conserva las carpetas existentes y revisa los permisos y el sistema de archivos",
                ));
            }
        }
        #[cfg(windows)]
        win::rename_directory(&area.path, &dest.join(target(run)), &self.identity).map_err(|_| {
            problem(
                "extraction_collision",
                "No se pudo publicar la carpeta de extracción sin reemplazar el destino",
                "Conserva las carpetas existentes y revisa los permisos y el sistema de archivos",
            )
        })?;
        #[cfg(not(any(target_os = "linux", windows)))]
        return Err(execute::platform());
        #[cfg(any(target_os = "linux", windows))]
        {
            sync_dir(&area.parent)?;
            let after = self.open(dest, run)?;
            if !after.published {
                return Err(changed());
            }
            Ok(())
        }
    }
}
impl Area {
    #[cfg(windows)]
    fn pin(&self) -> Result<Vec<File>, Problem> {
        let pins = win::pin_directory(&self.path).map_err(|_| changed())?;
        if identify(pins.last().ok_or_else(changed)?).map_err(|_| disk())?
            != identify(&self.dir).map_err(|_| disk())?
        {
            return Err(changed());
        }
        Ok(pins)
    }
    pub(super) fn clear(&self) -> Result<(), Problem> {
        if self.published {
            return Err(changed());
        }
        #[cfg(windows)]
        let _pin = self.pin()?;
        for entry in fs::read_dir(&self.path).map_err(|_| disk())? {
            let e = entry.map_err(|_| disk())?;
            if e.file_type().map_err(|_| disk())?.is_dir() {
                fs::remove_dir_all(e.path())
            } else {
                fs::remove_file(e.path())
            }
            .map_err(|_| disk())?;
        }
        sync_dir(&self.parent)
    }
    pub(super) fn inventory(
        &self,
        opts: &Extraction,
        stop: &CancellationToken,
    ) -> Result<String, Problem> {
        #[cfg(windows)]
        let _pin = self.pin()?;
        let mut entries = Vec::new();
        let mut dirs = vec![PathBuf::new()];
        while let Some(rel) = dirs.pop() {
            #[cfg(windows)]
            let _dir = win::pin_directory(&self.path.join(&rel)).map_err(|_| changed())?;
            for e in fs::read_dir(self.path.join(&rel)).map_err(|_| disk())? {
                let e = e.map_err(|_| disk())?;
                let path = rel.join(e.file_name());
                let t = e.file_type().map_err(|_| disk())?;
                if path.components().count() > 32 || path.to_str().is_none_or(|p| p.len() > 1024) {
                    return Err(limit());
                }
                if t.is_dir() {
                    dirs.push(path.clone());
                } else if !t.is_file() {
                    return Err(changed());
                }
                if entries.len() >= opts.max_files as usize {
                    return Err(limit());
                }
                entries.push((path, t.is_dir()));
            }
        }
        entries.sort();
        let mut hash = Sha256::new();
        let mut bytes = 0;
        for (rel, is_dir) in entries {
            let path = self.path.join(&rel);
            let name = rel.to_str().ok_or_else(bad)?;
            hash.update([u8::from(is_dir)]);
            hash.update((name.len() as u64).to_be_bytes());
            hash.update(name.as_bytes());
            if is_dir {
                sync_dir(&dir(&path)?)?;
            } else {
                let mut f = execute::file(&path)?;
                let mut chunk = [0; 65536];
                let mut filehash = Sha256::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if f.metadata().map_err(|_| disk())?.nlink() != 1 {
                        return Err(changed());
                    }
                }
                #[cfg(windows)]
                if !win::single_link(&f).map_err(|_| disk())? {
                    return Err(changed());
                }
                loop {
                    if stop.is_cancelled() {
                        return Err(stopped());
                    }
                    let n = f.read(&mut chunk).map_err(|_| disk())?;
                    if n == 0 {
                        break;
                    }
                    bytes += n as u64;
                    if bytes > opts.max_bytes {
                        return Err(limit());
                    }
                    filehash.update(&chunk[..n]);
                }
                hash.update(filehash.finalize());
            }
        }
        sync_dir(&self.dir)?;
        Ok(hex(&hash.finalize()))
    }
}
