//! IMM reports signed byte counts. GPUI takes UTF-16 offsets within the preedit.
use gpui::PlatformInputHandler;

// Bound each transient allocation on the UI thread, including an inconsistent
// count from the input method. No partial string is ever dispatched.
const MAX_UNITS: usize = 64 * 1024;

pub(super) fn read_text(bytes: i32, copy: impl FnOnce(&mut [u16]) -> i32) -> Option<String> {
    let count = usize::try_from(bytes).ok()?;
    if !count.is_multiple_of(size_of::<u16>()) || count / size_of::<u16>() > MAX_UNITS {
        return None;
    }
    let mut units = vec![0u16; count / size_of::<u16>()];
    if !units.is_empty() && copy(&mut units) != bytes {
        return None;
    }
    String::from_utf16(&units).ok()
}

/// Use the suggested position only beside unconverted input. Returning None
/// lets the editor put the caret at the end of the preedit.
pub(super) fn read_cursor(
    text: &str,
    position: i32,
    attr_bytes: i32,
    input_attr: u8,
    copy: impl FnOnce(&mut [u8]) -> i32,
) -> Option<usize> {
    let pos = usize::try_from(position).ok()?;
    let count = usize::try_from(attr_bytes).ok()?;
    if count == 0 || count > MAX_UNITS || pos > count || count != text.encode_utf16().count() {
        return None;
    }
    // Never place the caret between the two halves of a surrogate pair.
    if matches!(text.encode_utf16().nth(pos), Some(0xdc00..=0xdfff)) {
        return None;
    }
    let mut attrs = vec![0u8; count];
    if copy(&mut attrs) != attr_bytes {
        return None;
    }
    (attrs.get(pos) == Some(&input_attr) || (pos > 0 && attrs[pos - 1] == input_attr))
        .then_some(pos)
}

pub(super) fn cancel(input: &mut PlatformInputHandler) {
    // A late cancellation or an empty result may follow a commit or focus
    // change. An implicit range would delete the new ordinary selection.
    if let Some(range) = input.marked_text_range() {
        input.replace_text_in_range(Some(range), "");
    }
}

pub(super) fn apply(
    input: &mut PlatformInputHandler,
    result: Option<&str>,
    preedit: Option<&str>,
    cursor: Option<usize>,
) {
    // A single event can accept one segment and start the next. The first
    // edit consumes the previous mark or selection exactly once.
    let result = result.filter(|text| !text.is_empty());
    if let Some(result) = result {
        input.replace_text_in_range(None, result);
    }
    if let Some(preedit) = preedit.filter(|text| !text.is_empty()) {
        input.replace_and_mark_text_in_range(None, preedit, cursor.map(|pos| pos..pos));
    } else if result.is_none() {
        cancel(input);
    }
}
