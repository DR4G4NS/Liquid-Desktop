//! Bounded history, retirement receipts and explicit local artifact actions.
//! A historical publication never proves the current file's contents.
use crate::{
    Job, JobState, Problem, Uuid, catalog::PageDirection, file_identity::LocalFileIdentity,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub const MAX_LIBRARY_PAGE: u16 = 32;
pub const MAX_LIBRARY_SEARCH_BYTES: usize = 256;
/// Separate ceilings for durable job anchors and accepted request keys.
/// Retirement preserves both; byte quotas may reject acceptance earlier.
pub const MAX_JOB_IDENTITIES: usize = 32_768;

/// Formats the recorded history timestamp in UTC, without inventing a date for
/// imported rows or making a local-time/locale claim before Fluent integration.
pub fn format_recorded_at_utc(milliseconds: u64) -> Option<String> {
    let date =
        time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(milliseconds) * 1_000_000)
            .ok()?;
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        date.year(),
        date.month() as u8,
        date.day(),
        date.hour(),
        date.minute(),
        date.second()
    ))
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LibraryFilter {
    #[default]
    Completed,
    History,
}
pub fn is_history(state: &JobState) -> bool {
    matches!(
        state,
        JobState::Completed | JobState::Cancelled | JobState::Failed | JobState::Interrupted
    )
}
pub fn is_retirable(state: &JobState) -> bool {
    matches!(state, JobState::Completed | JobState::Cancelled)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryCursor {
    pub revision: u64,
    pub query_fingerprint: String,
    pub edge_ordinal: u64,
    pub direction: PageDirection,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryQuery {
    pub filter: LibraryFilter,
    pub search: String,
    pub limit: u16,
    pub cursor: Option<LibraryCursor>,
}
impl Default for LibraryQuery {
    fn default() -> Self {
        Self {
            filter: LibraryFilter::Completed,
            search: String::new(),
            limit: MAX_LIBRARY_PAGE,
            cursor: None,
        }
    }
}
impl std::fmt::Debug for LibraryQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryQuery")
            .field("filter", &self.filter)
            .field("search", &"<redacted>")
            .field("limit", &self.limit)
            .field("cursor", &self.cursor)
            .finish()
    }
}
impl LibraryQuery {
    pub fn fingerprint(&self) -> String {
        let serialized =
            serde_json::to_vec(&("library-query-v2", self.filter, &self.search, self.limit))
                .expect("bounded query fields serialize");
        Sha256::digest(serialized)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
    pub fn validate(&self) -> Result<(), Problem> {
        if !(1..=MAX_LIBRARY_PAGE).contains(&self.limit)
            || self.search.len() > MAX_LIBRARY_SEARCH_BYTES
            || self.search.chars().any(char::is_control)
            || self.cursor.as_ref().is_some_and(|cursor| {
                cursor.edge_ordinal == 0
                    || cursor.edge_ordinal > i64::MAX as u64
                    || cursor.revision > i64::MAX as u64
                    || cursor.query_fingerprint != self.fingerprint()
            })
        {
            return Err(Problem::new(
                "invalid_library_query",
                "La consulta de Biblioteca no es válida",
                "Usa hasta256 bytes de búsqueda sin controles y páginas de1–32; vuelve a la primera página al cambiar el filtro",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub job: Job,
    /// Durable history order; legacy entries do not acquire invented dates.
    pub ordinal: u64,
    pub recorded_at: Option<u64>,
    /// Historical identity/length are available. Presence is checked on action.
    pub can_open: bool,
    pub can_retire: bool,
}
impl std::fmt::Debug for LibraryEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryEntry")
            .field("id", &self.job.id)
            .field("revision", &self.job.revision)
            .field("state", &self.job.state)
            .field("ordinal", &self.ordinal)
            .field("can_open", &self.can_open)
            .field("can_retire", &self.can_retire)
            .finish()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryPage {
    pub request_id: Uuid,
    pub query: LibraryQuery,
    pub revision: u64,
    pub total: u64,
    pub entries: Vec<LibraryEntry>,
    /// Matching rows before the first returned entry, in the same read transaction.
    pub offset: u64,
    pub older: Option<LibraryCursor>,
    pub newer: Option<LibraryCursor>,
    /// Exact UUID lookup only: a technical receipt, never a historical Job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired_record: Option<RetiredRecord>,
}
impl LibraryPage {
    pub fn matches(&self, request_id: Uuid, query: &LibraryQuery) -> bool {
        let Some(end) = self.offset.checked_add(self.entries.len() as u64) else {
            return false;
        };
        if self.request_id != request_id
            || self.query != *query
            || query.validate().is_err()
            || self.revision > i64::MAX as u64
            || self.total > i64::MAX as u64
            || self.entries.len() > usize::from(query.limit)
            || end > self.total
            || query
                .cursor
                .as_ref()
                .is_some_and(|cursor| cursor.revision != self.revision)
        {
            return false;
        }
        if let Some(receipt) = &self.retired_record {
            return query.cursor.is_none()
                && Uuid::parse_str(query.search.trim()).ok() == Some(receipt.id)
                && receipt.matches(receipt.id, receipt.previous_revision)
                && self.entries.is_empty()
                && self.total == 0
                && self.offset == 0
                && self.older.is_none()
                && self.newer.is_none();
        }
        if self.entries.is_empty() {
            return query.cursor.is_none()
                && self.total == 0
                && self.offset == 0
                && self.older.is_none()
                && self.newer.is_none();
        }
        if (query.cursor.is_none() && self.offset != 0)
            || self.older.is_some() != (end < self.total)
            || self.newer.is_some() != (self.offset > 0)
        {
            return false;
        }
        let mut ids = std::collections::HashSet::new();
        let mut previous = u64::MAX;
        for entry in &self.entries {
            if entry.ordinal == 0
                || entry.ordinal > i64::MAX as u64
                || entry.ordinal >= previous
                || !ids.insert(entry.job.id)
                || !is_history(&entry.job.state)
                || (query.filter == LibraryFilter::Completed
                    && entry.job.state != JobState::Completed)
                || (entry.can_retire && !is_retirable(&entry.job.state))
                || (entry.can_open && entry.job.state != JobState::Completed)
                || query
                    .cursor
                    .as_ref()
                    .is_some_and(|cursor| match cursor.direction {
                        PageDirection::Older => entry.ordinal >= cursor.edge_ordinal,
                        PageDirection::Newer => entry.ordinal <= cursor.edge_ordinal,
                    })
            {
                return false;
            }
            previous = entry.ordinal;
        }
        for (cursor, direction, entry) in [
            (&self.older, PageDirection::Older, self.entries.last()),
            (&self.newer, PageDirection::Newer, self.entries.first()),
        ] {
            if cursor.as_ref().is_some_and(|cursor| {
                cursor.revision != self.revision
                    || cursor.query_fingerprint != query.fingerprint()
                    || cursor.direction != direction
                    || entry.is_none_or(|entry| entry.ordinal != cursor.edge_ordinal)
            }) {
                return false;
            }
        }
        true
    }
}

/// A retained operation result, not an executable Job or an artifact record.
/// Contains no URL, path, name, hash of file contents or queue association.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RetiredRecord {
    pub id: Uuid,
    pub previous_revision: u64,
    pub revision: u64,
    pub sequence: u64,
}
impl RetiredRecord {
    pub fn matches(&self, id: Uuid, previous_revision: u64) -> bool {
        self.id == id
            && self.previous_revision == previous_revision
            && previous_revision.checked_add(1) == Some(self.revision)
            && self.sequence > 0
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtifactTarget {
    pub id: Uuid,
    pub revision: u64,
    pub destination: PathBuf,
    pub published: bool,
    pub identity: Option<LocalFileIdentity>,
    pub length: Option<u64>,
}
impl std::fmt::Debug for ArtifactTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtifactTarget")
            .field("id", &self.id)
            .field("revision", &self.revision)
            .field("destination", &"<redacted>")
            .field("published", &self.published)
            .field("length", &self.length)
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FileAction {
    OpenFile,
    RevealFile,
    OpenDirectory,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FileActionMode {
    Probe,
    Dispatch,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FileActionStatus {
    Validated,
    Submitted,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileActionResult {
    pub request_id: Uuid,
    pub id: Uuid,
    pub revision: u64,
    pub action: FileAction,
    pub mode: FileActionMode,
    pub status: FileActionStatus,
    pub identity_checked: bool,
    pub content_verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddAcceptance {
    Job(Uuid),
    Retired(RetiredRecord),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_lookup_requires_exact_uuid_and_cannot_masquerade_as_a_page() {
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 6,
            revision: 7,
            sequence: 29,
        };
        let query = LibraryQuery {
            search: receipt.id.to_string(),
            ..LibraryQuery::default()
        };
        let request_id = Uuid::new_v4();
        let mut page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 9,
            total: 0,
            entries: vec![],
            offset: 0,
            older: None,
            newer: None,
            retired_record: Some(receipt),
        };
        assert!(page.matches(request_id, &query));
        page.total = 1;
        assert!(!page.matches(request_id, &query));
        page.total = 0;
        page.retired_record.as_mut().unwrap().revision += 1;
        assert!(!page.matches(request_id, &query));
        page.retired_record.as_mut().unwrap().revision -= 1;
        let mut other = query.clone();
        other.search = Uuid::new_v4().to_string();
        page.query = other.clone();
        assert!(!page.matches(request_id, &other));
        other.search.truncate(8);
        page.query = other.clone();
        assert!(!page.matches(request_id, &other));
        page.query = query.clone();
        page.query.cursor = Some(LibraryCursor {
            revision: 9,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 12,
            direction: PageDirection::Older,
        });
        assert!(!page.matches(request_id, &page.query));
    }
    #[test]
    fn utc_history_dates_preserve_units_and_leap_day_without_overflow() {
        assert_eq!(
            format_recorded_at_utc(0).as_deref(),
            Some("1970-01-01 00:00:00 UTC")
        );
        assert_eq!(
            format_recorded_at_utc(1_709_164_799_999).as_deref(),
            Some("2024-02-28 23:59:59 UTC")
        );
        assert_eq!(
            format_recorded_at_utc(1_709_164_800_000).as_deref(),
            Some("2024-02-29 00:00:00 UTC")
        );
        assert!(format_recorded_at_utc(u64::MAX).is_none());
    }
    #[test]
    fn cursors_bind_filter_search_and_page_size_and_queries_redact_debug() {
        let mut query = LibraryQuery::default();
        query.search = "private name".into();
        query.cursor = Some(LibraryCursor {
            revision: 4,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 90,
            direction: PageDirection::Older,
        });
        query.validate().unwrap();
        assert!(!format!("{query:?}").contains("private name"));
        for changed in [
            LibraryQuery {
                filter: LibraryFilter::History,
                ..query.clone()
            },
            LibraryQuery {
                search: "other".into(),
                ..query.clone()
            },
            LibraryQuery {
                limit: 16,
                ..query.clone()
            },
        ] {
            assert!(changed.validate().is_err());
        }
        query.cursor = None;
        query.limit = 33;
        assert!(query.validate().is_err());
        query.limit = 32;
        query.search = "x".repeat(257);
        assert!(query.validate().is_err());
        query.search = "bad\nquery".into();
        assert!(query.validate().is_err());
    }
    #[test]
    fn retirement_and_history_are_not_equivalent_to_recoverable_states() {
        for state in [JobState::Failed, JobState::Interrupted] {
            assert!(is_history(&state));
            assert!(!is_retirable(&state));
        }
        assert!(is_retirable(&JobState::Completed));
        assert!(is_retirable(&JobState::Cancelled));
        assert!(!is_history(&JobState::Paused));
        let id = Uuid::new_v4();
        let receipt = RetiredRecord {
            id,
            previous_revision: 8,
            revision: 9,
            sequence: 27,
        };
        assert!(receipt.matches(id, 8));
        assert!(!receipt.matches(id, 9));
        assert!(!receipt.matches(Uuid::new_v4(), 8));
        assert!(
            !RetiredRecord {
                previous_revision: u64::MAX,
                revision: 0,
                ..receipt
            }
            .matches(id, u64::MAX)
        );
    }
}
