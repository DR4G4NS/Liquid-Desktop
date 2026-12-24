use super::{DecodeError, UTF8_END, UTF8_START};
use alloc::string::String;

const LIMIT: usize = 64 * 1024;
const GB2312: &[u8; 94 * 94 * 2] = include_bytes!("gb2312.u16le");
const KSC5601_1987: &[u8; 94 * 94 * 2] = include_bytes!("euc_kr.u16le");
const JIS0208: &[u8; 94 * 94 * 2] = include_bytes!("euc_jp.u16le");

#[derive(Clone, Copy)]
enum Repertoire {
    Ascii,
    Latin1,
    Roman,
    Katakana,
    Double(&'static [u8; 94 * 94 * 2]),
}

fn graphic(byte: u8, right: bool) -> Result<u8, DecodeError> {
    if (byte >= 0x80) != right || !(0x21..=0x7e).contains(&(byte & 0x7f)) {
        return Err(DecodeError::InvalidEncoding);
    }
    Ok(byte & 0x7f)
}

pub fn compound_text_to_utf8(mut bytes: &[u8]) -> Result<String, DecodeError> {
    use DecodeError::{InvalidEncoding, UnsupportedEncoding};
    use Repertoire::*;
    if bytes.len() > LIMIT {
        return Err(InvalidEncoding);
    }
    let mut gl = Ascii;
    let mut gr = Latin1;
    let mut out = String::with_capacity(bytes.len());
    while let Some((&byte, rest)) = bytes.split_first() {
        if bytes.starts_with(UTF8_START) {
            let text = &bytes[UTF8_START.len()..];
            let end = text
                .iter()
                .position(|&b| b == 0x1b)
                .ok_or(InvalidEncoding)?;
            let run = core::str::from_utf8(&text[..end]).map_err(|_| InvalidEncoding)?;
            if run.len() > LIMIT - out.len() {
                return Err(InvalidEncoding);
            }
            out.push_str(run);
            bytes = text[end..].strip_prefix(UTF8_END).ok_or(InvalidEncoding)?;
            continue;
        }
        if byte == 0x1b {
            let (slot, charset, consumed) = match rest {
                [b'(', b'B', ..] => (&mut gl, Ascii, 2),
                [b'(', b'J', ..] => (&mut gl, Roman, 2),
                [b'(', b'I', ..] => (&mut gl, Katakana, 2),
                [b')', b'I', ..] => (&mut gr, Katakana, 2),
                [b'-', b'A', ..] => (&mut gr, Latin1, 2),
                [b'$', side @ (b'(' | b')'), final_byte, ..] => {
                    let table = match final_byte {
                        b'A' => GB2312,
                        b'B' => JIS0208,
                        b'C' => KSC5601_1987,
                        _ => return Err(UnsupportedEncoding),
                    };
                    (
                        if *side == b'(' { &mut gl } else { &mut gr },
                        Double(table),
                        3,
                    )
                }
                _ => return Err(UnsupportedEncoding),
            };
            *slot = charset;
            bytes = &rest[consumed..];
            continue;
        }
        bytes = rest;
        let right = byte >= 0x80;
        let c = match byte {
            b' ' | b'\t' | b'\n' => char::from(byte),
            0..=0x1f | 0x7f..=0x9f => return Err(InvalidEncoding),
            _ => match if right { gr } else { gl } {
                Ascii | Latin1 => char::from(byte),
                Roman => match byte {
                    b'\\' => '¥',
                    b'~' => '‾',
                    b => b.into(),
                },
                Katakana => {
                    let cell = graphic(byte, right)?;
                    if cell > 0x5f {
                        return Err(InvalidEncoding);
                    }
                    char::from_u32(0xff61 + u32::from(cell - 0x21)).ok_or(InvalidEncoding)?
                }
                Double(table) => {
                    let row = graphic(byte, right)? - 0x21;
                    let (&next, remaining) = rest.split_first().ok_or(InvalidEncoding)?;
                    let cell = graphic(next, right)? - 0x21;
                    let at = 2 * (usize::from(row) * 94 + usize::from(cell));
                    let scalar = u16::from_le_bytes([table[at], table[at + 1]]);
                    if scalar == 0 {
                        return Err(InvalidEncoding);
                    }
                    bytes = remaining;
                    char::from_u32(u32::from(scalar)).ok_or(InvalidEncoding)?
                }
            },
        };
        if c.len_utf8() > LIMIT - out.len() {
            return Err(InvalidEncoding);
        }
        out.push(c);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn designations_preserve_ascii_and_switch_both_halves() {
        assert_eq!(
            compound_text_to_utf8(b"a\x1b$(A$K\x1b(B!\x1b$)A\xa4\xcb").unwrap(),
            "aに!に"
        );
        assert_eq!(
            compound_text_to_utf8(b"\x1b$)A\xa1\xa4\xa1\xaa").unwrap(),
            "・―"
        );
    }

    #[test]
    fn korean_xlib_preedit_and_commit_in_both_halves() {
        assert_eq!(compound_text_to_utf8(b"\x1b$(C$>").unwrap(), "ㅎ");
        assert_eq!(compound_text_to_utf8(b"\x1b$(CGQ1[").unwrap(), "한글");
        assert_eq!(compound_text_to_utf8(b"\x1b$)C\xc7\xd1\xb1\xdb").unwrap(), "한글");
    }

    #[test]
    fn incomplete_and_unassigned_text_does_not_produce_substitution() {
        for data in [
            &b"\x1b%G"[..],
            b"\x1b%Gx\x1b%!",
            b"\x1b$(A$",
            b"\x1b$)A\xfe\xfe",
            b"\x1b$(A$\xcb",
            b"\x1b$(D!!",
            b"\x1b$(CG",
            b"\x1b$)C\xfe\xfe",
        ] {
            assert!(compound_text_to_utf8(data).is_err());
        }
        assert!(compound_text_to_utf8(&alloc::vec![0xe9;LIMIT]).is_err());
    }
}
