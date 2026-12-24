//! Recover the same verified remux if the daemon stops between publication
//! and the durable job receipt. The staging link pins the recorded inode.
use super::*;
use liquid_protocol::file_identity::{LocalFileIdentity, identify};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{ErrorKind, Write},
};

#[derive(Serialize, Deserialize)]
struct Ready {
    plan: String,
    staged_name: liquid_protocol::Uuid,
    identity: LocalFileIdentity,
    verified: RemuxResult,
}

#[derive(Clone)]
pub(super) struct Publication {
    plan: String,
    marker: PathBuf,
    work_record: PathBuf,
    destination: PathBuf,
}

fn changed() -> Problem {
    problem(
        "media_publication_changed",
        "El destino o la preparación ya no coincide con el registro de publicación",
    )
}
fn collision() -> Problem {
    problem(
        "destination_exists",
        "El destino ya existe. Elige otro nombre",
    )
}
fn sync_dir(path: &Path) -> Result<(), Problem> {
    #[cfg(unix)]
    File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|_| io_error())?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}
fn open(path: &Path) -> std::io::Result<File> {
    let mut opt = fs::OpenOptions::new();
    opt.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opt.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opt.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = opt.open(path)?;
    #[cfg(windows)]
    crate::publication_windows::regular(&file)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("requires a regular file"));
    }
    Ok(file)
}
fn open_for_publication(path: &Path) -> std::io::Result<File> {
    #[cfg(windows)]
    {
        crate::publication_windows::open_stage(path, false)
    }
    #[cfg(not(windows))]
    {
        open(path)
    }
}
fn link(file: &File, stage: &Path, dest: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        let _ = stage;
        crate::publication_linux::link_verified(file, dest)
    }
    #[cfg(windows)]
    {
        let _ = stage;
        crate::publication_windows::link_verified(file, dest)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        if identify(&open(stage)?)? != identify(file)? {
            return Err(std::io::Error::other("staging changed"));
        }
        fs::hard_link(stage, dest)
    }
}
fn private_workspace(path: &Path) -> Result<(), Problem> {
    let meta = path.symlink_metadata().map_err(|_| io_error())?;
    if !meta.is_dir() || !path.is_absolute() {
        return Err(io_error());
    }
    #[cfg(windows)]
    crate::publication_windows::pin_directory(path).map_err(|_| io_error())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid has no preconditions or side effects.
        if meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o022 != 0 {
            return Err(problem(
                "media_workspace",
                "Se necesita un directorio privado para las pistas verificadas",
            ));
        }
    }
    Ok(())
}
impl Publication {
    pub(super) fn new(inputs: &[RemuxInput], destination: &Path) -> Result<Self, Problem> {
        #[cfg(windows)]
        if !crate::publication_windows::valid_path(destination) {
            return Err(invalid());
        }
        let source_dir = inputs
            .first()
            .and_then(|t| t.path.parent())
            .ok_or_else(invalid)?;
        private_workspace(source_dir)?;
        let plan_inputs: Vec<_> = inputs.iter().map(|i| (&i.sha256, &i.kind)).collect();
        let mut hash = Sha256::new();
        hash.update(serde_json::to_vec(&(1, destination, plan_inputs)).map_err(|_| invalid())?);
        let plan = hex_digest(hash);
        Ok(Self::from_plan(plan, source_dir, destination))
    }
    fn from_plan(plan: String, source_dir: &Path, destination: &Path) -> Self {
        Self {
            work_record: source_dir.join(format!(".liquid-remux-{plan}.work")),
            marker: source_dir.join(format!(".liquid-remux-{plan}.json")),
            plan,
            destination: destination.into(),
        }
    }
    fn directory(&self) -> &Path {
        self.destination.parent().expect("validated destination")
    }
    fn work(&self, id: liquid_protocol::Uuid) -> PathBuf {
        self.directory().join(format!(".liquid-mux-{id}"))
    }
    fn stage(&self, id: liquid_protocol::Uuid) -> PathBuf {
        self.work(id).join("result.mkv")
    }
    fn work_id(&self) -> Result<liquid_protocol::Uuid, Problem> {
        let f = open(&self.work_record).map_err(|_| changed())?;
        serde_json::from_reader(f.take(128)).map_err(|_| changed())
    }
    fn persist(&self, path: &Path, data: &impl Serialize) -> Result<(), Problem> {
        let parent = path.parent().ok_or_else(io_error)?;
        let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|_| io_error())?;
        serde_json::to_writer(&mut tmp, data).map_err(|_| io_error())?;
        tmp.flush()
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|_| io_error())?;
        tmp.persist_noclobber(path).map_err(|_| io_error())?;
        sync_dir(parent)
    }
    /// Record the randomly named work directory *before* allocating snapshots.
    /// An interrupted attempt reuses its directory, bounding disk use on retry.
    pub(super) fn start_work(&self) -> Result<(liquid_protocol::Uuid, PathBuf), Problem> {
        let id = if self.work_record.try_exists().map_err(|_| io_error())? {
            self.work_id()?
        } else {
            let id = liquid_protocol::Uuid::new_v4();
            self.persist(&self.work_record, &id)?;
            id
        };
        let dir = self.work(id);
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut protected = builder;
            protected.mode(0o700);
            protected
        };
        match builder.create(&dir) {
            Ok(()) => sync_dir(self.directory())?,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            Err(_) => return Err(io_error()),
        }
        self.clean_work(id, false)?;
        Ok((id, dir))
    }
    fn clean_work(&self, id: liquid_protocol::Uuid, keep_result: bool) -> Result<(), Problem> {
        if self.work_id()? != id {
            return Err(changed());
        }
        let dir = self.work(id);
        #[cfg(windows)]
        let _pinned = crate::publication_windows::pin_directory(&dir).map_err(|_| changed())?;
        let meta = dir.symlink_metadata().map_err(|_| changed())?;
        if !meta.is_dir() {
            return Err(changed());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            // SAFETY: geteuid has no preconditions or side effects.
            if meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o077 != 0 {
                return Err(changed());
            }
        }
        for entry in fs::read_dir(&dir).map_err(|_| io_error())? {
            let entry = entry.map_err(|_| io_error())?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(changed)?;
            let source = (0..16).any(|i| name == format!("source-{i}"));
            if !(source || name == "result.mkv")
                || !entry.file_type().map_err(|_| changed())?.is_file()
            {
                return Err(changed());
            }
            if !keep_result || source {
                fs::remove_file(entry.path()).map_err(|_| io_error())?;
            }
        }
        sync_dir(&dir)
    }
    fn record(&self) -> Result<Option<Ready>, Problem> {
        let file = match open(&self.marker) {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(changed()),
        };
        if file.metadata().map_err(|_| changed())?.len() > 16384 {
            return Err(changed());
        }
        let r: Ready = serde_json::from_reader(file.take(16385)).map_err(|_| changed())?;
        if r.plan != self.plan || r.verified.bytes == 0 || r.verified.bytes > MAX_TRACK_BYTES {
            return Err(changed());
        }
        Ok(Some(r))
    }
    pub(super) fn recover(
        &self,
        cancel: &CancellationToken,
    ) -> Result<Option<RemuxResult>, Problem> {
        check(cancel)?;
        let Some(r) = self.record()? else {
            if self.destination.try_exists().map_err(|_| io_error())? {
                return Err(collision());
            }
            return Ok(None);
        };
        self.publish(r, cancel).map(Some)
    }
    fn publish(&self, r: Ready, cancel: &CancellationToken) -> Result<RemuxResult, Problem> {
        self.clean_work(r.staged_name, true)?;
        let path = self.stage(r.staged_name);
        let mut held = open_for_publication(&path).map_err(|_| changed())?;
        if identify(&held).map_err(|_| changed())? != r.identity {
            return Err(changed());
        }
        let (sha, bytes) = sha_reader(&mut held, MAX_TRACK_BYTES, cancel)?;
        if sha != r.verified.sha256 || bytes != r.verified.bytes {
            return Err(changed());
        }
        check(cancel)?;
        if let Err(e) = link(&held, &path, &self.destination) {
            if e.kind() != ErrorKind::AlreadyExists {
                return Err(io_error());
            }
            let published = open(&self.destination).map_err(|_| collision())?;
            if identify(&published).map_err(|_| changed())? != r.identity {
                return Err(collision());
            }
            #[cfg(windows)]
            held.sync_all().map_err(|_| io_error())?;
        }
        sync_dir(self.directory())?;
        Ok(r.verified)
    }
    pub(super) fn prepare(
        &self,
        id: liquid_protocol::Uuid,
        verified: RemuxResult,
        cancel: &CancellationToken,
    ) -> Result<RemuxResult, Problem> {
        check(cancel)?;
        let dir = self.work(id);
        let file = open_for_publication(&self.stage(id)).map_err(|_| io_error())?;
        file.sync_all().map_err(|_| io_error())?;
        sync_dir(&dir)?;
        let r = Ready {
            plan: self.plan.clone(),
            staged_name: id,
            identity: identify(&file).map_err(|_| io_error())?,
            verified,
        };
        self.persist(&self.marker, &r)?;
        drop(file);
        self.publish(r, cancel)
    }
    fn ack(&self) -> Result<(), Problem> {
        let Some(r) = self.record()? else {
            return Ok(());
        };
        let path = self.stage(r.staged_name);
        let mut published = open(&self.destination).map_err(|_| changed())?;
        if identify(&published).map_err(|_| changed())? != r.identity {
            return Err(changed());
        }
        let (digest, bytes) =
            sha_reader(&mut published, MAX_TRACK_BYTES, &CancellationToken::new())?;
        if digest != r.verified.sha256 || bytes != r.verified.bytes {
            return Err(changed());
        }
        if path.try_exists().map_err(|_| io_error())? {
            let stage = open(&path).map_err(|_| changed())?;
            if identify(&stage).map_err(|_| changed())? != r.identity {
                return Err(changed());
            }
            #[cfg(windows)]
            {
                drop(stage);
                crate::publication_windows::remove_verified(&path, &r.identity)
                    .map_err(|_| changed())?;
                self.clean_work(r.staged_name, true)?;
            }
            #[cfg(not(windows))]
            self.clean_work(r.staged_name, false)?;
        }
        match fs::remove_dir(self.work(r.staged_name)) {
            Ok(()) => (),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(changed()),
        }
        sync_dir(self.directory())?;
        // Cleanup is also idempotent if the process stops between these unlinks.
        match fs::remove_file(&self.work_record) {
            Ok(()) => (),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(io_error()),
        }
        fs::remove_file(&self.marker).map_err(|_| io_error())?;
        sync_dir(self.marker.parent().ok_or_else(io_error)?)
    }
}
/// Call only after the enclosing media job has durably recorded completion.
pub async fn ack_remux(inputs: &[RemuxInput], destination: &Path) -> Result<(), Problem> {
    let publication = Publication::new(inputs, destination)?;
    tokio::task::spawn_blocking(move || publication.ack())
        .await
        .map_err(|_| io_error())?
}

/// Complete cleanup after the durable terminal record survived a daemon restart.
/// Only the retained witness with matching job SHA and destination identity qualifies.
pub async fn ack_remux_in(
    workspace: &Path,
    destination: &Path,
    stored_sha: &str,
) -> Result<(), Problem> {
    let workspace = workspace.to_owned();
    let destination = destination.to_owned();
    let stored_sha = stored_sha.to_owned();
    tokio::task::spawn_blocking(move || {
        private_workspace(&workspace)?;
        if !destination.is_absolute() || stored_sha.len() != 64 {
            return Err(invalid());
        }
        for entry in fs::read_dir(&workspace).map_err(|_| io_error())? {
            let name = entry.map_err(|_| io_error())?.file_name();
            let plan = name
                .to_str()
                .and_then(|n| n.strip_prefix(".liquid-remux-"))
                .and_then(|n| n.strip_suffix(".json"));
            let Some(plan) = plan else {
                continue;
            };
            if plan.len() != 64 || !plan.bytes().all(|n| n.is_ascii_hexdigit()) {
                return Err(changed());
            }
            let publication = Publication::from_plan(plan.to_owned(), &workspace, &destination);
            let ready = publication.record()?.ok_or_else(changed)?;
            if ready.verified.sha256 != stored_sha {
                return Err(changed());
            }
            publication.ack()?;
        }
        Ok(())
    })
    .await
    .map_err(|_| io_error())?
}
