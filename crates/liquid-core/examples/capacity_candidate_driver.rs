//! Preparation only: install as an explicitly registered bench-fixtures example.
//! Creates real Held jobs via IPC19; no SQL, transfer, daemon startup or retries.
use clap::Parser;
use liquid_protocol::{
    Command, Job, JobState, PROTOCOL_VERSION, Reply, Snapshot, StartMode, TransferMode,
    TransferPolicy, Uuid,
    catalog::{JobPage, JobQuery, JobRevision, MAX_JOB_PAGE},
    client::Client,
    storage::{MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS},
    transport::profile_dir,
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

const APPROVED_DATA: &str = r"E:\Liquid-capacity-20261031-1819-01a18dba\candidate-data";
const MAX_RECORDS: u16 = 16_384;
const MAX_CALLS: u32 = 17_000;
const MAX_OUTPUT: usize = 32 * 1024 * 1024;
const MAX_LINE: usize = 256 * 1024;
const FOOTER_RESERVE: usize = 16 * 1024;
const BUFFER: usize = 64 * 1024;
const LEDGER_RECORD: u64 = 32;
type Result<T> = std::result::Result<T, DriverError>;

#[derive(Debug, thiserror::Error)]
enum DriverError {
    #[error("{0}")]
    Guard(&'static str),
    #[error("driver_deadline_exceeded")]
    Deadline,
    #[error("driver_cancelled")]
    Cancelled,
    #[error("signal_registration_failed")]
    Signal,
    #[error("rpc_transport_error")]
    Transport,
    #[error("daemon_rejected:{code}")]
    Rejected { code: String },
    #[error("io:{stage}")]
    Io {
        stage: &'static str,
        #[source]
        source: io::Error,
    },
    #[error("json_serialization_failed")]
    Json(#[from] serde_json::Error),
}
fn io_at(stage: &'static str, source: io::Error) -> DriverError {
    DriverError::Io { stage, source }
}
fn require(value: bool, code: &'static str) -> Result<()> {
    if value {
        Ok(())
    } else {
        Err(DriverError::Guard(code))
    }
}
fn hex_digest(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn rejected(problem: liquid_protocol::Problem) -> DriverError {
    let code = if problem.code.len() <= 64
        && problem
            .code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        problem.code
    } else {
        "invalid_public_problem_code".into()
    };
    // Do not copy potentially private messages, paths, tokens or URL queries.
    DriverError::Rejected { code }
}

#[derive(Parser)]
#[command(about = "Opt-in real IPC19 Held catalogue preparation; not a speed benchmark")]
struct Args {
    #[arg(long, required = true)]
    ack_isolated: bool,
    #[arg(long)]
    profile: String,
    /// CreateNew NDJSON within this run's explicit LIQUID_DATA_DIR.
    #[arg(long)]
    output: PathBuf,
    /// A new, absent direct child of an existing run-owned directory.
    #[arg(long)]
    output_dir: PathBuf,
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=16384))]
    records: u16,
    #[arg(long, default_value_t = 1200, value_parser = clap::value_parser!(u16).range(1..=3600))]
    deadline_seconds: u16,
    /// Explicitly set only metadata_bytes to1GiB; preserve observed other quotas.
    #[arg(long)]
    metadata_quota_1gib: bool,
}
struct Paths {
    data: PathBuf,
    output: PathBuf,
    destination: PathBuf,
    ledger: PathBuf,
}
fn clean_absolute(path: &Path) -> Result<()> {
    require(path.is_absolute(), "absolute_path_required")?;
    require(
        path.components().count() <= 24
            && !path
                .components()
                .any(|p| matches!(p, Component::ParentDir | Component::CurDir)),
        "unclean_or_deep_path",
    )
}
fn existing_directory(path: &Path) -> Result<PathBuf> {
    clean_absolute(path)?;
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component);
        if matches!(component, Component::Prefix(_)) {
            continue;
        }
        let metadata = fs::symlink_metadata(&current).map_err(|e| io_at("inspect_directory", e))?;
        require(
            metadata.is_dir() && !metadata.file_type().is_symlink(),
            "directory_link_or_wrong_type",
        )?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            require(
                metadata.file_attributes() & 0x400 == 0,
                "directory_reparse_point",
            )?;
        }
    }
    fs::canonicalize(path).map_err(|e| io_at("canonicalize_directory", e))
}
fn absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_at("inspect_absent_path", e)),
        Ok(_) => Err(DriverError::Guard("new_path_already_exists")),
    }
}
fn new_path(path: &Path, data: &Path) -> Result<PathBuf> {
    clean_absolute(path)?;
    let parent = existing_directory(
        path.parent()
            .ok_or(DriverError::Guard("path_parent_required"))?,
    )?;
    require(parent.starts_with(data), "path_outside_owned_run")?;
    let result = parent.join(
        path.file_name()
            .ok_or(DriverError::Guard("path_filename_required"))?,
    );
    absent(&result)?;
    Ok(result)
}
fn paths(args: &Args) -> Result<Paths> {
    require(cfg!(windows), "only_verified_windows_path_is_enabled")?;
    require(args.ack_isolated, "isolated_ack_required")?;
    require(
        PROTOCOL_VERSION == 19 && MAX_RETAINED_JOBS == 16_384 && MAX_JOB_IDENTITIES == 32_768,
        "build_quantity_policy_mismatch",
    )?;
    let approved = existing_directory(Path::new(APPROVED_DATA))?;
    let explicit = PathBuf::from(
        std::env::var_os("LIQUID_DATA_DIR")
            .ok_or(DriverError::Guard("explicit_data_dir_required"))?,
    );
    let data = existing_directory(&explicit)?;
    require(
        data.starts_with(&approved) && data != approved,
        "fresh_run_below_approved_candidate_data_required",
    )?;
    require(
        data.components().count() <= approved.components().count() + 4,
        "owned_run_nesting_exceeded",
    )?;
    let profile =
        existing_directory(&profile_dir(&args.profile).map_err(|e| io_at("validate_profile", e))?)?;
    require(
        profile == data.join("profiles").join(&args.profile),
        "daemon_profile_outside_exact_run",
    )?;
    let output = new_path(&args.output, &data)?;
    let destination = new_path(&args.output_dir, &data)?;
    let ledger = new_path(&output.with_extension("ids.bin"), &data)?;
    require(
        output != ledger && destination != output && destination != ledger,
        "output_paths_overlap",
    )?;
    Ok(Paths {
        data,
        output,
        destination,
        ledger,
    })
}

struct Output {
    writer: BufWriter<File>,
    digest: Sha256,
    bytes: usize,
    lines: u32,
}
impl Output {
    fn new(path: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| io_at("create_ndjson", e))?;
        Ok(Self {
            writer: BufWriter::with_capacity(BUFFER, file),
            digest: Sha256::new(),
            bytes: 0,
            lines: 0,
        })
    }
    fn line(&mut self, value: &Value, footer: bool) -> Result<()> {
        let bytes = serde_json::to_vec(value)?;
        let limit = if footer {
            MAX_OUTPUT
        } else {
            MAX_OUTPUT - FOOTER_RESERVE
        };
        require(
            bytes.len() <= MAX_LINE
                && self.bytes.saturating_add(bytes.len()).saturating_add(1) <= limit,
            "ndjson_budget_exceeded",
        )?;
        self.writer
            .write_all(&bytes)
            .and_then(|()| self.writer.write_all(b"\n"))
            .map_err(|e| io_at("write_ndjson", e))?;
        self.digest.update(&bytes);
        self.digest.update(b"\n");
        self.bytes += bytes.len() + 1;
        self.lines += 1;
        Ok(())
    }
    fn flush(&mut self) -> Result<()> {
        self.writer.flush().map_err(|e| io_at("flush_ndjson", e))
    }
    fn finish(&mut self, footer: &mut Value) -> Result<()> {
        footer["preceding_ndjson_sha256"] = json!(hex_digest(&self.digest.clone().finalize()));
        footer["preceding_ndjson_bytes"] = json!(self.bytes);
        footer["preceding_ndjson_lines"] = json!(self.lines);
        self.line(footer, true)?;
        self.flush()?;
        self.writer
            .get_ref()
            .sync_all()
            .map_err(|e| io_at("sync_ndjson", e))
    }
}
struct Ledger {
    writer: BufWriter<File>,
    path: PathBuf,
    digest: Sha256,
    entries: u16,
}
#[derive(Serialize)]
struct LedgerProof {
    entries: u16,
    bytes: u64,
    sha256: String,
}
impl Ledger {
    fn new(path: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| io_at("create_id_ledger", e))?;
        Ok(Self {
            writer: BufWriter::with_capacity(BUFFER, file),
            path: path.to_owned(),
            digest: Sha256::new(),
            entries: 0,
        })
    }
    fn append(&mut self, id: Uuid, key: Uuid) -> Result<()> {
        require(self.entries < MAX_RECORDS, "id_ledger_bound_exceeded")?;
        let mut row = [0_u8; LEDGER_RECORD as usize];
        row[..16].copy_from_slice(id.as_bytes());
        row[16..].copy_from_slice(key.as_bytes());
        self.writer
            .write_all(&row)
            .map_err(|e| io_at("write_id_ledger", e))?;
        self.digest.update(row);
        self.entries += 1;
        Ok(())
    }
    fn seal(&mut self) -> Result<LedgerProof> {
        self.writer
            .flush()
            .map_err(|e| io_at("flush_id_ledger", e))?;
        self.writer
            .get_ref()
            .sync_all()
            .map_err(|e| io_at("sync_id_ledger", e))?;
        let file = File::open(&self.path).map_err(|e| io_at("read_id_ledger", e))?;
        let length = file
            .metadata()
            .map_err(|e| io_at("id_ledger_metadata", e))?
            .len();
        require(
            length == u64::from(self.entries) * LEDGER_RECORD,
            "id_ledger_length_mismatch",
        )?;
        let mut reader = BufReader::with_capacity(BUFFER, file);
        let mut bytes = [0_u8; BUFFER];
        let mut digest = Sha256::new();
        loop {
            let count = reader
                .read(&mut bytes)
                .map_err(|e| io_at("hash_id_ledger", e))?;
            if count == 0 {
                break;
            }
            digest.update(&bytes[..count]);
        }
        let observed = hex_digest(&digest.finalize());
        require(
            observed == hex_digest(&self.digest.clone().finalize()),
            "id_ledger_hash_mismatch",
        )?;
        Ok(LedgerProof {
            entries: self.entries,
            bytes: length,
            sha256: observed,
        })
    }
}
struct Budget {
    deadline: Instant,
    calls: u32,
}
impl Budget {
    async fn call(&mut self, client: &Client, command: Command) -> Result<Reply> {
        require(self.calls < MAX_CALLS, "rpc_count_exceeded")?;
        let remaining = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or(DriverError::Deadline)?;
        self.calls += 1;
        let reply = tokio::time::timeout(remaining, client.call(command))
            .await
            .map_err(|_| DriverError::Deadline)?
            .map_err(|_| DriverError::Transport)?;
        match reply {
            Reply::Error(problem) => Err(rejected(problem)),
            reply => Ok(reply),
        }
    }
}
#[derive(Serialize)]
struct Intention {
    index: u16,
    idempotency_key: Uuid,
    filename: String,
}
#[derive(Default, Serialize)]
struct State {
    accepted: u16,
    verified: u16,
    pages: u16,
    last_accepted_id: Option<Uuid>,
    /// Last intention can have committed if cancellation/transport loses its reply.
    /// It is never retried automatically and is not included in accepted count.
    unresolved_intention: Option<Intention>,
}
fn validate_policy(snapshot: &Snapshot) -> Result<()> {
    require(
        snapshot.metadata_limits.retained_jobs == 16_384
            && snapshot.metadata_limits.job_anchors == 32_768
            && snapshot.metadata_limits.accepted_requests == 32_768,
        "advertised_quantity_policy_mismatch",
    )?;
    snapshot.metadata_limits.validate().map_err(rejected)?;
    snapshot.storage.validate().map_err(rejected)?;
    snapshot
        .storage_budget
        .validate(&snapshot.storage)
        .map_err(rejected)
}
fn validate_empty(snapshot: &Snapshot) -> Result<()> {
    validate_policy(snapshot)?;
    require(
        snapshot.catalog.total == 0
            && snapshot.catalog.resident == 0
            && snapshot.catalog.active == 0
            && !snapshot.catalog.recovering
            && snapshot.catalog.recovery_pending == 0
            && snapshot.jobs.is_empty(),
        "prepare_requires_empty_cold_catalogue",
    )?;
    require(
        snapshot.storage.job_anchors == 0
            && snapshot.storage.accepted_requests == 0
            && snapshot.storage.retired_jobs == 0
            && snapshot.storage.ledger_blocks == 0
            && snapshot.storage.ledger_generations == 0
            && snapshot.storage.events == 0
            && snapshot.batches.is_empty(),
        "prepare_requires_unused_profile",
    )?;
    require(
        snapshot.storage_budget.active_reservations == 0
            && snapshot.storage_budget.pending_acceptances == 0
            && snapshot.storage_budget.legacy_transition_records == 0
            && snapshot.storage_budget.legacy_intent_reservations == 0
            && snapshot.storage_budget.reserved.values() == [0; 4],
        "prepare_requires_no_prior_reservations",
    )
}
async fn snapshot(client: &Client, budget: &mut Budget) -> Result<Snapshot> {
    match budget.call(client, Command::List).await? {
        Reply::Snapshot(value) => {
            validate_policy(&value)?;
            Ok(value)
        }
        _ => Err(DriverError::Guard("unexpected_snapshot_reply")),
    }
}
async fn page(client: &Client, budget: &mut Budget, query: &JobQuery) -> Result<JobPage> {
    query.validate().map_err(rejected)?;
    let request_id = Uuid::new_v4();
    match budget
        .call(
            client,
            Command::ListJobs {
                request_id,
                query: query.clone(),
            },
        )
        .await?
    {
        Reply::Jobs(value) if value.matches(request_id, query) => Ok(value),
        _ => Err(DriverError::Guard("unexpected_or_mismatched_job_page")),
    }
}
fn filename(index: u16) -> String {
    format!("candidate-{index:05}.bin")
}
fn validate_held(job: &Job, destination: &Path, index: u16) -> Result<()> {
    require(
        job.id != Uuid::nil()
            && job.state == JobState::Held
            && job.revision == 1
            && job.generation == 0
            && job.received == 0
            && job.durable_bytes == 0
            && job.metrics.active_streams == 0
            && !job.resumable
            && job.local_sha256.is_none()
            && job.expected_sha256.is_none()
            && job.total.is_none(),
        "held_job_not_initial_or_no_payload",
    )?;
    require(
        job.name == filename(index) && job.destination == destination.join(filename(index)),
        "held_destination_or_name_mismatch",
    )?;
    require(
        job.policy.mode == TransferMode::Sequential
            && job.policy.max_streams == 1
            && job.policy.bytes_per_second.is_none(),
        "held_policy_mismatch",
    )?;
    require(
        serde_json::to_vec(job)?.len() <= 16 * 1024,
        "public_job_dto_bound_exceeded",
    )
}

async fn run(
    args: &Args,
    paths: &Paths,
    output: &mut Output,
    ledger: &mut Ledger,
    budget: &mut Budget,
    state: &mut State,
) -> Result<()> {
    let client = Client::new(args.profile.clone())
        .map_err(|_| DriverError::Guard("invalid_client_profile"))?;
    // Deliberately call only: Root already owns the serving daemon process.
    let mut initial = snapshot(&client, budget).await?;
    validate_empty(&initial)?;
    let empty = page(&client, budget, &JobQuery::default()).await?;
    require(
        empty.total == 0
            && empty.entries.is_empty()
            && empty.older.is_none()
            && empty.newer.is_none(),
        "initial_retained_catalogue_not_empty",
    )?;
    output.line(&json!({"kind":"initial","protocol":PROTOCOL_VERSION,"records_requested":args.records,"metadata_limits":initial.metadata_limits,"storage":initial.storage,"storage_budget":initial.storage_budget,"catalog":initial.catalog,"metadata_quota_1gib_requested":args.metadata_quota_1gib,"semantics":"Real API dataset preparation; no transfer, SQL seed, daemon startup or speed claim"}), false)?;
    output.flush()?;
    if args.metadata_quota_1gib {
        let mut quotas = initial.storage_budget.quotas.clone();
        quotas.metadata_bytes = 1024 * 1024 * 1024;
        let revision = initial.storage_budget.revision;
        let reply = budget
            .call(
                &client,
                Command::SetStorageQuotas {
                    quotas: quotas.clone(),
                    expected_revision: revision,
                },
            )
            .await?;
        match reply {
            Reply::StorageQuotas {
                quotas: applied,
                revision: next,
            } if applied == quotas && revision.checked_add(1) == Some(next) => {}
            _ => return Err(DriverError::Guard("quota_ack_mismatch")),
        }
        initial = snapshot(&client, budget).await?;
        validate_empty(&initial)?;
        require(
            initial.storage_budget.quotas == quotas
                && initial.storage_budget.revision == revision + 1,
            "quota_snapshot_mismatch",
        )?;
        output.line(&json!({"kind":"quota_applied","storage_budget":initial.storage_budget,"scope":"Only metadata_bytes set to1GiB by explicit flag; other observed pools preserved"}), false)?;
    }
    fs::create_dir(&paths.destination)
        .map_err(|e| io_at("create_empty_destination_directory", e))?;
    require(
        existing_directory(&paths.destination)? == paths.destination,
        "destination_parent_changed",
    )?;
    for index in 0..args.records {
        require(
            existing_directory(&paths.destination)? == paths.destination,
            "destination_parent_changed",
        )?;
        let name = filename(index);
        let destination = paths.destination.join(&name);
        absent(&destination)?;
        let key = Uuid::new_v4();
        state.unresolved_intention = Some(Intention {
            index,
            idempotency_key: key,
            filename: name,
        });
        output.line(
            &json!({"kind":"intention","intention":state.unresolved_intention}),
            false,
        )?;
        // Make the key visible before dispatch; fsync is deferred to footer.
        output.flush()?;
        let started = Instant::now();
        let result = budget
            .call(
                &client,
                Command::Add {
                    start_mode: StartMode::Held,
                    policy: TransferPolicy {
                        mode: TransferMode::Sequential,
                        max_streams: 1,
                        bytes_per_second: None,
                    },
                    url: format!("https://example.invalid/candidate/{index}"),
                    destination,
                    idempotency_key: key,
                    expected_sha256: None,
                },
            )
            .await;
        let job = match result {
            Ok(Reply::Job(job)) => job,
            Ok(_) => return Err(DriverError::Guard("unexpected_add_reply")),
            Err(error @ DriverError::Rejected { .. }) => {
                state.unresolved_intention = None;
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        validate_held(&job, &paths.destination, index)?;
        state.accepted += 1;
        state.last_accepted_id = Some(job.id);
        state.unresolved_intention = None;
        ledger.append(job.id, key)?;
        output.line(&json!({"kind":"accepted","index":index,"id":job.id,"idempotency_key":key,"revision":job.revision,"generation":job.generation,"state":"held","call_elapsed_ns":started.elapsed().as_nanos().to_string()}), false)?;
        if state.accepted.is_multiple_of(128) {
            output.line(&json!({"kind":"progress","accepted_replies":state.accepted,"latest_id":state.last_accepted_id,"rpc_calls":budget.calls,"source":"Accepted replies only; full catalogue counts verified separately"}), false)?;
            output.flush()?;
        }
    }
    let proof = ledger.seal()?;
    require(
        proof.entries == args.records,
        "accepted_id_ledger_count_mismatch",
    )?;
    output.line(&json!({"kind":"id_ledger_sealed","proof":proof,"format":"32-byte records:16 UUID bytes then16 idempotency-key UUID bytes, ascending preparation index"}), false)?;
    let mut ids = File::open(&paths.ledger).map_err(|e| io_at("open_exact_id_verification", e))?;
    let mut query = JobQuery::default();
    let mut stable_revision: Option<JobRevision> = None;
    while state.verified < args.records {
        let current = page(&client, budget, &query).await?;
        require(
            current.total == u64::from(args.records),
            "retained_total_changed",
        )?;
        if let Some(revision) = &stable_revision {
            require(
                current.revision == *revision,
                "catalogue_revision_changed_during_walk",
            )?;
        } else {
            stable_revision = Some(current.revision);
        }
        let expected_count = usize::from((args.records - state.verified).min(MAX_JOB_PAGE));
        require(
            current.entries.len() == expected_count && current.newer.is_some() == (state.pages > 0),
            "job_page_edges_or_length_mismatch",
        )?;
        for entry in &current.entries {
            let ordinal = args.records - state.verified;
            require(
                entry.ordinal == u64::from(ordinal),
                "unexpected_catalogue_ordinal",
            )?;
            ids.seek(SeekFrom::Start(u64::from(ordinal - 1) * LEDGER_RECORD))
                .map_err(|e| io_at("seek_exact_id", e))?;
            let mut record = [0_u8; LEDGER_RECORD as usize];
            ids.read_exact(&mut record)
                .map_err(|e| io_at("read_exact_id", e))?;
            require(
                entry.job.id.as_bytes() == &record[..16],
                "catalogue_uuid_differs_from_actual_acceptance",
            )?;
            validate_held(&entry.job, &paths.destination, ordinal - 1)?;
            state.verified += 1;
        }
        state.pages += 1;
        require(
            current.older.is_some() == (state.verified < args.records),
            "older_edge_disagrees_with_remaining_records",
        )?;
        output.line(&json!({"kind":"page_verified","page":state.pages,"verified":state.verified,"total":current.total,"event_cursor":current.event_cursor,"revision":current.revision,"last_ordinal":current.entries.last().map(|e|e.ordinal),"older":current.older,"newer":current.newer}), false)?;
        query.cursor = current.older;
    }
    let final_state = snapshot(&client, budget).await?;
    require(
        final_state.catalog.total == u64::from(args.records)
            && final_state.catalog.resident == 0
            && final_state.catalog.active == 0
            && !final_state.catalog.recovering
            && final_state.catalog.recovery_pending == 0
            && final_state.jobs.is_empty(),
        "final_cold_catalogue_count_or_owner_mismatch",
    )?;
    require(
        final_state.storage.job_anchors == u64::from(args.records)
            && final_state.storage.accepted_requests == u64::from(args.records)
            && final_state.storage.retired_jobs == 0
            && final_state.storage.ledger_blocks == 0
            && final_state.storage.ledger_generations == 0
            && final_state.storage_budget.active_reservations == 0
            && final_state.storage_budget.pending_acceptances == 0,
        "final_actual_identity_counts_mismatch",
    )?;
    require(
        fs::read_dir(&paths.destination)
            .map_err(|e| io_at("inspect_held_destination_directory", e))?
            .next()
            .is_none(),
        "held_destination_directory_not_empty",
    )?;
    output.line(&json!({"kind":"verified","records":state.verified,"pages":state.pages,"metadata_limits":final_state.metadata_limits,"catalog":final_state.catalog,"storage":final_state.storage,"storage_budget":final_state.storage_budget,"semantics":"Exact UUID per ordinal compared to accepted IDs on disk; no complete Job vector, SQL seed or payload files"}), false)?;
    Ok(())
}

fn main() {
    let args = Args::parse();
    let paths = match paths(&args) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("capacity_candidate_driver: {error}");
            std::process::exit(2);
        }
    };
    let mut output = match Output::new(&paths.output) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("capacity_candidate_driver: {error}");
            std::process::exit(2);
        }
    };
    let mut ledger = match Ledger::new(&paths.ledger) {
        Ok(value) => value,
        Err(error) => {
            let _ = output.finish(&mut json!({"kind":"footer","status":"failed","error":error.to_string(),"accepted":0,"scope":"No RPC sent"}));
            eprintln!("capacity_candidate_driver: {error}");
            std::process::exit(2);
        }
    };
    let started = Instant::now();
    let mut state = State::default();
    let mut budget = Budget {
        deadline: started + Duration::from_secs(u64::from(args.deadline_seconds)),
        calls: 0,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(2)
        .enable_all()
        .build();
    let mut result = match runtime {
        Ok(runtime) => runtime.block_on(async {
            tokio::select! {
                result = run(&args, &paths, &mut output, &mut ledger, &mut budget, &mut state) => result,
                signal = tokio::signal::ctrl_c() => match signal { Ok(()) => Err(DriverError::Cancelled), Err(_) => Err(DriverError::Signal) },
            }
        }),
        Err(error) => Err(io_at("runtime", error)),
    };
    let ledger_proof = match ledger.seal() {
        Ok(proof) => Some(proof),
        Err(error) => {
            if result.is_ok() {
                result = Err(error);
            }
            None
        }
    };
    let mut footer = json!({"kind":"footer","status":if result.is_ok(){"passed"}else{"failed"},"protocol":PROTOCOL_VERSION,"profile":args.profile,"data_root":paths.data,"records_requested":args.records,"state":state,"rpc_calls":budget.calls,"elapsed_ns":started.elapsed().as_nanos().to_string(),"ledger":ledger_proof,"error":result.as_ref().err().map(ToString::to_string),"semantics":"Preparation/correctness only; accepted excludes unresolved intention, which may have committed. Preserve partial profile and original keys; no automatic retry, rollback, daemon stop or deletion. Prefix SHA excludes footer; fsync is not a physical power-loss test."});
    if let Err(error) = output.finish(&mut footer) {
        eprintln!("capacity_candidate_driver: footer_not_persisted:{error}");
        std::process::exit(1);
    }
    println!(
        "{}",
        json!({"status":footer["status"],"accepted":state.accepted,"verified":state.verified,"rpc_calls":budget.calls,"output_bytes":output.bytes,"output_lines":output.lines,"error":footer["error"]})
    );
    std::process::exit(if result.is_ok() { 0 } else { 1 });
}
