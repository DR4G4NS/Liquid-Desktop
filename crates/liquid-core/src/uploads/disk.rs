use super::*;
use liquid_protocol::file_identity::{LocalFileIdentity, identify};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::Read,
};

pub(super) const PART: u64 = 5 * 1024 * 1024;
pub(super) const MAX: u64 = 2 * 1024 * 1024 * 1024;
pub(super) const CHUNK: usize = 64 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Identity {
    pub file: LocalFileIdentity,
    pub len: u64,
    pub digest: String,
    pub parts: Vec<String>,
}

pub(super) fn open(path: &Path) -> Result<File, Problem> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path).map_err(|_| local())?;
    let meta = file.metadata().map_err(|_| local())?;
    if !meta.is_file() || meta.len() > MAX {
        return Err(local());
    }
    Ok(file)
}
pub(super) async fn fingerprint(
    path: PathBuf,
    stop: CancellationToken,
) -> Result<Identity, Problem> {
    tokio::task::spawn_blocking(move || {
        let mut f = open(&path)?;
        let file = identify(&f).map_err(|_| local())?;
        let len = f.metadata().map_err(|_| local())?.len();
        let mut total = Sha256::new();
        let mut parts = vec![];
        let mut buf = [0; CHUNK];
        let mut pos = 0;
        while pos < len {
            let mut part = Sha256::new();
            let end = len.min(pos + PART);
            while pos < end {
                check(&stop)?;
                let want = (end - pos).min(CHUNK as u64) as usize;
                f.read_exact(&mut buf[..want]).map_err(|_| changed())?;
                total.update(&buf[..want]);
                part.update(&buf[..want]);
                pos += want as u64;
            }
            parts.push(sign::hex(&part.finalize()));
        }
        if f.read(&mut buf[..1]).map_err(|_| local())? != 0 {
            return Err(changed());
        }
        Ok(Identity {
            file,
            len,
            parts,
            digest: sign::hex(&total.finalize()),
        })
    })
    .await
    .map_err(|_| local())?
}
pub(super) async fn reader(path: PathBuf, identity: &Identity) -> Result<tokio::fs::File, Problem> {
    let f = tokio::task::spawn_blocking(move || open(&path))
        .await
        .map_err(|_| local())??;
    if identify(&f).map_err(|_| local())? != identity.file
        || f.metadata().map_err(|_| local())?.len() != identity.len
    {
        return Err(changed());
    }
    Ok(tokio::fs::File::from_std(f))
}
