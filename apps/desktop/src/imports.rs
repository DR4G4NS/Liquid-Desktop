//! Capture-side import state. It never accepts a batch or sends network work.
use liquid_protocol::{
    Uuid,
    batch_input::{BatchInputError, merge_text},
    client::FileImportOutcome,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ImportMode {
    #[default]
    Append,
    Replace,
}

struct PendingImport {
    id: Uuid,
    baseline: String,
    mode: ImportMode,
}

#[derive(Default)]
pub(crate) struct ImportCapture {
    pending: Option<PendingImport>,
}

pub(crate) enum ImportIssue {
    Input(BatchInputError),
    CaptureChanged,
}

pub(crate) struct ImportUpdate {
    pub text: String,
    pub files: u8,
}

impl ImportCapture {
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
    pub fn request_id(&self) -> Option<Uuid> {
        self.pending.as_ref().map(|pending| pending.id)
    }

    pub fn begin(&mut self, id: Uuid, baseline: String, mode: ImportMode) -> bool {
        if self.pending.is_some() {
            return false;
        }
        self.pending = Some(PendingImport { id, baseline, mode });
        true
    }

    pub fn cancel(&mut self, id: Uuid) -> bool {
        if self.request_id() != Some(id) {
            return false;
        }
        self.pending = None;
        true
    }

    pub fn resolve(
        &mut self,
        outcome: FileImportOutcome,
        current: &str,
    ) -> Option<Result<ImportUpdate, ImportIssue>> {
        if self
            .pending
            .as_ref()
            .is_none_or(|pending| pending.id != outcome.request_id)
        {
            return None;
        }
        let pending = self.pending.take()?;
        if pending.baseline != current {
            return Some(Err(ImportIssue::CaptureChanged));
        }
        Some(match outcome.result {
            Ok(imported) => {
                merge_text(current, &imported.text, pending.mode == ImportMode::Replace)
                    .map(|text| ImportUpdate {
                        text,
                        files: imported.files,
                    })
                    .map_err(ImportIssue::Input)
            }
            Err(error) => Err(ImportIssue::Input(error)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{ImportCapture, ImportIssue, ImportMode};
    use liquid_protocol::{
        Uuid,
        batch::MAX_BATCH_TEXT_BYTES,
        batch_input::{BatchInputError, BatchInputErrorKind, ImportedLinks},
        client::FileImportOutcome,
    };

    fn loaded(id: Uuid, text: &str) -> FileImportOutcome {
        FileImportOutcome {
            request_id: id,
            result: Ok(ImportedLinks {
                text: text.into(),
                files: 1,
            }),
        }
    }

    #[test]
    fn importing_appends_by_default_and_replace_is_an_explicit_request() {
        let original = "https://example.test/original?x=%2B&y=2\r\n";
        let incoming = "https://example.test/new?a=1&b=%20";
        let mut state = ImportCapture::default();
        let id = Uuid::new_v4();
        assert!(state.begin(id, original.into(), ImportMode::default()));
        let result = state
            .resolve(loaded(id, incoming), original)
            .unwrap()
            .ok()
            .unwrap();
        assert!(result.text.starts_with(original));
        assert!(result.text.ends_with(incoming));
        assert_eq!(result.files, 1);
        assert!(!state.is_pending());
        let replace = Uuid::new_v4();
        state.begin(replace, original.into(), ImportMode::Replace);
        assert_eq!(
            state
                .resolve(loaded(replace, incoming), original)
                .unwrap()
                .ok()
                .unwrap()
                .text,
            incoming
        );
    }

    #[test]
    fn cancel_and_wrong_request_never_apply_a_late_success_to_a_new_capture() {
        let mut state = ImportCapture::default();
        let old = Uuid::new_v4();
        let new = Uuid::new_v4();
        state.begin(old, "original".into(), ImportMode::Append);
        assert!(state.cancel(old));
        assert!(state.resolve(loaded(old, "old"), "original").is_none());
        state.begin(new, "new capture".into(), ImportMode::Append);
        assert!(!state.cancel(old));
        assert!(state.resolve(loaded(old, "old"), "new capture").is_none());
        assert!(state.is_pending());
        assert!(
            state
                .resolve(loaded(new, "new"), "new capture")
                .unwrap()
                .is_ok()
        );
    }

    #[test]
    fn errors_or_changed_capture_preserve_text_and_a_second_request_cannot_replace_the_first() {
        let mut state = ImportCapture::default();
        let id = Uuid::new_v4();
        state.begin(id, "original".into(), ImportMode::Replace);
        assert!(!state.begin(Uuid::new_v4(), "other".into(), ImportMode::Append));
        assert!(matches!(
            state.resolve(loaded(id, "file"), "edited meanwhile"),
            Some(Err(ImportIssue::CaptureChanged))
        ));
        state.begin(id, "original".into(), ImportMode::Replace);
        let error = BatchInputError {
            kind: BatchInputErrorKind::InvalidUtf8,
            file_index: Some(1),
        };
        assert!(matches!(
            state.resolve(
                FileImportOutcome {
                    request_id: id,
                    result: Err(error)
                },
                "original"
            ),
            Some(Err(ImportIssue::Input(_)))
        ));
        state.begin(id, "a".repeat(MAX_BATCH_TEXT_BYTES), ImportMode::Append);
        assert!(matches!(
            state.resolve(
                loaded(id, "https://example.test/new"),
                &"a".repeat(MAX_BATCH_TEXT_BYTES)
            ),
            Some(Err(ImportIssue::Input(_)))
        ));
    }
}
