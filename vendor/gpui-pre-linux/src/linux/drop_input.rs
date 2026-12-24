//! Parses one complete drag offer without resolving URLs, hosts or filesystem paths.
use gpui::ExternalLinkDrop;
use std::fmt;

pub(crate) use super::drop_limits::MAX_BYTES;
const MAX_ROWS: usize = 128;
const MAX_URI_BYTES: usize = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OfferType {
    UriList,
    Text,
}

#[derive(PartialEq, Eq)]
pub(crate) enum DropInput {
    Links(Vec<String>),
    Files(Vec<Vec<u8>>),
    Rejected { line: Option<usize> },
}

impl fmt::Debug for DropInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Links(items) => f
                .debug_struct("Links")
                .field("count", &items.len())
                .finish(),
            Self::Files(items) => f
                .debug_struct("Files")
                .field("count", &items.len())
                .finish(),
            Self::Rejected { line } => f.debug_struct("Rejected").field("line", line).finish(),
        }
    }
}

pub(crate) fn parse(offer: OfferType, input: &[u8]) -> DropInput {
    if input.len() > MAX_BYTES {
        return DropInput::Rejected { line: None };
    }
    let text = match std::str::from_utf8(input) {
        Ok(text) => text,
        Err(error) => {
            let line = input[..error.valid_up_to()]
                .iter()
                .filter(|byte| **byte == b'\n')
                .count()
                + 1;
            return DropInput::Rejected { line: Some(line) };
        }
    };

    let mut links = Vec::new();
    let mut files = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let rejected = DropInput::Rejected {
            line: Some(index + 1),
        };
        // lines() accepts LF or CRLF; an isolated CR (even at EOF), NUL
        // or other control in a URI or a comment is not a line separator.
        if line.chars().any(char::is_control) {
            return rejected;
        }
        if line.is_empty() || (offer == OfferType::UriList && line.starts_with('#')) {
            continue;
        }
        if links.len() + files.len() == MAX_ROWS || line.len() > MAX_URI_BYTES {
            return rejected;
        }
        if ExternalLinkDrop::is_valid_link(line) {
            if !files.is_empty() {
                return rejected;
            }
            links.push(line.to_owned());
        } else if offer == OfferType::UriList
            && links.is_empty()
            && let Some(path) = local_path(line)
        {
            files.push(path);
        } else {
            return rejected;
        }
    }
    if !links.is_empty() {
        DropInput::Links(links)
    } else if !files.is_empty() {
        DropInput::Files(files)
    } else {
        DropInput::Rejected { line: None }
    }
}

// RFC 8089 local POSIX paths only: no DNS, userinfo, drive mapping, or URL
// normalisation. Decode the path bytes once; Unix filenames need not be UTF-8.
fn local_path(uri: &str) -> Option<Vec<u8>> {
    let (scheme, rest) = uri.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("file") {
        return None;
    }
    let path = if let Some(with_authority) = rest.strip_prefix("//") {
        let slash = with_authority.find('/')?;
        let (host, path) = with_authority.split_at(slash);
        if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
            return None;
        }
        path
    } else {
        rest
    };
    if !path.starts_with('/') || path.chars().any(char::is_whitespace) {
        return None;
    }
    let mut decoded = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        let byte = match byte {
            b'%' => (hex(bytes.next()?)? << 4) | hex(bytes.next()?)?,
            // RFC 3986 pchar plus slash. Query, fragment and backslash are
            // never part of a literal file path; %23 and %3F are filenames.
            b'/' | b':' | b'@' | b'-' | b'.' | b'_' | b'~' | b'!' | b'$' | b'&' | b'\'' | b'('
            | b')' | b'*' | b'+' | b',' | b';' | b'=' => byte,
            byte if byte.is_ascii_alphanumeric() || !byte.is_ascii() => byte,
            _ => return None,
        };
        decoded.push(byte);
    }
    // POSIX permits implementation-defined semantics for a leading "//".
    // It can also arise through a decoded slash. Never reinterpret it as local.
    if decoded.starts_with(b"//")
        || decoded
            .utf8_chunks()
            .any(|chunk| chunk.valid().chars().any(char::is_control))
    {
        return None;
    }
    Some(decoded)
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}
