//! OLE input boundary of the window's existing IDropTarget. No clipboard access.
#![deny(unsafe_op_in_unsafe_fn)]

use gpui::{ExternalLinkDrop, ExternalPaths};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows::Win32::Foundation::{DV_E_FORMATETC, S_OK};
use windows::Win32::Globalization::{CP_ACP, MB_ERR_INVALID_CHARS, MultiByteToWideChar};
use windows::Win32::System::{
    Com::{
        DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM,
        StructuredStorage::CreateStreamOnHGlobal, TYMED_HGLOBAL,
    },
    DataExchange::RegisterClipboardFormatW,
    Memory::GlobalSize,
    Ole::{CF_HDROP, CF_UNICODETEXT, ReleaseStgMedium},
};
use windows::core::w;

const MAX_TEXT: usize = 65536;
const MAX_MEDIUM: usize = MAX_TEXT * 2 + 2;
const MAX_ROWS: usize = 128;
const MAX_FILES_BYTES: usize = 1 << 20;
const MAX_FILES: usize = 128;
const MAX_PATH_UNITS: usize = 32767;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    UrlW(u16),
    Files,
    Unicode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Registration,
    Query,
    Unsupported,
    GetData,
    Medium,
    MediumSize,
    Read,
    Terminator,
    Utf16,
    TextSize,
    Rows,
    Url { line: usize },
}
impl Failure {
    pub(super) fn rejection(self) -> ExternalLinkDrop {
        ExternalLinkDrop::Rejected {
            line: if let Self::Url { line } = self {
                Some(line)
            } else {
                None
            },
        }
    }
}
impl Kind {
    fn id(self) -> u16 {
        match self {
            Self::UrlW(id) => id,
            Self::Files => CF_HDROP.0,
            Self::Unicode => CF_UNICODETEXT.0,
        }
    }
}

fn spec(id: u16) -> FORMATETC {
    FORMATETC {
        cfFormat: id,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}
fn url_format() -> Result<u16, Failure> {
    // Static SDK name (CFSTR_INETURLW); registers an ID, does not open the clipboard.
    let value = unsafe { RegisterClipboardFormatW(w!("UniformResourceLocatorW")) };
    u16::try_from(value)
        .ok()
        .filter(|id| *id != 0)
        .ok_or(Failure::Registration)
}

pub(super) fn select(obj: &IDataObject) -> Result<Kind, Failure> {
    let url_id = url_format()?;
    for (kind, id) in [
        (Kind::UrlW(url_id), url_id),
        (Kind::Files, CF_HDROP.0),
        (Kind::Unicode, CF_UNICODETEXT.0),
    ] {
        let spec = spec(id);
        // The request is live for the call; only this object's format is queried.
        match unsafe { obj.QueryGetData(&spec) } {
            S_OK => return Ok(kind),
            DV_E_FORMATETC => continue,
            // A non-format error (including incompatible media) is not proof
            // of absence. Never reinterpret a broken preferred format as text.
            _ => return Err(Failure::Query),
        }
    }
    Err(Failure::Unsupported)
}
struct Medium(STGMEDIUM);
impl Drop for Medium {
    fn drop(&mut self) {
        // One successful GetData transferred exactly one STGMEDIUM. Its
        // pUnkForRelease, if any, decides who actually frees the HGLOBAL.
        unsafe { ReleaseStgMedium(&mut self.0) }
    }
}

// Use the frozen descriptor on the actual Drop object; never re-select here.
fn read(obj: &IDataObject, kind: Kind) -> Result<Vec<u8>, Failure> {
    let spec = spec(kind.id());
    // Valid request pointer, matching apartment. Wrap successful GetData before
    // checking anything else: even an unusable medium must be released.
    let medium = Medium(unsafe { obj.GetData(&spec) }.map_err(|_| Failure::GetData)?);
    if medium.0.tymed != TYMED_HGLOBAL.0 as u32 {
        return Err(Failure::Medium);
    }
    // The checked tag selects precisely this union member.
    let handle = unsafe { medium.0.u.hGlobal };
    if handle.is_invalid() {
        return Err(Failure::Medium);
    }
    // GlobalSize is the allocation bound, not a declaration of string length.
    let size = unsafe { GlobalSize(handle) };
    if kind == Kind::Files {
        if !(20..=MAX_FILES_BYTES).contains(&size) {
            return Err(Failure::MediumSize);
        }
    } else {
        valid_size(size)?;
    }
    // Read via the OLE memory stream, not a Rust slice over foreign padding.
    // false retains ownership in 'medium'. Read is exact, no write or resize.
    let bytes = {
        let stream = unsafe { CreateStreamOnHGlobal(handle, false) }.map_err(|_| Failure::Read)?;
        let mut bytes = vec![0u8; size];
        let mut read = 0;
        let hr = unsafe { stream.Read(bytes.as_mut_ptr().cast(), size as u32, Some(&mut read)) };
        if hr != S_OK || read as usize != size {
            return Err(Failure::Read);
        }
        bytes
    };
    drop(medium);
    Ok(bytes)
}
pub(super) fn links(obj: &IDataObject, kind: Kind) -> ExternalLinkDrop {
    debug_assert_ne!(kind, Kind::Files);
    read(obj, kind)
        .and_then(|bytes| decode(kind, &bytes))
        .map(ExternalLinkDrop::Links)
        .unwrap_or_else(Failure::rejection)
}
pub(super) fn files(obj: &IDataObject) -> Result<ExternalPaths, Failure> {
    decode_files(&read(obj, Kind::Files)?)
}

fn valid_size(n: usize) -> Result<(), Failure> {
    if !(2..=MAX_MEDIUM).contains(&n) || !n.is_multiple_of(2) {
        return Err(Failure::MediumSize);
    }
    Ok(())
}
fn decode(kind: Kind, bytes: &[u8]) -> Result<Vec<String>, Failure> {
    valid_size(bytes.len())?;
    let words = || {
        bytes
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    };
    let mut tail = words();
    let mut count = 0;
    loop {
        match tail.next() {
            None => return Err(Failure::Terminator),
            Some(0) => break,
            Some(_) => count += 1,
        }
    }
    if tail.any(|w| w != 0) {
        return Err(Failure::Terminator);
    }
    let mut text = String::new();
    for ch in char::decode_utf16(words().take(count)) {
        let ch = ch.map_err(|_| Failure::Utf16)?;
        if text.len() + ch.len_utf8() > MAX_TEXT {
            return Err(Failure::TextSize);
        }
        text.push(ch);
    }
    if matches!(kind, Kind::UrlW(_)) && text.contains(['\r', '\n']) {
        return Err(Failure::Rows);
    }
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        if lines.len() == MAX_ROWS {
            return Err(Failure::Rows);
        }
        let invalid = Failure::Url { line: index + 1 };
        if !ExternalLinkDrop::is_valid_link(line) {
            return Err(invalid);
        }
        lines.push(line.to_owned());
    }
    if lines.is_empty() {
        return Err(Failure::Rows);
    }
    Ok(lines)
}

// DROPFILES is a 20-byte header followed by a double-NUL-terminated name
// list. Decode an owned bounded copy; never ask Shell to scan foreign bytes.
fn decode_files(bytes: &[u8]) -> Result<ExternalPaths, Failure> {
    if !(20..=MAX_FILES_BYTES).contains(&bytes.len()) {
        return Err(Failure::MediumSize);
    }
    let offset = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    if offset < 20 || offset >= bytes.len() {
        return Err(Failure::Medium);
    }
    let wide = bytes[16..20] != [0; 4];
    let data = &bytes[offset..];
    if wide && !offset.is_multiple_of(2) {
        return Err(Failure::Medium);
    }
    let mut out = ExternalPaths::default();
    let unit = if wide { 2 } else { 1 };
    let mut start = 0;
    // Ignore allocation padding after the end of a valid file list.
    for (index, word) in data.chunks_exact(unit).enumerate() {
        if word.iter().any(|&byte| byte != 0) {
            continue;
        }
        let end = index * unit;
        if start == end {
            return if out.0.is_empty() {
                Err(Failure::Medium)
            } else {
                Ok(out)
            };
        }
        let path = &data[start..end];
        if path.len() / unit > MAX_PATH_UNITS || out.0.len() == MAX_FILES {
            return Err(Failure::MediumSize);
        }
        let utf16 = if wide {
            path.chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect::<Vec<_>>()
        } else {
            // ANSI DROPFILES uses the active Windows code page. Both slices
            // have explicit bounded lengths; the conversion never reads a terminator.
            let mut result = vec![0u16; path.len()];
            let n = unsafe {
                MultiByteToWideChar(CP_ACP, MB_ERR_INVALID_CHARS, path, Some(&mut result))
            };
            if n <= 0 {
                return Err(Failure::Medium);
            }
            result.truncate(n as usize);
            result
        };
        out.0.push(PathBuf::from(OsString::from_wide(&utf16)));
        start = end + unit;
    }
    Err(Failure::Terminator)
}

#[cfg(test)]
mod tests;

// No reference to the provider survives an OLE callback. Files are the only
// format for which GPUI expects a preview during Enter/Over.
#[derive(Default)]
pub(super) enum Gesture {
    #[default]
    Idle,
    Reject,
    Text(Kind),
    Files(ExternalPaths),
}
pub(super) enum Finish {
    None,
    Files(bool),
    Text(ExternalLinkDrop),
}
/// The target acknowledges incorporation into its draft explicitly. Hover,
/// hit-tests, diagnostics and consumed-but-busy targets are not success.
pub(super) fn accepted(
    valid: bool,
    current: bool,
    result: Option<gpui::DispatchEventResult>,
) -> bool {
    valid && current && result.is_some_and(|r| !r.propagate && r.default_prevented)
}
impl Gesture {
    pub(super) fn enter(obj: Option<&IDataObject>, can_copy: bool) -> Self {
        let Some(obj) = obj.filter(|_| can_copy) else {
            return Self::Idle;
        };
        match select(obj) {
            Ok(Kind::Files) => files(obj).map(Self::Files).unwrap_or(Self::Idle),
            Ok(kind) => Self::Text(kind),
            Err(Failure::Unsupported) => Self::Idle,
            Err(_) => Self::Reject,
        }
    }
    pub(super) fn accepts_copy(&self) -> bool {
        matches!(self, Self::Text(_) | Self::Files(_))
    }
    pub(super) fn finish(self, obj: Option<&IDataObject>, can_copy: bool) -> Finish {
        let actual = obj.filter(|_| can_copy);
        match self {
            Self::Idle => Finish::None,
            Self::Reject if can_copy => Finish::Text(ExternalLinkDrop::Rejected { line: None }),
            Self::Text(kind) if can_copy => Finish::Text(
                actual
                    .map(|obj| links(obj, kind))
                    .unwrap_or(ExternalLinkDrop::Rejected { line: None }),
            ),
            Self::Files(preview) => Finish::Files(
                actual.is_some_and(|obj| files(obj).is_ok_and(|current| current == preview)),
            ),
            _ => Finish::None,
        }
    }
}
