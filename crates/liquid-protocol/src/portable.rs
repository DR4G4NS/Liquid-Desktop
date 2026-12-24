//! Shared with the standalone Windows ZIP launchers. Keep this module std-only.
use std::io::{self, Read};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub(super) const INVALID_MARKER: &str = concat!(
    "Falta liquid.portable o es inválido. Vuelve a extraer el ZIP completo. / ",
    "Missing or invalid liquid.portable. Extract the entire ZIP again."
);

pub(super) fn portable_data_dir(exe: &Path) -> io::Result<Option<PathBuf>> {
    // Only the portable ZIP carries this fixed marker *beside the binaries*.
    // No parent search, working-directory lookup or path from marker contents.
    const MARKER: &[u8] = b"Liquid portable v1\n";
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    let Some(bin) = exe
        .parent()
        .filter(|p| p.file_name().is_some_and(|s| s.eq_ignore_ascii_case("bin")))
    else {
        return Ok(None);
    };
    let mut file = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(bin.join("liquid.portable"))
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let metadata = file.metadata()?;
    let mut bytes = [0u8; MARKER.len()];
    if !metadata.is_file()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || metadata.len() != MARKER.len() as u64
        || file.read_exact(&mut bytes).is_err()
        || bytes != MARKER
    {
        return Err(io::Error::other(INVALID_MARKER));
    }
    let root = bin
        .parent()
        .ok_or_else(|| io::Error::other(INVALID_MARKER))?;
    // Keep the same spelling as the browser binding even when Windows returns
    // a verbatim absolute drive path.
    let root = root
        .to_str()
        .and_then(|s| s.strip_prefix(r"\\?\"))
        .map(Path::new)
        .filter(|p| p.is_absolute())
        .unwrap_or(root);
    Ok(Some(root.join("data")))
}
