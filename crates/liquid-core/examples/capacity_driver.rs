//! Opt-in bounded API benchmark driver. It never starts a daemon or bypasses Store.
#[cfg(not(feature = "bench-fixtures"))]
fn main() {
    eprintln!("Build the capacity_driver example with --features bench-fixtures.");
    std::process::exit(2);
}

#[cfg(feature = "bench-fixtures")]
fn main() {
    driver::main();
}

#[cfg(feature = "bench-fixtures")]
mod driver {
    use clap::{Parser, Subcommand};
    use liquid_protocol::{
        Command, GlobalLimits, Job, JobState, MAX_FRAME, PROTOCOL_VERSION, Reply, Request,
        Response, Snapshot, StartMode, Uuid,
        client::Client,
        queues::{GENERAL_QUEUE_ID, Priority, QueueAddOptions, QueueDestination},
        transport::profile_dir,
    };
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use std::{
        fs::{self, File, OpenOptions},
        io::{self, BufWriter, Read, Write},
        path::{Component, Path, PathBuf},
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };

    const PLAN_BYTES: u64 = 256 * 1024;
    const MAX_STEPS: usize = 256;
    const MAX_PREPARE_RECORDS: u16 = 512;
    const MAX_CALLS: u32 = 20_000;
    const MAX_OUTPUT: usize = 32 * 1024 * 1024;
    const MAX_LINE: usize = 256 * 1024;
    const FOOTER_SPACE: usize = 4096;
    const FIXTURE_ORIGIN: &str = "http://127.0.0.1:48762";
    type Result<T> = std::result::Result<T, &'static str>;

    /// Raw Windows QPC brackets bind this process to the observers' monotonic
    /// clock, without treating UTC output precision as clock accuracy. ADR0029.
    #[derive(Serialize)]
    struct QpcBracket {
        clock: &'static str,
        frequency_hz: String,
        before_ticks: String,
        after_ticks: String,
    }

    struct ProbeClock {
        #[cfg(windows)]
        frequency_hz: u64,
    }

    impl ProbeClock {
        fn new() -> Result<Self> {
            #[cfg(windows)]
            {
                let mut frequency = 0_i64;
                // SAFETY: the initialized, aligned i64 is writable and exclusively
                // borrowed for the duration of this documented synchronous call.
                let success = unsafe {
                    windows_sys::Win32::System::Performance::QueryPerformanceFrequency(
                        &mut frequency,
                    )
                };
                if success == 0 || frequency <= 0 {
                    return Err("driver_qpc_frequency_unavailable");
                }
                Ok(Self {
                    frequency_hz: frequency as u64,
                })
            }
            #[cfg(not(windows))]
            {
                Ok(Self {})
            }
        }

        #[cfg(windows)]
        fn ticks(&self) -> Result<u64> {
            let mut ticks = 0_i64;
            // SAFETY: QPC writes only to this initialized, aligned, exclusively
            // borrowed i64. No pointer escapes the synchronous call. ADR0029.
            let success = unsafe {
                windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut ticks)
            };
            if success == 0 || ticks <= 0 {
                return Err("driver_qpc_counter_unavailable");
            }
            Ok(ticks as u64)
        }

        fn instant(&self) -> Result<(Instant, Option<QpcBracket>)> {
            #[cfg(windows)]
            {
                let before = self.ticks()?;
                let instant = Instant::now();
                let after = self.ticks()?;
                if after < before {
                    return Err("driver_qpc_counter_regressed");
                }
                Ok((
                    instant,
                    Some(QpcBracket {
                        clock: "windows_qpc",
                        frequency_hz: self.frequency_hz.to_string(),
                        before_ticks: before.to_string(),
                        after_ticks: after.to_string(),
                    }),
                ))
            }
            #[cfg(not(windows))]
            {
                Ok((Instant::now(), None))
            }
        }
    }

    #[derive(Parser)]
    #[command(
        name = "capacity_driver",
        about = "Opt-in bounded Liquid API capacity measurement"
    )]
    struct Args {
        #[arg(long, global = true, default_value = "")]
        profile: String,
        /// New absolute NDJSON file. The parent owns the surrounding scratch directory.
        #[arg(long, global = true)]
        output: Option<PathBuf>,
        /// Wait for an absent, parent-owned regular signal file before any RPC.
        #[arg(long, global = true)]
        start_gate: Option<PathBuf>,
        #[command(subcommand)]
        action: Action,
    }

    #[derive(Subcommand)]
    enum Action {
        /// Real Held/Cancelled metadata through AddToQueue and Cancel; never raw SQL.
        Prepare {
            #[arg(long)]
            records: u16,
            #[arg(long)]
            keep_held: Option<u16>,
            /// Optional supplied fixture reference for the kept Held slot1 only.
            #[arg(long)]
            completed_sha256: Option<String>,
            /// Existing owned scratch inside explicit LIQUID_DATA_DIR; creates its output child.
            #[arg(long)]
            directory: PathBuf,
            #[arg(long)]
            fixture_origin: String,
            #[arg(long, default_value_t = 900, value_parser = clap::value_parser!(u16).range(1..=900))]
            deadline_seconds: u16,
        },
        /// Whitelisted real Client RPCs; all samples, including errors, are retained.
        Probe {
            #[arg(long)]
            plan: PathBuf,
            #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..=20000))]
            iterations: u16,
            #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(0..=20000))]
            warmup_iterations: u16,
            /// Target measured window, checked between RPCs; one in-flight RPC may overrun.
            #[arg(long, value_parser = clap::value_parser!(u16).range(1..=600))]
            duration_seconds: Option<u16>,
            /// Closed-loop target interval from one cycle start to the next.
            #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u16).range(0..=1000))]
            cycle_interval_ms: u16,
            #[arg(long, default_value_t = 900, value_parser = clap::value_parser!(u16).range(1..=900))]
            deadline_seconds: u16,
        },
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Step {
        label: String,
        command: Command,
    }

    #[derive(Serialize)]
    struct Slot {
        index: u16,
        id: Uuid,
        idempotency_key: Uuid,
        revision: u64,
        generation: u64,
        state: JobState,
        name: String,
        fixture_path: String,
    }

    struct Output {
        writer: BufWriter<File>,
        bytes: usize,
        lines: u32,
    }
    impl Output {
        fn new(path: &Path) -> Result<Self> {
            require_absolute_clean(path)?;
            let parent = path.parent().ok_or("output_parent_required")?;
            existing_directory(parent)?;
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|_| "output_must_be_new")?;
            Ok(Self {
                writer: BufWriter::with_capacity(16 * 1024, file),
                bytes: 0,
                lines: 0,
            })
        }
        fn line(&mut self, value: &Value, footer: bool) -> Result<()> {
            let bytes = serde_json::to_vec(value).map_err(|_| "output_serialization_failed")?;
            let total = self
                .bytes
                .checked_add(bytes.len())
                .and_then(|n| n.checked_add(1))
                .ok_or("output_budget_exceeded")?;
            let limit = if footer {
                MAX_OUTPUT
            } else {
                MAX_OUTPUT - FOOTER_SPACE
            };
            if bytes.len() > MAX_LINE || total > limit {
                return Err("output_budget_exceeded");
            }
            self.writer
                .write_all(&bytes)
                .and_then(|()| self.writer.write_all(b"\n"))
                .map_err(|_| "output_write_failed")?;
            self.bytes = total;
            self.lines += 1;
            if footer || self.lines.is_multiple_of(32) {
                self.writer.flush().map_err(|_| "output_flush_failed")?;
            }
            if footer {
                self.writer
                    .get_ref()
                    .sync_all()
                    .map_err(|_| "output_sync_failed")?;
            }
            Ok(())
        }
    }

    struct Budget {
        deadline: Instant,
        calls: u32,
    }
    impl Budget {
        fn new(seconds: u16) -> Self {
            Self {
                deadline: Instant::now() + Duration::from_secs(u64::from(seconds)),
                calls: 0,
            }
        }
        fn begin(&mut self) -> Result<Duration> {
            if self.calls >= MAX_CALLS {
                return Err("rpc_budget_exceeded");
            }
            let remaining = self
                .deadline
                .checked_duration_since(Instant::now())
                .ok_or("driver_deadline_exceeded")?;
            self.calls += 1;
            Ok(remaining)
        }
        async fn call(
            &mut self,
            client: &Client,
            command: Command,
        ) -> Result<(std::result::Result<Reply, String>, u64)> {
            let remaining = self.begin()?;
            let start = Instant::now();
            let result = tokio::time::timeout(remaining, client.call(command)).await;
            let elapsed = nanos(start.elapsed())?;
            match result {
                Ok(reply) => Ok((reply, elapsed)),
                Err(_) => Ok((Err("driver_deadline_exceeded".into()), elapsed)),
            }
        }
    }

    pub fn main() {
        let args = Args::parse();
        let output_path = match args.output.as_deref() {
            Some(path) => path,
            None => {
                eprintln!("capacity_driver: output_path_required");
                std::process::exit(2);
            }
        };
        let mut output = match Output::new(output_path) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("capacity_driver: {error}");
                std::process::exit(2);
            }
        };
        let started = Instant::now();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .max_blocking_threads(8)
            .enable_all()
            .build();
        let result = match runtime {
            Ok(runtime) => runtime.block_on(run(&args, &mut output)),
            Err(_) => Err("runtime_unavailable"),
        };
        let passed = result.is_ok();
        let footer = json!({
            "kind":"footer", "status":if passed { "passed" } else { "failed" },
            "error":result.err(), "elapsed_ns":nanos(started.elapsed()).unwrap_or(u64::MAX),
            "lines_before_footer":output.lines, "bytes_before_footer":output.bytes,
            "finished_unix_ms":unix_ms(),
        });
        let written = output.line(&footer, true).is_ok();
        // One small summary only; all raw rows live in the explicitly owned file.
        println!(
            "{}",
            json!({"status":if passed && written {"passed"} else {"failed"},
            "output":output_path,"raw_lines":output.lines,"raw_bytes":output.bytes})
        );
        std::process::exit(if passed && written { 0 } else { 1 });
    }

    async fn run(args: &Args, output: &mut Output) -> Result<()> {
        let scratch_root = owned_root(&args.profile)?;
        let profile =
            existing_directory(&profile_dir(&args.profile).map_err(|_| "invalid_profile")?)?;
        if !profile.starts_with(&scratch_root) {
            return Err("profile_outside_explicit_data_root");
        }
        let client = Client::new(args.profile.clone()).map_err(|_| "invalid_profile")?;
        let seconds = match &args.action {
            Action::Prepare {
                deadline_seconds, ..
            }
            | Action::Probe {
                deadline_seconds, ..
            } => *deadline_seconds,
        };
        let mut budget = Budget::new(seconds);
        if let Some(gate) = &args.start_gate {
            wait_gate(gate, &scratch_root, &budget, output).await?;
        }
        let (first, first_ns) = budget.call(&client, Command::List).await?;
        let initial = snapshot(first.map_err(|_| "preflight_transport_failed")?)?;
        output.line(&json!({
            "kind":"header", "protocol":PROTOCOL_VERSION, "profile":args.profile,
            "started_unix_ms":unix_ms(),"preflight_first_key_load_rtt_ns":first_ns,
            "preflight_shape":snapshot_shape(&initial),
            "method":{"rtt":"Client::call including fresh connection, handshake and response deserialization; no CLI spawn",
                "reencoded_bytes":"Request/Response with nil outer UUID + u32LE prefix; estimates outside RTT; excludes handshake/pipe/NIC",
                "output":"streamed bounded NDJSON; serialization, hashing, validation and file output occur outside each RTT",
                "render":"No SQL-only, TUI-visible, GPUI painting, RSS or performance-gain claim"},
            "limits":{"rpc_calls":MAX_CALLS,"deadline_seconds":seconds,"plan_steps":MAX_STEPS,
                "plan_bytes":PLAN_BYTES,"output_bytes":MAX_OUTPUT,"output_line_bytes":MAX_LINE},
        }), false)?;
        match &args.action {
            Action::Prepare {
                records,
                keep_held,
                directory,
                fixture_origin,
                completed_sha256,
                ..
            } => {
                prepare(
                    &client,
                    &mut budget,
                    output,
                    &initial,
                    &scratch_root,
                    PrepareSpec {
                        records: *records,
                        keep_held: *keep_held,
                        directory,
                        fixture_origin,
                        completed_sha256: completed_sha256.as_deref(),
                    },
                )
                .await
            }
            Action::Probe {
                plan,
                iterations,
                warmup_iterations,
                duration_seconds,
                cycle_interval_ms,
                ..
            } => {
                probe(
                    &client,
                    &mut budget,
                    output,
                    &initial,
                    ProbeSpec {
                        plan,
                        iterations: *iterations,
                        warmup_iterations: *warmup_iterations,
                        duration_seconds: *duration_seconds,
                        cycle_interval_ms: *cycle_interval_ms,
                    },
                )
                .await
            }
        }
    }

    fn require_absolute_clean(path: &Path) -> Result<()> {
        if !path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        {
            return Err("absolute_clean_path_required");
        }
        Ok(())
    }
    fn is_link(metadata: &fs::Metadata) -> bool {
        if metadata.file_type().is_symlink() {
            return true;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            metadata.file_attributes() & 0x400 != 0
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    fn existing_directory(path: &Path) -> Result<PathBuf> {
        require_absolute_clean(path)?;
        let mut current = PathBuf::new();
        for component in path.components() {
            current.push(component.as_os_str());
            if matches!(component, Component::Prefix(_)) {
                continue;
            }
            let meta =
                fs::symlink_metadata(&current).map_err(|_| "scratch_directory_unavailable")?;
            if is_link(&meta) || !meta.is_dir() {
                return Err("scratch_links_or_nondirectory_rejected");
            }
        }
        fs::canonicalize(path).map_err(|_| "scratch_canonicalization_failed")
    }
    fn owned_root(profile: &str) -> Result<PathBuf> {
        if !profile.starts_with("capacity-") {
            return Err("capacity_profile_prefix_required");
        }
        let root =
            std::env::var_os("LIQUID_DATA_DIR").ok_or("explicit_liquid_data_dir_required")?;
        let root = PathBuf::from(root);
        if root
            .components()
            .filter(|c| matches!(c, Component::Normal(_)))
            .count()
            < 1
        {
            return Err("dedicated_data_directory_required");
        }
        existing_directory(&root)
    }
    fn open_regular_nofollow(path: &Path) -> Result<File> {
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Pinned windows-sys0.61.2 exposes this ordinary CreateFile flag;
            // safe std OpenOptions is used, with no FFI or unsafe code here.
            options.custom_flags(
                windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
            );
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        let file = options.open(path).map_err(|_| "gate_open_failed")?;
        let metadata = file.metadata().map_err(|_| "gate_metadata_failed")?;
        if !metadata.is_file() || is_link(&metadata) || metadata.len() > 128 {
            return Err("gate_must_be_regular_small_nofollow");
        }
        Ok(file)
    }
    async fn wait_gate(
        path: &Path,
        root: &Path,
        budget: &Budget,
        output: &mut Output,
    ) -> Result<()> {
        require_absolute_clean(path)?;
        let parent = existing_directory(path.parent().ok_or("gate_parent_required")?)?;
        if !parent.starts_with(root) {
            return Err("gate_outside_explicit_data_root");
        }
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            _ => return Err("start_gate_must_be_absent_initially"),
        }
        output.line(
            &json!({"kind":"gate_wait","started_unix_ms":unix_ms(),
            "max_wait_seconds":30,"rpc_calls_before_gate":budget.calls}),
            false,
        )?;
        output.writer.flush().map_err(|_| "output_flush_failed")?;
        let start = Instant::now();
        loop {
            if start.elapsed() >= Duration::from_secs(30) || Instant::now() >= budget.deadline {
                return Err("start_gate_deadline_exceeded");
            }
            match fs::symlink_metadata(path) {
                Ok(metadata) => {
                    if is_link(&metadata) || !metadata.is_file() {
                        return Err("gate_not_regular_or_reparse");
                    }
                    if existing_directory(path.parent().ok_or("gate_parent_required")?)? != parent {
                        return Err("gate_parent_changed");
                    }
                    let _file = open_regular_nofollow(path)?;
                    output.line(
                        &json!({"kind":"gate_opened","finished_unix_ms":unix_ms(),
                        "wait_ns":nanos(start.elapsed())?,"rpc_calls_before_gate":budget.calls}),
                        false,
                    )?;
                    return Ok(());
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                Err(_) => return Err("gate_metadata_failed"),
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    fn snapshot(reply: Reply) -> Result<Snapshot> {
        let Reply::Snapshot(snapshot) = reply else {
            return Err("snapshot_reply_required");
        };
        snapshot
            .storage
            .validate()
            .map_err(|_| "invalid_storage_observation")?;
        snapshot
            .metadata_limits
            .validate()
            .map_err(|_| "invalid_metadata_limits")?;
        snapshot
            .storage_budget
            .validate(&snapshot.storage)
            .map_err(|_| "invalid_budget_observation")?;
        snapshot
            .limits
            .validate()
            .map_err(|_| "invalid_download_limits")?;
        if snapshot.storage.retained_jobs() != Some(snapshot.catalog.total)
            || usize::from(snapshot.catalog.resident) > liquid_protocol::catalog::MAX_HOT_JOBS
            || snapshot.catalog.active > 64
            || snapshot.jobs.len() > liquid_protocol::catalog::MAX_HOT_JOBS
        {
            return Err("invalid_catalog_observation");
        }
        Ok(snapshot)
    }
    fn snapshot_shape(snapshot: &Snapshot) -> Value {
        json!({"cursor":snapshot.cursor,"catalog":snapshot.catalog,"storage":snapshot.storage,
            "storage_budget":snapshot.storage_budget,"limits_revision":snapshot.limits_revision})
    }
    fn require_job(reply: Reply, id: Option<Uuid>, state: JobState) -> Result<Job> {
        let Reply::Job(job) = reply else {
            return Err("job_reply_required");
        };
        if id.is_some_and(|id| job.id != id)
            || job.revision == 0
            || job.state != state
            || job.generation != 0
            || job.received != 0
            || job.durable_bytes != 0
        {
            return Err("prepared_job_identity_state_mismatch");
        }
        Ok(job)
    }
    fn into_reply(value: std::result::Result<Reply, String>) -> Result<Reply> {
        value.map_err(|_| "transport_failed")
    }

    struct PrepareSpec<'a> {
        records: u16,
        keep_held: Option<u16>,
        directory: &'a Path,
        fixture_origin: &'a str,
        completed_sha256: Option<&'a str>,
    }
    async fn prepare(
        client: &Client,
        budget: &mut Budget,
        output: &mut Output,
        initial: &Snapshot,
        scratch_root: &Path,
        spec: PrepareSpec<'_>,
    ) -> Result<()> {
        let PrepareSpec {
            records,
            keep_held,
            directory,
            fixture_origin,
            completed_sha256,
        } = spec;
        if records == 0
            || records > MAX_PREPARE_RECORDS
            || usize::from(records) > liquid_core::service::MAX_JOBS
        {
            return Err("records_exceed_current_product_capacity");
        }
        let keep = keep_held.unwrap_or(records.min(8));
        if keep == 0 || keep > records {
            return Err("keep_held_must_be_one_to_records");
        }
        let completed_sha256 = completed_sha256
            .map(|hash| {
                if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                    Err("completed_sha256_must_be_64_hex")
                } else {
                    Ok(hash.to_ascii_lowercase())
                }
            })
            .transpose()?;
        if completed_sha256.is_some() && (records < 2 || keep < 2) {
            return Err("completed_sha256_requires_kept_slot_one");
        }
        if fixture_origin != FIXTURE_ORIGIN {
            return Err("fixture_origin_must_be_127_0_0_1_48762");
        }
        if initial.catalog.total != 0
            || initial.storage.job_anchors != 0
            || initial.storage.accepted_requests != 0
            || initial.storage_budget.active_reservations != 0
        {
            return Err("prepare_requires_an_empty_profile");
        }
        let scratch = existing_directory(directory)?;
        if !scratch.starts_with(scratch_root) {
            return Err("output_scratch_outside_explicit_data_root");
        }
        let destination = scratch.join("output");
        fs::create_dir(&destination).map_err(|_| "output_directory_must_be_new")?;
        let destination = existing_directory(&destination)?;
        if !destination.starts_with(scratch_root) {
            return Err("output_scratch_escaped_data_root");
        }
        let selection = initial
            .queues
            .iter()
            .find(|s| s.queue.id == GENERAL_QUEUE_ID)
            .ok_or("general_queue_missing")?
            .queue
            .selection();
        let start = Instant::now();
        let mut slots = Vec::with_capacity(usize::from(records));
        for index in 0..records {
            let filename = if index == 7 {
                "capacity_7%á.bin".to_owned()
            } else {
                format!("capacity-{index}.bin")
            };
            let path = destination.join(&filename);
            if fs::symlink_metadata(&path).is_ok() {
                return Err("prepared_destination_exists");
            }
            // Refuse a replaced output parent before every mutation, not just once.
            if existing_directory(&destination)? != destination {
                return Err("output_parent_changed");
            }
            let idempotency_key = Uuid::new_v4();
            let fixture_path = format!("/seed-{index}.bin");
            let command = Command::AddToQueue {
                start_mode: StartMode::Held,
                url: format!("{FIXTURE_ORIGIN}{fixture_path}"),
                idempotency_key,
                expected_sha256: if index == 1 {
                    completed_sha256.clone()
                } else {
                    None
                },
                options: QueueAddOptions {
                    selection,
                    priority: Priority::Normal,
                    destination: QueueDestination::Explicit { path },
                    policy_override: None,
                    fields: None,
                    configuration_stamp: None,
                },
            };
            let (reply, _) = budget.call(client, command).await?;
            let mut job = require_job(into_reply(reply)?, None, JobState::Held)?;
            if job.name != filename || job.destination.parent() != Some(destination.as_path()) {
                return Err("prepared_destination_mismatch");
            }
            if index >= keep {
                let previous_revision = job.revision;
                let (reply, _) = budget
                    .call(
                        client,
                        Command::Cancel {
                            id: job.id,
                            expected_revision: Some(previous_revision),
                        },
                    )
                    .await?;
                job = require_job(into_reply(reply)?, Some(job.id), JobState::Cancelled)?;
                if previous_revision.checked_add(1) != Some(job.revision) {
                    return Err("cancel_revision_mismatch");
                }
            }
            slots.push(Slot {
                index,
                id: job.id,
                idempotency_key,
                revision: job.revision,
                generation: job.generation,
                state: job.state,
                name: job.name,
                fixture_path,
            });
        }
        let (reply, _) = budget.call(client, Command::List).await?;
        let after = snapshot(into_reply(reply)?)?;
        if after.catalog.total != u64::from(records)
            || after.catalog.active != 0
            || after.storage.job_anchors != u64::from(records)
            || after.storage.accepted_requests != u64::from(records)
            || after.storage.retired_jobs != 0
            || after.storage_budget.active_reservations != 0
            || fs::read_dir(&destination)
                .map_err(|_| "output_directory_unreadable")?
                .next()
                .is_some()
        {
            return Err("prepared_dataset_count_or_no_payload_mismatch");
        }
        output.line(&json!({"kind":"prepared","status":"passed","records":records,
            "held":keep,"cancelled":records-keep,"slots":slots,"preparation_ns":nanos(start.elapsed())?,
            "rpc_calls_including_preflight":budget.calls,"after":snapshot_shape(&after),
            "dataset":"real AddToQueue Held and Cancel metadata; no HTTP request, payload or full mixed-state claim",
            "kept_indices":"first keep_held slots; supervisor may create real other states before timing"}), false)
    }

    fn read_plan(path: &Path) -> Result<(Vec<Step>, String)> {
        require_absolute_clean(path)?;
        let meta = fs::symlink_metadata(path).map_err(|_| "plan_unavailable")?;
        if is_link(&meta) || !meta.is_file() || meta.len() > PLAN_BYTES {
            return Err("plan_size_or_type_invalid");
        }
        let mut bytes =
            Vec::with_capacity(usize::try_from(meta.len()).map_err(|_| "plan_size_invalid")?);
        File::open(path)
            .map_err(|_| "plan_unavailable")?
            .take(PLAN_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "plan_read_failed")?;
        if bytes.len() > PLAN_BYTES as usize {
            return Err("plan_size_invalid");
        }
        let steps: Vec<Step> = serde_json::from_slice(&bytes).map_err(|_| "plan_json_invalid")?;
        if steps.is_empty() || steps.len() > MAX_STEPS {
            return Err("plan_step_count_invalid");
        }
        let mut labels = std::collections::HashSet::new();
        for step in &steps {
            if step.label.is_empty()
                || step.label.len() > 64
                || !step
                    .label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                || !labels.insert(&step.label)
            {
                return Err("plan_labels_must_be_unique_safe_ascii");
            }
        }
        Ok((steps, hex_digest(&bytes)))
    }
    fn validate_step(command: &Command, limits: &GlobalLimits) -> Result<bool> {
        match command {
            Command::List | Command::Inspect { .. } => Ok(false),
            Command::ListJobs { query, .. } => {
                query.validate().map_err(|_| "invalid_job_query_in_plan")?;
                Ok(false)
            }
            Command::ListLibrary { query, .. } => {
                query
                    .validate()
                    .map_err(|_| "invalid_library_query_in_plan")?;
                Ok(false)
            }
            Command::SetLimits {
                limits: proposed, ..
            } if proposed == limits => {
                proposed.validate().map_err(|_| "invalid_plan_limits")?;
                Ok(true)
            }
            _ => Err("plan_command_not_whitelisted_or_limits_changed"),
        }
    }
    fn operation(command: &Command) -> &'static str {
        match command {
            Command::List => "list",
            Command::ListJobs { .. } => "list_jobs",
            Command::ListLibrary { .. } => "list_library",
            Command::Inspect { .. } => "inspect",
            Command::SetLimits { .. } => "set_limits_same_values",
            _ => "forbidden",
        }
    }
    fn validate_reply(command: &Command, reply: &Reply) -> Result<()> {
        match (command, reply) {
            (Command::List, Reply::Snapshot(value)) => {
                snapshot(Reply::Snapshot(value.clone()))?;
                Ok(())
            }
            (Command::ListJobs { request_id, query }, Reply::Jobs(page))
                if page.matches(*request_id, query) =>
            {
                Ok(())
            }
            (Command::ListLibrary { request_id, query }, Reply::Library(page))
                if page.matches(*request_id, query) =>
            {
                Ok(())
            }
            (Command::Inspect { id }, Reply::Job(job)) if *id == job.id && job.revision > 0 => {
                Ok(())
            }
            (Command::Inspect { id }, Reply::RetiredRecord(receipt))
                if receipt.matches(*id, receipt.previous_revision) =>
            {
                Ok(())
            }
            (
                Command::SetLimits {
                    limits,
                    expected_revision,
                },
                Reply::Limits {
                    limits: actual,
                    revision,
                },
            ) if actual == limits && expected_revision.checked_add(1) == Some(*revision) => Ok(()),
            (_, Reply::Error(_)) => Err("product_error_reply"),
            _ => Err("reply_shape_scope_or_ack_mismatch"),
        }
    }
    fn reply_shape(reply: &Reply) -> Value {
        match reply {
            Reply::Snapshot(value) => snapshot_shape(value),
            Reply::Jobs(page) => {
                json!({"kind":"jobs","total":page.total,"entries":page.entries.len(),
                "event_cursor":page.event_cursor,"revision":page.revision,"older":page.older,
                "newer":page.newer,"ids":page.entries.iter().map(|e|e.job.id).collect::<Vec<_>>()})
            }
            Reply::Library(page) => {
                json!({"kind":"library","total":page.total,"offset":page.offset,
                "entries":page.entries.len(),"revision":page.revision,"older":page.older,"newer":page.newer,
                "ids":page.entries.iter().map(|e|e.job.id).collect::<Vec<_>>(),"retired_record":page.retired_record})
            }
            Reply::Job(job) => json!({"kind":"job","id":job.id,"revision":job.revision,
                "generation":job.generation,"state":job.state,"received":job.received,
                "durable_bytes":job.durable_bytes,"total":job.total,"verification":job.verification}),
            Reply::RetiredRecord(receipt) => json!({"kind":"retired_record","receipt":receipt}),
            Reply::Limits { limits, revision } => {
                json!({"kind":"limits","limits":limits,"revision":revision})
            }
            Reply::Error(problem) => json!({"kind":"error","code":problem.code}),
            _ => json!({"kind":"unexpected"}),
        }
    }

    struct ProbeSpec<'a> {
        plan: &'a Path,
        iterations: u16,
        warmup_iterations: u16,
        duration_seconds: Option<u16>,
        cycle_interval_ms: u16,
    }
    async fn probe(
        client: &Client,
        budget: &mut Budget,
        output: &mut Output,
        initial: &Snapshot,
        spec: ProbeSpec<'_>,
    ) -> Result<()> {
        let ProbeSpec {
            plan,
            iterations,
            warmup_iterations,
            duration_seconds,
            cycle_interval_ms,
        } = spec;
        let (steps, plan_sha256) = read_plan(plan)?;
        let mut writes = false;
        for step in &steps {
            writes |= validate_step(&step.command, &initial.limits)?;
        }
        if writes && (iterations != 1 || warmup_iterations != 0 || duration_seconds.is_some()) {
            return Err("literal_revision_write_requires_one_iteration_without_warmup_or_duration");
        }
        let requested = u32::from(iterations)
            .checked_add(u32::from(warmup_iterations))
            .and_then(|n| n.checked_mul(steps.len() as u32))
            .and_then(|n| n.checked_add(budget.calls))
            .ok_or("rpc_budget_exceeded")?;
        if requested > MAX_CALLS {
            return Err("rpc_budget_exceeded");
        }
        output.line(&json!({"kind":"plan","sha256":plan_sha256,"steps":steps.len(),
            "maximum_measured_iterations":iterations,"warmup_iterations":warmup_iterations,
            "planned_maximum_total_rpc":requested,"duration_seconds":duration_seconds,
            "cycle_interval_ms":cycle_interval_ms,"has_literal_revision_writes":writes,
            "first_key_load_already_recorded":"header preflight",
            "duration_semantics":"target measured window checked between RPCs; in-flight RPC completes under global deadline; overrun reported"}),false)?;
        let mut failures = 0_u32;
        let mut measured_rows = 0_u32;
        let mut warmup_rows = 0_u32;
        let mut measured_cycles_started = 0_u32;
        let mut measured_cycles_completed = 0_u32;
        let mut measured_start = None;
        let clock = ProbeClock::new()?;
        let duration = duration_seconds.map(|n| Duration::from_secs(u64::from(n)));
        let total_iterations = u32::from(warmup_iterations) + u32::from(iterations);
        'cycles: for iteration in 0..total_iterations {
            let is_warmup = iteration < u32::from(warmup_iterations);
            let phase = if is_warmup { "warmup" } else { "measured" };
            if !is_warmup && measured_start.is_none() {
                let (start, qpc) = clock.instant()?;
                measured_start = Some(start);
                output.line(
                    &json!({"kind":"measurement_started","started_unix_ms":unix_ms(),
                    "rpc_calls_before_window":budget.calls,"warmup_rows":warmup_rows,"qpc":qpc}),
                    false,
                )?;
                output.writer.flush().map_err(|_| "output_flush_failed")?;
            }
            let cycle_start = Instant::now();
            let mut cycle_started = false;
            for (step_index, step) in steps.iter().enumerate() {
                if !is_warmup
                    && duration
                        .zip(measured_start)
                        .is_some_and(|(target, start)| start.elapsed() >= target)
                {
                    break 'cycles;
                }
                if !is_warmup && !cycle_started {
                    measured_cycles_started += 1;
                    cycle_started = true;
                }
                // Clone, wall timestamp and cycle pacing are outside the RTT interval.
                let command = step.command.clone();
                let started_unix_ms = unix_ms();
                let (reply, rtt_ns) = budget.call(client, command).await?;
                let completed_unix_ms = unix_ms();
                let off_timer = Instant::now();
                let error;
                let mut shape = Value::Null;
                let mut request_bytes = None;
                let mut response_bytes = None;
                let mut response_sha256 = None;
                match reply {
                    Ok(reply) => {
                        error = validate_reply(&step.command, &reply).err();
                        let request = Request {
                            request_id: Uuid::nil(),
                            command: step.command.clone(),
                        };
                        let response = Response {
                            request_id: Uuid::nil(),
                            reply: reply.clone(),
                        };
                        let (bytes, _) = encoded(&request)?;
                        request_bytes = Some(bytes + 4);
                        let (bytes, hash) = encoded(&response)?;
                        response_bytes = Some(bytes + 4);
                        response_sha256 = Some(hash);
                        shape = reply_shape(&reply);
                    }
                    Err(error_text) => {
                        error = Some(if error_text == "driver_deadline_exceeded" {
                            "driver_deadline_exceeded"
                        } else {
                            "transport_error"
                        });
                    }
                }
                if error.is_some() {
                    failures += 1;
                }
                if is_warmup {
                    warmup_rows += 1;
                } else {
                    measured_rows += 1;
                }
                output.line(&json!({"kind":"sample","phase":phase,"iteration":iteration,
                    "step_index":step_index,"sequence":budget.calls,"label":step.label,
                    "started_unix_ms":started_unix_ms,"completed_unix_ms":completed_unix_ms,
                    "operation":operation(&step.command),"rtt_ns":rtt_ns,"error":error,
                    "request_reencoded_frame_bytes":request_bytes,"response_reencoded_frame_bytes":response_bytes,
                    "response_reencoded_sha256":response_sha256,"shape":shape,
                    "postprocess_before_output_ns":nanos(off_timer.elapsed())?}),false)?;
            }
            if !is_warmup {
                measured_cycles_completed += 1;
            }
            let interval = Duration::from_millis(u64::from(cycle_interval_ms));
            if let Some(remaining) = interval.checked_sub(cycle_start.elapsed()) {
                let mut sleep = remaining;
                if let Some(global_remaining) =
                    budget.deadline.checked_duration_since(Instant::now())
                {
                    sleep = sleep.min(global_remaining);
                } else {
                    return Err("driver_deadline_exceeded");
                }
                if !is_warmup && let Some((target, start)) = duration.zip(measured_start) {
                    sleep = sleep.min(target.saturating_sub(start.elapsed()));
                }
                if !sleep.is_zero() {
                    tokio::time::sleep(sleep).await;
                }
            }
        }
        let (measured_finish, qpc) = clock.instant()?;
        let measured_elapsed = match measured_start {
            Some(start) => measured_finish
                .checked_duration_since(start)
                .ok_or("driver_monotonic_clock_regressed")?,
            None => Duration::ZERO,
        };
        let duration_complete = duration.is_none_or(|target| measured_elapsed >= target);
        let overrun = duration.map(|target| measured_elapsed.saturating_sub(target));
        output.line(&json!({"kind":"probe_summary","rpc_calls_including_preflight":budget.calls,
            "sample_rows":measured_rows+warmup_rows,"warmup_rows":warmup_rows,"measured_rows":measured_rows,
            "measured_cycles_started":measured_cycles_started,"measured_cycles_completed":measured_cycles_completed,
            "measured_elapsed_ns":nanos(measured_elapsed)?,"qpc":qpc,"target_duration_reached":duration_complete,
            "measured_duration_overrun_ns":overrun.map(nanos).transpose()?,
            "actual_completed_cycles_per_second":if measured_elapsed.is_zero(){None}else{Some(f64::from(measured_cycles_completed)/measured_elapsed.as_secs_f64())},
            "failed_sample_rows_including_warmup":failures,
            "status":if failures==0 && duration_complete {"passed"}else{"failed"}}),false)?;
        if !duration_complete {
            Err("duration_incomplete_within_iteration_budget")
        } else if failures == 0 {
            Ok(())
        } else {
            Err("one_or_more_probe_replies_failed")
        }
    }

    struct HashCount {
        hash: Sha256,
        bytes: usize,
    }
    impl Write for HashCount {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let next = self
                .bytes
                .checked_add(bytes.len())
                .filter(|n| *n <= MAX_FRAME)
                .ok_or_else(|| io::Error::other("reencoded frame exceeds original frame limit"))?;
            self.hash.update(bytes);
            self.bytes = next;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn encoded(value: &impl Serialize) -> Result<(usize, String)> {
        let mut sink = HashCount {
            hash: Sha256::new(),
            bytes: 0,
        };
        serde_json::to_writer(&mut sink, value).map_err(|_| "frame_reencoding_failed")?;
        Ok((sink.bytes, hex(&sink.hash.finalize())))
    }
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn hex_digest(bytes: &[u8]) -> String {
        hex(&Sha256::digest(bytes))
    }
    fn nanos(duration: Duration) -> Result<u64> {
        u64::try_from(duration.as_nanos()).map_err(|_| "duration_overflow")
    }
    fn unix_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| u64::try_from(d.as_millis()).ok())
            .unwrap_or(0)
    }
}
