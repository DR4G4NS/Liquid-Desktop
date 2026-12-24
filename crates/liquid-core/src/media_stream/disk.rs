use super::{changed, io_error, net::Blob, store::Entry};
use crate::sidecars::RemuxInput;
use liquid_protocol::Problem;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn sha(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}
pub fn object(dir: &Path, digest: &str) -> Result<PathBuf, Problem> {
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(io_error());
    }
    Ok(dir.join(digest))
}
fn regular(path: &Path) -> Result<File, Problem> {
    let mut op = OpenOptions::new();
    op.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        op.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        op.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = op.open(path).map_err(|_| io_error())?;
    #[cfg(windows)]
    crate::publication_windows::regular(&file).map_err(|_| io_error())?;
    if !file.metadata().map_err(|_| io_error())?.is_file() {
        return Err(io_error());
    }
    Ok(file)
}
fn verify_copy(dir: &Path, name: &str, max: u64, dst: &mut impl Write) -> Result<u64, Problem> {
    let mut f = regular(&object(dir, name)?)?;
    let mut hash = Sha256::new();
    let mut count = 0;
    let mut chunk = [0; 65536];
    loop {
        let n = f.read(&mut chunk).map_err(|_| io_error())?;
        if n == 0 {
            break;
        }
        if n as u64 > max.saturating_sub(count) {
            return Err(changed());
        }
        hash.update(&chunk[..n]);
        dst.write_all(&chunk[..n]).map_err(|_| io_error())?;
        count += n as u64;
    }
    if hex(&hash.finalize()) != name {
        return Err(changed());
    }
    Ok(count)
}
#[cfg(unix)]
pub(super) fn sync_dir(path: &Path) -> Result<(), Problem> {
    File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|_| io_error())
}
#[cfg(not(unix))]
pub(super) fn sync_dir(_path: &Path) -> Result<(), Problem> {
    Ok(())
}

/// Validate identity and plaintext allowance before creating any files.
pub async fn put(
    dir: &Path,
    blob: Blob,
    aes: Option<([u8; 16], [u8; 16])>,
    expected: Option<String>,
    allowance: u64,
    counted_maps: Vec<String>,
) -> Result<(String, u64), Problem> {
    let dir = dir.to_owned();
    tokio::task::spawn_blocking(move || {
        let mut blob = blob;
        if let Some((key, iv)) = aes {
            use aes::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
            let n = cbc::Decryptor::<aes::Aes128>::new(&key.into(), &iv.into())
                .decrypt_padded_mut::<Pkcs7>(&mut blob.bytes)
                .map_err(|_| super::bad())?
                .len();
            blob.bytes.truncate(n);
            if n == 0 {
                return Err(super::bad());
            }
        }
        let name = sha(&blob.bytes);
        let length = blob.bytes.len() as u64;
        if expected.as_ref().is_some_and(|s| *s != name) {
            return Err(changed());
        }
        if length > allowance && !counted_maps.contains(&name) {
            return Err(super::limit());
        }
        let path = object(&dir, &name)?;
        if expected.is_some() || path.try_exists().map_err(|_| io_error())? {
            if verify_copy(&dir, &name, length, &mut std::io::sink())? != length {
                return Err(changed());
            }
        } else {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(|_| io_error())?;
            tmp.write_all(&blob.bytes)
                .and_then(|()| tmp.as_file().sync_all())
                .map_err(|_| io_error())?;
            tmp.persist_noclobber(path).map_err(|_| io_error())?;
            sync_dir(&dir)?;
        }
        Ok((name, length))
    })
    .await
    .map_err(|_| io_error())?
}
pub async fn assemble(
    dir: PathBuf,
    entries: Vec<Entry>,
    tracks: Vec<(String, String)>,
    cancel: CancellationToken,
) -> Result<Vec<RemuxInput>, Problem> {
    tokio::task::spawn_blocking(move || {
        let mut inputs = vec![];
        let mut remaining = 512_u64 << 20;
        for (id, kind) in tracks {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(|_| io_error())?;
            let out = tmp.as_file_mut();
            let mut hasher = Sha256::new();
            let mut init = None;
            let mut count = 0;
            struct Writer<'a>(&'a mut File, &'a mut Sha256);
            impl Write for Writer<'_> {
                fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                    let n = self.0.write(b)?;
                    self.1.update(&b[..n]);
                    Ok(n)
                }
                fn flush(&mut self) -> std::io::Result<()> {
                    self.0.flush()
                }
            }
            let mut pipe = Writer(out, &mut hasher);
            for e in entries.iter().filter(|e| e.track == id && !e.gap) {
                if cancel.is_cancelled() {
                    return Err(super::paused());
                }
                let next = e.init.as_ref().map(|i| (e.period, i));
                if count > 0 && init.map(|(_, name)| name) != next.map(|(_, name)| name) {
                    return Err(liquid_protocol::Problem::new(
                        "media_init_changed",
                        "La configuración de una pista cambia durante la grabación",
                        "Conserva los fragmentos para procesar por separado cada configuración",
                    ));
                }
                if init.is_none() {
                    if let Some((_, i)) = next {
                        let size = regular(&object(&dir, i)?)?
                            .metadata()
                            .map_err(|_| io_error())?
                            .len();
                        remaining = remaining.checked_sub(size).ok_or_else(super::limit)?;
                        if verify_copy(&dir, i, size, &mut pipe)? != size {
                            return Err(changed());
                        }
                    }
                    init = next;
                }
                remaining = remaining.checked_sub(e.length).ok_or_else(super::limit)?;
                if regular(&object(&dir, &e.name)?)?
                    .metadata()
                    .map_err(|_| io_error())?
                    .len()
                    != e.length
                    || verify_copy(&dir, &e.name, e.length, &mut pipe)? != e.length
                {
                    return Err(changed());
                }
                count += 1;
            }
            if count == 0 {
                return Err(super::bad());
            }
            out.sync_all().map_err(|_| io_error())?;
            let digest = hex(&hasher.finalize());
            let path = object(&dir, &digest)?;
            if path.try_exists().map_err(|_| io_error())? {
                verify_copy(&dir, &digest, 512 << 20, &mut std::io::sink())?;
            } else {
                tmp.persist_noclobber(&path).map_err(|_| io_error())?;
                sync_dir(&dir)?;
            }
            inputs.push(RemuxInput {
                path,
                sha256: digest,
                kind,
            });
        }
        Ok(inputs)
    })
    .await
    .map_err(|_| io_error())?
}
pub async fn ts_region(dir: &Path, entry: &Entry) -> Result<PathBuf, Problem> {
    let dir = dir.to_owned();
    let e = entry.clone();
    tokio::task::spawn_blocking(move || {
        if e.length < 188 * 3 || !e.length.is_multiple_of(188) || e.init.is_some() {
            return Err(super::unsupported());
        }
        let path = object(&dir, &e.name)?;
        let mut file = std::io::BufReader::new(regular(&path)?);
        let mut hash = Sha256::new();
        let mut packet = [0; 188];
        let mut pat = false;
        for _ in 0..e.length / 188 {
            file.read_exact(&mut packet).map_err(|_| io_error())?;
            if packet[0] != 0x47 || packet[1] & 0x80 != 0 || packet[3] & 0x30 == 0 {
                return Err(super::unsupported());
            }
            pat |= packet[1] & 0x1f == 0 && packet[2] == 0;
            hash.update(packet);
        }
        if !pat {
            return Err(super::unsupported());
        }
        if file.read(&mut packet).map_err(|_| io_error())? != 0 || hex(&hash.finalize()) != e.name {
            return Err(changed());
        }
        Ok(path)
    })
    .await
    .map_err(|_| io_error())?
}
