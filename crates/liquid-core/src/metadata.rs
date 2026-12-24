//! Individual metadata bounds. These are not a global byte quota or a durable
//! resource reservation. Private identity is never shortened to fit a limit.
use crate::store::StoredJob;
use liquid_protocol::{Job, Problem, storage::*};
use serde::Serialize;
use std::io::{self, Write};

pub const ABBREVIATION_MARKER: &str = " [abbreviated]";
/// Current configuration catalogs have at most32 live entries. Their complete
/// bootstrap is bounded separately from a32-job/event private page; this is
/// an eligibility bound, not measured RSS or permission to raise capacity.
pub const MAX_CONFIG_CATALOG_BYTES: usize = 32 * MAX_LEGACY_RECORD_BYTES;

pub(crate) fn limit_error() -> Problem {
    liquid_protocol::storage::metadata_limit()
}

struct BoundedWriter {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}
impl Write for BoundedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(required) = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .filter(|len| *len <= self.limit)
        else {
            self.exceeded = true;
            return Err(io::Error::other("metadata_limit"));
        };
        if required > self.bytes.capacity() {
            let target = required
                .max(self.bytes.capacity().saturating_mul(2))
                .max(4096)
                .min(self.limit);
            self.bytes
                .try_reserve_exact(target - self.bytes.len())
                .map_err(io::Error::other)?;
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn encode_json_bounded<T: Serialize + ?Sized>(
    value: &T,
    limit: usize,
) -> Result<Vec<u8>, Problem> {
    let mut writer = BoundedWriter {
        bytes: Vec::new(),
        limit,
        exceeded: false,
    };
    let result = serde_json::to_writer(&mut writer, value);
    if writer.exceeded {
        return Err(limit_error());
    }
    result.map_err(|_| {
        Problem::new(
            "metadata_encoding",
            "No se pudo serializar la metadata",
            "Conserva el registro y revisa que sus campos sean representables",
        )
    })?;
    Ok(writer.bytes)
}

pub fn encode_new_record(record: &StoredJob) -> Result<Vec<u8>, Problem> {
    encode_json_bounded(record, MAX_JOB_JSON_BYTES)
}
pub fn encode_updated_record(
    record: &StoredJob,
    normal_limit: u64,
    old_raw_len: u64,
) -> Result<Vec<u8>, Problem> {
    // Limits belong to the durable row. A previous protected stop may only be
    // replayed or reduced by an ordinary update; it never grants another16KiB.
    let old = checked_legacy_len(old_raw_len)?;
    let normal = checked_legacy_len(normal_limit)?;
    encode_json_bounded(record, normal.max(old))
}
pub fn encode_quiescent_record(record: &StoredJob, stop_limit: u64) -> Result<Vec<u8>, Problem> {
    encode_json_bounded(record, checked_legacy_len(stop_limit)?)
}
pub fn check_execution_base(record: &StoredJob) -> Result<(), Problem> {
    encode_json_bounded(record, MAX_EXECUTION_BASE_JSON_BYTES).map(|_| ())
}

pub(crate) fn checked_legacy_len(bytes: u64) -> Result<usize, Problem> {
    let bytes = usize::try_from(bytes).map_err(|_| limit_error())?;
    if bytes > MAX_LEGACY_RECORD_BYTES {
        return Err(limit_error());
    }
    Ok(bytes)
}

/// Page readers stop BEFORE decoding the next row. Non-paged operations must
/// turn false into a complete error rather than return an incomplete prefix.
pub(crate) fn take_private_bytes(used: &mut usize, bytes: u64) -> Result<bool, Problem> {
    let bytes = checked_legacy_len(bytes)?;
    let next = used.checked_add(bytes).ok_or_else(limit_error)?;
    if next > MAX_PRIVATE_PAGE_BYTES {
        return Ok(false);
    }
    *used = next;
    Ok(true)
}

fn abbreviated(value: &str, limit: usize) -> String {
    if value.len() <= limit {
        return value.to_owned();
    }
    let mut edge = limit.saturating_sub(ABBREVIATION_MARKER.len());
    while !value.is_char_boundary(edge) {
        edge -= 1;
    }
    let mut output = value[..edge].to_owned();
    output.push_str(ABBREVIATION_MARKER);
    output
}

pub fn project_job(job: &Job) -> Result<Job, Problem> {
    let mut projected = job.clone();
    if let Some(problem) = &mut projected.problem {
        project_problem(problem);
    }
    projected.metrics.reason = abbreviated(&projected.metrics.reason, MAX_METRIC_REASON_BYTES);
    encode_json_bounded(&projected, MAX_PUBLIC_JOB_BYTES)?;
    Ok(projected)
}

pub fn project_problem(problem: &mut Problem) {
    let changed = problem.code.len() > MAX_DIAGNOSTIC_CODE_BYTES
        || problem.message.len() > MAX_DIAGNOSTIC_TEXT_BYTES
        || problem.action.len() > MAX_DIAGNOSTIC_TEXT_BYTES;
    problem.code = abbreviated(&problem.code, MAX_DIAGNOSTIC_CODE_BYTES);
    problem.message = abbreviated(&problem.message, MAX_DIAGNOSTIC_TEXT_BYTES);
    problem.action = abbreviated(&problem.action, MAX_DIAGNOSTIC_TEXT_BYTES);
    problem.abbreviated |= changed;
}

#[cfg(test)]
#[path = "../tests/support/metadata_limits.rs"]
mod tests;
