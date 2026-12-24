//! Bounded queries over all retained jobs, independent of the hot control view.
use crate::{Job, JobState, Problem, Uuid};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_JOB_PAGE: u16 = 32;
pub const MAX_JOB_SEARCH_BYTES: usize = 256;
pub const MAX_HOT_JOBS: usize = 128;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogEpochs {
    pub membership: u64,
    pub states: u64,
    pub names: u64,
    pub queues: u64,
}
impl CatalogEpochs {
    pub fn revision_for(&self, query: &JobQuery) -> JobRevision {
        JobRevision {
            membership: self.membership,
            states: (!matches!(query.filter, JobFilter::All)).then_some(self.states),
            names: (!query.search.is_empty()).then_some(self.names),
            queues: query.queue_id.map(|_| self.queues),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogStatus {
    pub total: u64,
    pub resident: u16,
    pub active: u16,
    pub recovering: bool,
    pub recovery_pending: u64,
    pub epochs: CatalogEpochs,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "state", rename_all = "snake_case")]
pub enum JobFilter {
    #[default]
    All,
    State(JobState),
}
impl JobFilter {
    pub fn matches(&self, state: &JobState) -> bool {
        match self {
            Self::All => true,
            Self::State(expected) => expected == state,
        }
    }
    pub fn label(&self, english: bool) -> &'static str {
        match self {
            Self::All if english => "All",
            Self::All => "Todos",
            Self::State(state) => state.label(english),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PageDirection {
    Older,
    Newer,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobRevision {
    pub membership: u64,
    pub states: Option<u64>,
    pub names: Option<u64>,
    pub queues: Option<u64>,
}
impl JobRevision {
    pub fn matches_scope(&self, query: &JobQuery) -> bool {
        self.states.is_some() == !matches!(query.filter, JobFilter::All)
            && self.names.is_some() != query.search.is_empty()
            && self.queues.is_some() == query.queue_id.is_some()
            && [Some(self.membership), self.states, self.names, self.queues]
                .into_iter()
                .flatten()
                .all(|value| value <= i64::MAX as u64)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobCursor {
    pub revision: JobRevision,
    pub query_fingerprint: String,
    pub edge_ordinal: u64,
    pub direction: PageDirection,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobQuery {
    pub filter: JobFilter,
    pub search: String,
    pub queue_id: Option<Uuid>,
    pub limit: u16,
    pub cursor: Option<JobCursor>,
}
impl Default for JobQuery {
    fn default() -> Self {
        Self {
            filter: JobFilter::All,
            search: String::new(),
            queue_id: None,
            limit: MAX_JOB_PAGE,
            cursor: None,
        }
    }
}
impl std::fmt::Debug for JobQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobQuery")
            .field("filter", &self.filter)
            .field("search", &"<redacted>")
            .field("queue_id", &self.queue_id)
            .field("limit", &self.limit)
            .field("cursor", &self.cursor)
            .finish()
    }
}
impl JobQuery {
    pub fn fingerprint(&self) -> String {
        let encoded = serde_json::to_vec(&(
            "job-query-v1",
            &self.filter,
            &self.search,
            self.queue_id,
            self.limit,
        ))
        .expect("bounded query fields serialize");
        Sha256::digest(encoded)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
    pub fn validate(&self) -> Result<(), Problem> {
        if !(1..=MAX_JOB_PAGE).contains(&self.limit)
            || self.search.len() > MAX_JOB_SEARCH_BYTES
            || self.search.chars().any(char::is_control)
            || self.cursor.as_ref().is_some_and(|cursor| {
                cursor.edge_ordinal == 0
                    || cursor.edge_ordinal > i64::MAX as u64
                    || cursor.query_fingerprint != self.fingerprint()
                    || !cursor.revision.matches_scope(self)
            })
        {
            return Err(Problem::new(
                "invalid_job_query",
                "La consulta de Descargas no es válida",
                "Usa búsqueda literal de nombre/UUID sin controles y hasta256 bytes; páginas de1–32. Vuelve a la primera página al cambiar el alcance",
            ));
        }
        Ok(())
    }
    pub fn matches_job(&self, job: &Job) -> bool {
        let search = self.search.to_lowercase();
        self.filter.matches(&job.state)
            && self.queue_id.is_none_or(|id| job.placement.queue_id == id)
            && (search.is_empty()
                || job.name.to_lowercase().contains(&search)
                || job.id.to_string().contains(&search))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct JobEntry {
    pub job: Job,
    pub ordinal: u64,
    /// Read/event sequence orders checkpoints, including legitimate adoption resets.
    pub observed_cursor: u64,
}
impl std::fmt::Debug for JobEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobEntry")
            .field("id", &self.job.id)
            .field("revision", &self.job.revision)
            .field("state", &self.job.state)
            .field("ordinal", &self.ordinal)
            .finish()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobPage {
    pub request_id: Uuid,
    /// Durable event high-water captured in the same read transaction as rows.
    pub event_cursor: u64,
    pub query: JobQuery,
    pub revision: JobRevision,
    pub total: u64,
    pub entries: Vec<JobEntry>,
    pub older: Option<JobCursor>,
    pub newer: Option<JobCursor>,
}
impl JobPage {
    pub fn matches(&self, request_id: Uuid, query: &JobQuery) -> bool {
        if self.request_id != request_id
            || self.query != *query
            || query.validate().is_err()
            || !self.revision.matches_scope(query)
            || self.entries.len() > usize::from(query.limit)
            || self.total < self.entries.len() as u64
            || query
                .cursor
                .as_ref()
                .is_some_and(|cursor| cursor.revision != self.revision)
        {
            return false;
        }
        let mut ids = std::collections::HashSet::new();
        let mut previous = u64::MAX;
        for entry in &self.entries {
            if entry.ordinal == 0
                || entry.ordinal > i64::MAX as u64
                || entry.ordinal >= previous
                || entry.observed_cursor != self.event_cursor
                || entry.job.revision == 0
                || !ids.insert(entry.job.id)
                || !query.matches_job(&entry.job)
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisions_follow_only_query_membership_and_selected_filters() {
        let epochs = CatalogEpochs {
            membership: 1,
            states: 2,
            names: 3,
            queues: 4,
        };
        let mut query = JobQuery::default();
        assert_eq!(
            epochs.revision_for(&query),
            JobRevision {
                membership: 1,
                ..Default::default()
            }
        );
        query.search = "ñ".into();
        query.filter = JobFilter::State(JobState::Held);
        query.queue_id = Some(Uuid::nil());
        assert_eq!(
            epochs.revision_for(&query),
            JobRevision {
                membership: 1,
                states: Some(2),
                names: Some(3),
                queues: Some(4)
            }
        );
    }
    #[test]
    fn cursors_bind_scope_direction_edge_and_checked_epoch_values() {
        let mut query = JobQuery::default();
        query.cursor = Some(JobCursor {
            revision: CatalogEpochs::default().revision_for(&query),
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 1,
            direction: PageDirection::Older,
        });
        query.validate().unwrap();
        query.search = "changed".into();
        assert!(query.validate().is_err());
        query.search.clear();
        query.cursor.as_mut().unwrap().edge_ordinal = u64::MAX;
        assert!(query.validate().is_err());
        query.cursor = None;
        query.limit = 33;
        assert!(query.validate().is_err());
        query.limit = 32;
        query.search = "private name".into();
        assert!(!format!("{query:?}").contains("private name"));
    }
}
