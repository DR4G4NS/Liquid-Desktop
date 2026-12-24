//! A drop prepares local text only. Its public diagnostics retain no provider data.
use super::{Language, lformat, ltext};
use gpui_kit::ExternalLinkDrop;
use liquid_i18n::Arg;
use liquid_protocol::{
    batch::{MAX_BATCH_ENTRIES, MAX_BATCH_TEXT_BYTES},
    batch_input::{BatchInputErrorKind, merge_text},
    storage::MAX_HTTP_URL_BYTES,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropIssue {
    Occupied,
    ReadFailed,
    Invalid(Option<usize>),
    Limit,
    ExistingControls,
}
impl DropIssue {
    pub(crate) fn message(self, lang: Language) -> String {
        match self {
            Self::Occupied => ltext(lang, "links-gui-drop-occupied"),
            Self::ReadFailed => ltext(lang, "links-gui-drop-read-failed"),
            Self::Invalid(Some(line)) => lformat(
                lang,
                "links-gui-drop-line",
                &[("line", Arg::Text(&line.to_string()))],
            ),
            Self::Invalid(None) => ltext(lang, "links-gui-drop-invalid"),
            Self::Limit => ltext(lang, "links-gui-drop-limit"),
            Self::ExistingControls => ltext(lang, "links-gui-drop-controls"),
        }
    }
}

#[derive(Default)]
pub(super) struct CaptureState {
    pub route_occupied: bool,
    pub pending_or_frozen: bool,
    pub editing: bool,
    pub importing: bool,
}

impl CaptureState {
    pub(super) fn occupied(&self) -> bool {
        self.route_occupied || self.pending_or_frozen || self.editing || self.importing
    }
}

/// Validate the whole incoming selection before joining it. The existing draft need not
/// already contain valid URLs: it is still an editable capture, not a submitted batch.
pub(super) fn compose(
    state: CaptureState,
    previous: &str,
    offer: &ExternalLinkDrop,
) -> Result<String, DropIssue> {
    let rows = match offer {
        ExternalLinkDrop::ReadFailed => return Err(DropIssue::ReadFailed),
        _ if state.occupied() => return Err(DropIssue::Occupied),
        ExternalLinkDrop::Links(rows) => rows,
        ExternalLinkDrop::Rejected { line } => return Err(DropIssue::Invalid(*line)),
    };
    if rows.is_empty() {
        return Err(DropIssue::Invalid(None));
    }
    if rows.len() > MAX_BATCH_ENTRIES || previous.len() > MAX_BATCH_TEXT_BYTES {
        return Err(DropIssue::Limit);
    }
    // Account for merge_text's separator and every newline in the incoming offer
    // before allocating a second copy. Never clip a URL or a trailing row.
    let mut bytes = previous.len() + usize::from(!previous.is_empty()) + rows.len() - 1;
    for (index, row) in rows.iter().enumerate() {
        if row.len() > MAX_HTTP_URL_BYTES {
            return Err(DropIssue::Invalid(Some(index + 1)));
        }
        bytes = bytes
            .checked_add(row.len())
            .filter(|n| *n <= MAX_BATCH_TEXT_BYTES)
            .ok_or(DropIssue::Limit)?;
        if !ExternalLinkDrop::is_valid_link(row) {
            return Err(DropIssue::Invalid(Some(index + 1)));
        }
    }
    merge_text(previous, &rows.join("\n"), false).map_err(|e| match e.kind {
        BatchInputErrorKind::UnsupportedControls => DropIssue::ExistingControls,
        BatchInputErrorKind::TooManyEntries | BatchInputErrorKind::TooLarge => DropIssue::Limit,
        _ => DropIssue::Invalid(None),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dropped(rows: &[&str]) -> ExternalLinkDrop {
        ExternalLinkDrop::Links(rows.iter().map(|s| (*s).to_owned()).collect())
    }
    #[test]
    fn append_keeps_original_edits_order_duplicates_and_url_bytes() {
        let previous = "nota sin revisar\r\nhttps://old.test/%2F";
        let link = "HTTPS://example.test/🦀%2F?q=1+2#fragment";
        let added = compose(CaptureState::default(), previous, &dropped(&[link, link])).unwrap();
        assert_eq!(added, format!("{previous}\n{link}\n{link}"));
    }
    #[test]
    fn never_keeps_a_valid_prefix_or_exposes_provider_values() {
        let canary = "DROP_PRIVATE_TEST";
        for row in [
            format!("file:///{canary}"),
            format!("https://{canary}@example.test/"),
            format!("https://example.test:bad/{canary}"),
            format!("https://example.test/ok\nhttps://{canary}"),
        ] {
            let issue = compose(
                CaptureState::default(),
                "existing",
                &dropped(&["https://ok.test/", &row]),
            )
            .unwrap_err();
            assert_eq!(issue, DropIssue::Invalid(Some(2)));
            for lang in [Language::En, Language::Es] {
                let text = issue.message(lang);
                assert!(text.contains('2') && !text.contains(canary) && !text.contains("https://"));
            }
        }
        assert_eq!(
            compose(
                CaptureState::default(),
                "existing",
                &ExternalLinkDrop::Rejected { line: None }
            ),
            Err(DropIssue::Invalid(None))
        );
    }
    #[test]
    fn combined_capacity_is_atomic_even_when_the_provider_payload_fits() {
        let base = "https://ok.test/";
        let mut rows = vec![base.to_owned(); MAX_BATCH_ENTRIES - 1];
        let current = "draft";
        assert_eq!(
            compose(
                CaptureState::default(),
                current,
                &ExternalLinkDrop::Links(rows.clone())
            )
            .unwrap()
            .lines()
            .count(),
            MAX_BATCH_ENTRIES
        );
        rows.push(base.to_owned());
        assert_eq!(
            compose(
                CaptureState::default(),
                current,
                &ExternalLinkDrop::Links(rows)
            ),
            Err(DropIssue::Limit)
        );
        let previous = "x".repeat(MAX_BATCH_TEXT_BYTES - base.len() - 1);
        assert_eq!(
            compose(CaptureState::default(), &previous, &dropped(&[base]))
                .unwrap()
                .len(),
            MAX_BATCH_TEXT_BYTES
        );
        assert_eq!(
            compose(
                CaptureState::default(),
                &(previous + "x"),
                &dropped(&[base])
            ),
            Err(DropIssue::Limit)
        );
        let exact = format!("{base}{}", "x".repeat(MAX_HTTP_URL_BYTES - base.len()));
        assert!(compose(CaptureState::default(), "", &dropped(&[&exact])).is_ok());
        assert_eq!(
            compose(CaptureState::default(), "", &dropped(&[&(exact + "x")])),
            Err(DropIssue::Invalid(Some(1)))
        );
        assert_eq!(
            compose(
                CaptureState::default(),
                "previous\0capture",
                &dropped(&[base])
            ),
            Err(DropIssue::ExistingControls)
        );
    }
    #[test]
    fn each_active_editor_or_intention_prevents_preparation_even_for_a_valid_drop() {
        let offer = dropped(&["https://ok.test"]);
        for state in [
            CaptureState {
                route_occupied: true,
                ..Default::default()
            },
            CaptureState {
                pending_or_frozen: true,
                ..Default::default()
            },
            CaptureState {
                editing: true,
                ..Default::default()
            },
            CaptureState {
                importing: true,
                ..Default::default()
            },
        ] {
            assert_eq!(compose(state, "draft", &offer), Err(DropIssue::Occupied));
        }
    }
}
