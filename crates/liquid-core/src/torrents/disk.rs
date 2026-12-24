use super::*;
#[cfg(windows)]
use crate::{
    file_identity::{LocalFileIdentity, identify},
    publication_windows as win,
};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Component,
};

#[cfg(not(windows))]
pub(super) type DirectoryIdentity = (u64, u64);
#[cfg(windows)]
pub(super) type DirectoryIdentity = (u64, [u8; 16]);

#[cfg(windows)]
fn handle_id(handle: &File) -> Result<DirectoryIdentity, Problem> {
    match identify(handle).map_err(|_| storage())? {
        LocalFileIdentity::Windows { volume, id } => Ok((volume, id)),
        _ => Err(storage()),
    }
}

pub(super) fn identity(p: &Path) -> Result<DirectoryIdentity, Problem> {
    let m = fs::symlink_metadata(p).map_err(|_| storage())?;
    if !m.is_dir() {
        return Err(err("torrent_stage_changed"));
    }
    #[cfg(unix)]
    {
        Ok((m.dev(), m.ino()))
    }
    #[cfg(windows)]
    {
        let chain = win::pin_directory(p).map_err(|_| err("torrent_stage_changed"))?;
        handle_id(chain.last().ok_or_else(storage)?)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = m;
        Err(err("torrent_platform"))
    }
}
pub(super) fn sync_dir(p: &Path) -> Result<(), Problem> {
    // FlushFileBuffers on a read-only directory is unsupported. Every data
    // and receipt file is synchronised separately before its rename.
    #[cfg(windows)]
    return identity(p).map(|_| ());
    #[cfg(not(windows))]
    File::open(p)
        .and_then(|f| f.sync_all())
        .map_err(|_| storage())
}
pub(super) fn write_atomic(dir: &Path, name: &str, data: &[u8]) -> Result<(), Problem> {
    let mut f = tempfile::NamedTempFile::new_in(dir).map_err(|_| storage())?;
    f.write_all(data)
        .and_then(|_| f.as_file().sync_all())
        .map_err(|_| storage())?;
    f.persist(dir.join(name)).map_err(|_| storage())?;
    sync_dir(dir)
}
pub(super) fn open_regular(p: &Path) -> Result<File, Problem> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    o.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    let _pins = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        if !win::valid_path(p) {
            return Err(err("torrent_path"));
        }
        o.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
        win::pin_directory(p.parent().ok_or_else(storage)?).map_err(|_| storage())?
    };
    let f = o.open(p).map_err(|_| storage())?;
    #[cfg(windows)]
    {
        win::regular(&f).map_err(|_| storage())?;
        if !win::single_link(&f).map_err(|_| storage())? {
            return Err(err("torrent_stage_changed"));
        }
    }
    if !f.metadata().map_err(|_| storage())?.is_file() {
        return Err(storage());
    }
    Ok(f)
}
pub(super) fn stage_path(root: &Path, r: &Record) -> Result<PathBuf, Problem> {
    if r.stage.len() > 64
        || !r.stage.starts_with("swarm-")
        || !r
            .stage
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(storage());
    }
    Ok(root.join(&r.stage))
}
pub(super) fn stage(root: &Path, r: &Record) -> Result<PathBuf, Problem> {
    let path = stage_path(root, r)?;
    if identity(&path)? != r.identity {
        return Err(err("torrent_stage_changed"));
    }
    Ok(path)
}

pub(super) fn latest_progress(root: &Path, r: &mut Record) -> Result<(), Problem> {
    let progress_file = stage(root, r)?.join("progress.json");
    if let Ok(file) = open_regular(&progress_file)
        && let Ok(progress) = serde_json::from_reader::<_, Progress>(file.take(16384))
    {
        // Verification of a previously published seed can temporarily report
        // zero pieces. It never revokes the published receipt on its own.
        if !r.job.summary.available {
            r.job.summary.received = progress.received;
            r.job.summary.wanted = progress.wanted;
        }
        r.job.status = progress;
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    id: Uuid,
    dir: DirectoryIdentity,
    temp: String,
    hashes: Vec<String>,
}

fn checksum(
    src: &Path,
    mut sink: Option<&mut File>,
    size: u64,
    cancel: &CancellationToken,
) -> Result<String, Problem> {
    let mut src = open_regular(src)?;
    if src.metadata().map_err(|_| storage())?.len() != size {
        return Err(err("torrent_recheck_failed"));
    }
    let mut hash = Sha256::new();
    let mut chunk = [0u8; 64 * 1024];
    let mut total = 0;
    loop {
        if cancel.is_cancelled() {
            return Err(err("torrent_paused"));
        }
        let n = src.read(&mut chunk).map_err(|_| storage())?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > size {
            return Err(err("torrent_recheck_failed"));
        }
        if let Some(dst) = sink.as_deref_mut() {
            dst.write_all(&chunk[..n]).map_err(|_| storage())?;
        }
        hash.update(&chunk[..n]);
    }
    if total != size {
        return Err(err("torrent_recheck_failed"));
    }
    use std::fmt::Write;
    let mut result = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(&mut result, "{byte:02x}").expect("string write");
    }
    Ok(result)
}
fn selected(r: &Record) -> Result<Vec<&TorrentFile>, Problem> {
    let meta = r.job.metadata.as_ref().ok_or_else(storage)?;
    let sel = r.job.selection.as_ref().ok_or_else(storage)?;
    let mut result = vec![];
    for index in &sel.files {
        let item = meta
            .files
            .iter()
            .find(|f| f.index == *index)
            .ok_or_else(storage)?;
        let path = Path::new(&item.path);
        #[cfg(windows)]
        if !win::valid_path(&sel.output.join(path)) {
            return Err(err("torrent_path"));
        }
        if path.as_os_str().is_empty()
            || path
                .components()
                .any(|p| !matches!(p, Component::Normal(_)))
        {
            return Err(err("torrent_path"));
        }
        result.push(item);
    }
    Ok(result)
}
// renameat2 preserves the inode of the prepared tree and refuses a collision.
#[cfg(target_os = "linux")]
fn publish(dir: &Path, to: &Path, _: DirectoryIdentity) -> Result<(), Problem> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let a = CString::new(dir.as_os_str().as_bytes()).map_err(|_| storage())?;
    let b = CString::new(to.as_os_str().as_bytes()).map_err(|_| storage())?;
    // SAFETY: both C strings remain live for the call; AT_FDCWD resolves their absolute paths.
    let ok = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if ok != 0 {
        return Err(err("torrent_destination"));
    }
    sync_dir(to.parent().ok_or_else(storage)?)
}
#[cfg(windows)]
fn publish(dir: &Path, to: &Path, (volume, id): DirectoryIdentity) -> Result<(), Problem> {
    win::rename_directory(dir, to, &LocalFileIdentity::Windows { volume, id })
        .map_err(|_| err("torrent_destination"))
}
#[cfg(not(any(target_os = "linux", windows)))]
fn publish(_: &Path, _: &Path, _: DirectoryIdentity) -> Result<(), Problem> {
    Err(err("torrent_platform"))
}

fn tree_file(root: &Path, rel: &str) -> Result<PathBuf, Problem> {
    let mut path = root.to_owned();
    let mut parts = Path::new(rel).components().peekable();
    while let Some(c) = parts.next() {
        let Component::Normal(name) = c else {
            return Err(err("torrent_path"));
        };
        path.push(name);
        if parts.peek().is_some() && !fs::symlink_metadata(&path).map_err(|_| storage())?.is_dir() {
            return Err(err("torrent_path"));
        }
    }
    Ok(path)
}
#[derive(Deserialize, Serialize)]
struct CopyIntent {
    temp: String,
    dir: DirectoryIdentity,
}
fn discard_copy(stage: &Path, parent: &Path) -> Result<(), Problem> {
    let intent = stage.join("copying.json");
    if !intent.try_exists().map_err(|_| storage())? {
        return Ok(());
    }
    let value: CopyIntent =
        serde_json::from_reader(open_regular(&intent)?.take(512)).map_err(|_| storage())?;
    if !value.temp.starts_with(".liquid-swarm-") || Path::new(&value.temp).components().count() != 1
    {
        return Err(storage());
    }
    let path = parent.join(&value.temp);
    match std::fs::symlink_metadata(&path) {
        Ok(_) if identity(&path)? == value.dir => {
            std::fs::remove_dir_all(&path).map_err(|_| storage())?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        _ => return Err(err("torrent_destination")),
    }
    sync_dir(parent)?;
    std::fs::remove_file(intent).map_err(|_| storage())?;
    sync_dir(stage)
}
pub(super) fn revoke_copy(stage: &Path, r: &Record) -> Result<(), Problem> {
    let Some(sel) = &r.job.selection else {
        return Ok(());
    };
    let parent = sel.output.parent().ok_or_else(storage)?;
    // A completed rename makes the old temporary pathname absent. An
    // interrupted copy/rename can only remove the owned temporary inode.
    discard_copy(stage, parent)
}
#[derive(Debug)]
pub(super) struct Publication {
    pub id: Uuid,
    pub path: PathBuf,
    pub sha256: String,
    pub bytes: u64,
}

fn artifact_id(job: Uuid, index: u32) -> Uuid {
    let mut sha = Sha256::new();
    sha.update(b"Liquid torrent file v1");
    sha.update(job.as_bytes());
    sha.update(index.to_be_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&sha.finalize()[..16]);
    bytes[6] = (bytes[6] & 15) | 0x80;
    bytes[8] = (bytes[8] & 63) | 0x80;
    Uuid::from_bytes(bytes)
}
struct OutputParent {
    // Keep the selected directory open through copy, checks and no-clobber rename.
    #[cfg(not(windows))]
    _handle: File,
    #[cfg(windows)]
    _pins: Vec<File>,
    stable: PathBuf,
    expected: DirectoryIdentity,
}
impl OutputParent {
    #[cfg(target_os = "linux")]
    fn open(path: &Path, expected: Option<DirectoryIdentity>) -> Result<Self, Problem> {
        use std::os::fd::AsRawFd;
        let handle = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(path)
            .map_err(|_| err("torrent_destination"))?;
        let stat = handle.metadata().map_err(|_| storage())?;
        let id = (stat.dev(), stat.ino());
        if expected.is_some_and(|wanted| wanted != id)
            || path.canonicalize().ok().as_deref() != Some(path)
        {
            return Err(err("torrent_destination"));
        }
        let stable = PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd()));
        Ok(Self {
            _handle: handle,
            stable,
            expected: id,
        })
    }
    #[cfg(windows)]
    fn open(path: &Path, expected: Option<DirectoryIdentity>) -> Result<Self, Problem> {
        let pins = win::pin_directory(path).map_err(|_| err("torrent_destination"))?;
        let id = handle_id(pins.last().ok_or_else(storage)?)?;
        if expected.is_some_and(|wanted| wanted != id) {
            return Err(err("torrent_destination"));
        }
        Ok(Self {
            _pins: pins,
            stable: path.to_owned(),
            expected: id,
        })
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    fn open(_: &Path, _: Option<DirectoryIdentity>) -> Result<Self, Problem> {
        Err(err("torrent_platform"))
    }
}
pub(super) fn finish(
    r: &Record,
    stage: &Path,
    only_check: bool,
    cancel: &CancellationToken,
) -> Result<Vec<Publication>, Problem> {
    let sel = r.job.selection.as_ref().ok_or_else(storage)?;
    let requested = &sel.output;
    #[cfg(windows)]
    if !win::valid_path(requested) {
        return Err(err("torrent_destination"));
    }
    let named_parent = requested.parent().ok_or_else(storage)?;
    let bound = OutputParent::open(named_parent, r.output_parent)?;
    let parent = bound.stable.as_path();
    let pinned_output = parent.join(requested.file_name().ok_or_else(storage)?);
    let out = &pinned_output;
    let receipt = stage.join("published.json");
    let files = selected(r)?;
    let plan = if receipt.try_exists().map_err(|_| storage())? {
        let mut data = Vec::new();
        open_regular(&receipt)?
            .take(32769)
            .read_to_end(&mut data)
            .map_err(|_| storage())?;
        if data.len() > 32768 {
            return Err(storage());
        }
        serde_json::from_slice::<Receipt>(&data).map_err(|_| storage())?
    } else {
        if only_check {
            return Err(err("torrent_recheck_failed"));
        }
        if fs::symlink_metadata(out).is_ok() {
            return Err(err("torrent_destination"));
        }
        discard_copy(stage, parent)?;
        let guard = tempfile::Builder::new()
            .prefix(".liquid-swarm-")
            .tempdir_in(parent)
            .map_err(|_| storage())?;
        let temp = guard
            .path()
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or_else(storage)?
            .to_owned();
        let dir = identity(guard.path())?;
        let intent = CopyIntent {
            temp: temp.clone(),
            dir,
        };
        write_atomic(
            stage,
            "copying.json",
            &serde_json::to_vec(&intent).map_err(|_| storage())?,
        )?;
        let mut dirs = std::collections::BTreeSet::new();
        let mut hashes = vec![];
        for f in &files {
            let from = tree_file(&stage.join("payload"), &f.path)?;
            let at = guard.path().join(&f.path);
            let dir = at.parent().ok_or_else(storage)?;
            fs::create_dir_all(dir).map_err(|_| storage())?;
            for d in dir.ancestors().take_while(|d| d.starts_with(guard.path())) {
                dirs.insert(d.to_owned());
            }
            let mut dst = File::create_new(&at).map_err(|_| storage())?;
            hashes.push(checksum(&from, Some(&mut dst), f.bytes, cancel)?);
            dst.sync_all().map_err(|_| storage())?;
        }
        for d in dirs.iter().rev() {
            sync_dir(d)?;
        }
        let plan = Receipt {
            id: r.job.summary.id,
            dir,
            temp,
            hashes,
        };
        sync_dir(parent)?;
        write_atomic(
            stage,
            "published.json",
            &serde_json::to_vec(&plan).map_err(|_| storage())?,
        )?;
        let _ = guard.keep();
        plan
    };
    if plan.id != r.job.summary.id
        || plan.hashes.len() != files.len()
        || !plan.temp.starts_with(".liquid-swarm-")
        || Path::new(&plan.temp).components().count() != 1
    {
        return Err(storage());
    }
    let temp = parent.join(&plan.temp);
    let existing = out.try_exists().map_err(|_| storage())?;
    let at = if existing { out } else { &temp };
    if identity(at)? != plan.dir {
        return Err(err("torrent_destination"));
    }
    for (f, hash) in files.iter().zip(&plan.hashes) {
        if checksum(&tree_file(at, &f.path)?, None, f.bytes, cancel)? != *hash {
            return Err(err("torrent_recheck_failed"));
        }
    }
    if identity(named_parent)? != bound.expected {
        return Err(err("torrent_destination"));
    }
    if !existing {
        if only_check {
            return Err(err("torrent_recheck_failed"));
        }
        publish(&temp, out, plan.dir)?;
    }
    if identity(named_parent)? != bound.expected {
        return Err(err("torrent_destination"));
    }
    let intent = stage.join("copying.json");
    if intent.try_exists().map_err(|_| storage())? {
        fs::remove_file(intent).map_err(|_| storage())?;
        sync_dir(stage)?;
    }
    Ok(files
        .into_iter()
        .zip(plan.hashes)
        .map(|(f, sha256)| Publication {
            id: artifact_id(r.job.summary.id, f.index),
            path: requested.join(Path::new(&f.path).components().collect::<PathBuf>()),
            sha256,
            bytes: f.bytes,
        })
        .collect())
}
