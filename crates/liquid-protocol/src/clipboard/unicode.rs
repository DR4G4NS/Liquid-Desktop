/// CF_UNICODETEXT is terminated, little-endian UTF-16. The allocation may
/// have padding after the terminator; never import it as a second item.
pub(super) fn decode(data: &[u16], limit: usize) -> Option<Vec<u8>> {
    if data.len() > limit + 1 {
        return None;
    }
    let end = data.iter().position(|unit| *unit == 0)?;
    let mut text = String::with_capacity(limit);
    for decoded in char::decode_utf16(data[..end].iter().copied()) {
        let character = decoded.ok()?;
        if text.len() + character.len_utf8() > limit {
            return None;
        }
        text.push(character);
    }
    Some(text.into_bytes())
}
#[cfg(test)]
mod tests {
    use super::{super::MAX_LINK_BYTES, decode};
    use crate::batch::MAX_BATCH_TEXT_BYTES;
    #[test]
    fn windows_terminator_invalid_utf16_and_utf8_expansion() {
        assert_eq!(
            decode(&[104, 105, 0, 120], MAX_LINK_BYTES).as_deref(),
            Some(&b"hi"[..])
        );
        assert!(decode(&[104, 105], MAX_LINK_BYTES).is_none());
        assert!(decode(&[0xd800, 0], MAX_LINK_BYTES).is_none());
        let mut value = vec![0x754c; MAX_LINK_BYTES / 3 + 1];
        value.push(0);
        assert!(decode(&value, MAX_LINK_BYTES).is_none());
        assert!(decode(&value, MAX_BATCH_TEXT_BYTES).is_some());
    }
    #[test]
    fn explicit_multiline_paste_has_a_separate_utf8_budget() {
        let prefix = "é界💧\r\nq\nc\n";
        let exact = format!(
            "{prefix}{}",
            "x".repeat(MAX_BATCH_TEXT_BYTES - prefix.len())
        );
        let mut input: Vec<_> = exact.encode_utf16().chain([0]).collect();
        assert_eq!(
            decode(&input, MAX_BATCH_TEXT_BYTES).as_deref(),
            Some(exact.as_bytes())
        );
        assert!(decode(&input, MAX_LINK_BYTES).is_none());
        input.insert(0, b'x' as u16);
        assert!(decode(&input, MAX_BATCH_TEXT_BYTES).is_none());
    }
}
