//! Materialize a reviewed folder into independent grants. No directory walk
//! runs on behalf of a remote peer and no later directory entries are included.
use super::*;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::fs::{Dir, OpenOptions};
use liquid_protocol::file_identity::{LocalFileIdentity, identify};
use std::fs::File;

pub(super) fn stale() -> Problem {
    problem(
        "sharing_folder_review",
        "La revisión de carpeta caducó o cambió un archivo",
        "Vuelve a previsualizar los nombres y hashes antes de aprobar",
    )
}
#[derive(Clone)]
pub(super) struct Draft {
    review: FolderReview,
    root: LocalFileIdentity,
    items: Vec<(store::Source, Vec<u8>)>,
}
fn root(dir: &Path) -> Result<Dir> {
    if !disk::path_ok(dir) {
        return Err(bad());
    }
    let parent = Dir::open_ambient_dir(dir.parent().ok_or_else(bad)?, cap_std::ambient_authority())
        .map_err(|_| io_error())?;
    parent
        .open_dir_nofollow(dir.file_name().ok_or_else(bad)?)
        .map_err(|_| stale())
}
fn dir_id(dir: &Dir) -> Result<LocalFileIdentity> {
    identify(&dir.try_clone().map_err(|_| io_error())?.into_std_file()).map_err(|_| io_error())
}
fn open_file(dir: &Dir, name: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let f = dir
        .open_with(name, &options)
        .map_err(|_| stale())?
        .into_std();
    if !f.metadata().map_err(|_| io_error())?.is_file() {
        return Err(stale());
    }
    Ok(f)
}
struct Scan<'a> {
    draft: &'a mut Draft,
    private: &'a [LocalFileIdentity],
    cancel: &'a CancellationToken,
    seen: usize,
    bytes: u64,
}
impl Scan<'_> {
    fn walk(&mut self, dir: &Dir, relative: &Path, depth: usize) -> Result<()> {
        if depth > 8 {
            return Err(limit());
        }
        for entry in dir.entries().map_err(|_| io_error())? {
            if self.cancel.is_cancelled() {
                return Err(stopped());
            }
            self.seen += 1;
            if self.seen > 256 {
                return Err(limit());
            }
            let entry = entry.map_err(|_| io_error())?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(bad)?;
            let kind = entry.file_type().map_err(|_| stale())?;
            #[cfg(windows)]
            {
                use cap_std::fs::MetadataExt;
                use windows_sys::Win32::Storage::FileSystem::{
                    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SYSTEM,
                };
                let attrs = dir
                    .symlink_metadata(name)
                    .map_err(|_| stale())?
                    .file_attributes();
                if attrs
                    & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_HIDDEN)
                    != 0
                {
                    self.draft.review.skipped += 1;
                    continue;
                }
            }

            if name.starts_with('.') || (!kind.is_file() && !kind.is_dir()) {
                self.draft.review.skipped += 1;
                continue;
            }
            if name.chars().any(forbidden_label_char) || name.contains('\\') {
                return Err(bad());
            }
            let child = relative.join(name);
            if kind.is_dir() {
                let sub = dir.open_dir_nofollow(name).map_err(|_| stale())?;
                self.walk(&sub, &child, depth + 1)?;
                continue;
            }
            let file_path = self.draft.review.directory.join(&child);
            let hint = child
                .components()
                .map(|c| c.as_os_str().to_str().ok_or_else(bad))
                .collect::<Result<Vec<_>>>()?
                .join("/");
            if !disk::path_ok(&file_path) || hint.len() > 192 || self.draft.items.len() >= 32 {
                return Err(limit());
            }
            let mut f = open_file(dir, Path::new(name))?;
            let size = f.metadata().map_err(|_| io_error())?.len();
            if size > MAX_FILE - self.bytes {
                return Err(limit());
            }
            let identity = identify(&f).map_err(|_| io_error())?;
            if self.private.contains(&identity) {
                self.draft.review.skipped += 1;
                continue;
            }
            let (actual, sha256, hashes) = disk::hash_file(&mut f, self.cancel)?;
            if size != actual {
                return Err(stale());
            }
            self.bytes += size;
            let r = &self.draft.review;
            let offer = Offer {
                id: Uuid::new_v4(),
                name: hint,
                bytes: size,
                sha256,
                expires_at: r.expires_at,
            };
            let source = store::Source {
                grant: Grant {
                    fingerprint: r.fingerprint.clone(),
                    folder: Some(r.id),
                    offer,
                },
                path: file_path,
                identity,
                ttl: r.ttl_seconds,
            };
            self.draft.items.push((source, hashes));
        }
        Ok(())
    }
}
impl Draft {
    pub(super) fn matches(&self, fp: &str) -> bool {
        self.review.fingerprint == fp
    }

    fn revalidate(&self, cancel: &CancellationToken) -> Result<()> {
        let dir = root(&self.review.directory)?;
        if dir_id(&dir)? != self.root || self.review.expires_at <= now()? {
            return Err(stale());
        }
        for (s, _) in &self.items {
            let path = Path::new(&s.grant.offer.name);
            let mut parent = dir.try_clone().map_err(|_| io_error())?;
            for component in path.parent().ok_or_else(stale)?.components() {
                parent = parent
                    .open_dir_nofollow(component.as_os_str())
                    .map_err(|_| stale())?;
            }
            let mut f = open_file(&parent, Path::new(path.file_name().ok_or_else(stale)?))?;
            if identify(&f).map_err(|_| stale())? != s.identity
                || f.metadata().map_err(|_| io_error())?.len() != s.grant.offer.bytes
            {
                return Err(stale());
            }
            let (_, sha, _) = disk::hash_file(&mut f, cancel)?;
            if sha != s.grant.offer.sha256 {
                return Err(stale());
            }
        }
        Ok(())
    }
}
impl SharingService {
    pub(super) async fn preview_folder(
        &self,
        fp: String,
        directory: PathBuf,
        ttl: u32,
    ) -> Result<SharingReply> {
        if !valid_id(&fp) || !(1..=86400).contains(&ttl) {
            return Err(bad());
        }
        let _slot = self.0.hashing.try_acquire().map_err(|_| limit())?;
        let peer = fp.clone();
        self.0.store.run(move |db| store::peer(db, &peer)).await?;
        let cancel = self.0.closing.child_token();
        let profile = self.0.profile.clone();
        let draft = tokio::task::spawn_blocking(move || {
            let dir = root(&directory)?;
            let review = FolderReview {
                id: Uuid::new_v4(),
                fingerprint: fp,
                directory,
                ttl_seconds: ttl,
                expires_at: now()? + 300,
                approved: false,
                skipped: 0,
                files: vec![],
            };
            let mut d = Draft {
                root: dir_id(&dir)?,
                review,
                items: vec![],
            };
            Scan {
                draft: &mut d,
                private: &disk::identity_files(&profile)?,
                cancel: &cancel,
                seen: 0,
                bytes: 0,
            }
            .walk(&dir, Path::new(""), 0)?;
            if d.items.is_empty() {
                return Err(problem(
                    "sharing_folder_empty",
                    "La carpeta no contiene archivos regulares visibles",
                    "Elige una carpeta con archivos que quieras revisar",
                ));
            }
            d.items
                .sort_by(|a, b| a.0.grant.offer.name.cmp(&b.0.grant.offer.name));
            d.review.files = d.items.iter().map(|(s, _)| s.grant.offer.clone()).collect();
            Ok(d)
        })
        .await
        .map_err(|_| io_error())??;
        let _guard = self.0.auth.read().await;
        let f = draft.review.fingerprint.clone();
        self.0.store.run(move |db| store::peer(db, &f)).await?;
        let r = draft.review.clone();
        *self.0.folder.lock().await = Some(draft);
        Ok(SharingReply::Folder(r))
    }
    pub(super) async fn approve_folder(&self, id: Uuid) -> Result<SharingReply> {
        let _slot = self.0.hashing.try_acquire().map_err(|_| limit())?;
        if let Some(existing) = self.0.store.run(move |db| store::folder(db, id)).await? {
            return Ok(SharingReply::Folder(existing));
        }
        let draft = self
            .0
            .folder
            .lock()
            .await
            .as_ref()
            .filter(|d| d.review.id == id)
            .ok_or_else(stale)?
            .clone();
        let cancel = self.0.closing.child_token();
        let draft = tokio::task::spawn_blocking(move || {
            draft.revalidate(&cancel)?;
            Ok::<_, Problem>(draft)
        })
        .await
        .map_err(|_| io_error())??;
        let _guard = self.0.auth.write().await;
        if self
            .0
            .folder
            .lock()
            .await
            .as_ref()
            .is_none_or(|d| d.review.id != id)
        {
            return Err(stale());
        }
        let value = self
            .0
            .store
            .run(move |db| store::confirm_folder(db, draft.review, draft.items))
            .await?;
        self.0.folder.lock().await.take();
        Ok(SharingReply::Folder(value))
    }
}
