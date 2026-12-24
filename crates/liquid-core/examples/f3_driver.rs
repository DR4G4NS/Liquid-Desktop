//! Opt-in loopback H2 fixture driver. Not a product executable or remote API.
#[cfg(not(feature = "bench-fixtures"))]
fn main() {
    eprintln!("Build this example with --features bench-fixtures.");
    std::process::exit(2);
}

#[cfg(feature = "bench-fixtures")]
fn main() {
    fixture_driver::main();
}

#[cfg(feature = "bench-fixtures")]
mod fixture_driver {
    use clap::{Parser, ValueEnum};
    use liquid_core::{engine::Engine, service::Service, store::Store};
    use liquid_protocol::{
        Command, Job, JobState, Reply, TransferMode, TransferPolicy, Uuid, normalize_sha256,
    };
    use serde_json::{Value, json};
    use std::{
        io::Read,
        path::PathBuf,
        time::{Duration, Instant},
    };
    use url::{Host, Url};

    #[derive(Clone, Copy, ValueEnum)]
    enum Mode {
        Auto,
        Sequential,
        Manual,
    }

    #[derive(Parser)]
    #[command(
        name = "f3_driver",
        version,
        about = "Opt-in Liquid H2 benchmark driver; literal loopback IPs only"
    )]
    struct Options {
        #[arg(long)]
        url: String,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Fixture CA only; enables HTTPS with normal certificate validation.
        #[arg(long)]
        ca_cert: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "auto")]
        mode: Mode,
        #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u16).range(1..=64))]
        max_streams: u16,
        #[arg(long, value_parser = clap::value_parser!(u64).range(0..=1_099_511_627_776))]
        rate: Option<u64>,
        #[arg(long)]
        sha256: Option<String>,
        #[arg(long, default_value_t = 900, value_parser = clap::value_parser!(u64).range(1..=900))]
        timeout: u64,
    }

    pub fn main() {
        let options = Options::parse();
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .max_blocking_threads(8)
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(_) => {
                println!("{{\"status\":\"failed\",\"error\":\"runtime_unavailable\"}}");
                std::process::exit(2);
            }
        };
        let report = runtime
            .block_on(run(options))
            .unwrap_or_else(|error| json!({"status":"failed","error":error}));
        let success = report["status"] == "passed";
        println!("{report}");
        std::process::exit(if success { 0 } else { 1 });
    }

    fn validate_loopback(value: &str, tls: bool) -> Result<(), String> {
        let url = Url::parse(value).map_err(|_| "invalid_loopback_url")?;
        let loopback = match url.host() {
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            _ => false,
        };
        if url.scheme() != if tls { "https" } else { "http" }
            || !loopback
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(
                "driver_requires_literal_loopback_without_credentials_and_matching_tls_mode".into(),
            );
        }
        Ok(())
    }

    async fn run(mut options: Options) -> Result<Value, String> {
        validate_loopback(&options.url, options.ca_cert.is_some())?;
        let engine = match &options.ca_cert {
            Some(path) => {
                let mut pem = Vec::with_capacity(4096);
                std::fs::File::open(path)
                    .map_err(|_| "fixture_ca_unavailable")?
                    .take(65_537)
                    .read_to_end(&mut pem)
                    .map_err(|_| "fixture_ca_unreadable")?;
                if pem.is_empty() || pem.len() > 65_536 {
                    return Err("fixture_ca_must_be_1_to_65536_bytes".into());
                }
                Engine::new_loopback_tls(&pem)
            }
            None => Engine::new_loopback_h2(),
        }
        .map_err(|error| error.to_string())?;
        if !options.output.is_absolute() {
            options.output = std::env::current_dir()
                .map_err(|_| "working_directory_unavailable")?
                .join(&options.output);
        }
        if options.output.exists() {
            return Err("destination_already_exists".into());
        }
        let directory = options.output.parent().ok_or("output_parent_missing")?;
        std::fs::create_dir_all(directory).map_err(|_| "output_directory_unavailable")?;
        let state_dir = options
            .state_dir
            .clone()
            .unwrap_or_else(|| directory.join(format!("h2-state-{}", Uuid::new_v4())));
        std::fs::create_dir(&state_dir).map_err(|_| "state_directory_must_be_new")?;
        let store =
            Store::open(&state_dir.join("liquid.sqlite3")).map_err(|error| error.to_string())?;
        let (service, task) = Service::start_with_engine(store, engine)
            .await
            .map_err(|error| error.to_string())?;
        let start = Instant::now();
        let result = transfer(&service, &options, start).await;
        let shutdown = matches!(service.call(Command::Shutdown).await, Reply::Accepted);
        let joined = matches!(
            tokio::time::timeout(Duration::from_secs(15), task).await,
            Ok(Ok(Ok(())))
        );
        let mut report = result.unwrap_or_else(|error| json!({"status":"failed","error":error}));
        report["shutdown_accepted"] = json!(shutdown);
        report["service_joined"] = json!(joined);
        report["including_shutdown_ms"] = json!(start.elapsed().as_millis());
        report["state_directory"] = json!(state_dir);
        if !shutdown || !joined {
            report["status"] = json!("failed");
            report["shutdown_error"] = json!("service_did_not_finish_cleanly");
        }
        Ok(report)
    }

    async fn transfer(
        service: &Service,
        options: &Options,
        start: Instant,
    ) -> Result<Value, String> {
        let policy = TransferPolicy {
            mode: match options.mode {
                Mode::Auto => TransferMode::Auto,
                Mode::Sequential => TransferMode::Sequential,
                Mode::Manual => TransferMode::Manual,
            },
            max_streams: options.max_streams,
            bytes_per_second: options.rate.filter(|rate| *rate != 0),
        };
        policy.validate().map_err(|error| error.to_string())?;
        let expected_sha256 = options
            .sha256
            .as_ref()
            .map(|value| normalize_sha256(value))
            .transpose()
            .map_err(|error| error.to_string())?;
        let initial = job(service
            .call(Command::Add {
                start_mode: liquid_protocol::StartMode::Immediate,
                policy: policy.clone(),
                url: options.url.clone(),
                destination: options.output.clone(),
                idempotency_key: Uuid::new_v4(),
                expected_sha256,
            })
            .await)?;
        let accepted_ms = start.elapsed().as_millis();
        let mut samples = Vec::with_capacity(256);
        let mut dropped = 0_u64;
        let mut finalizing_ms = None;
        let mut received_full_ms = None;
        let mut durable_full_ms = None;
        let mut peak_active_streams = 0;
        loop {
            let current = job(service.call(Command::Inspect { id: initial.id }).await)?;
            let elapsed_ms = start.elapsed().as_millis();
            peak_active_streams = peak_active_streams.max(current.metrics.active_streams);
            if current.state == JobState::Finalizing {
                finalizing_ms.get_or_insert(elapsed_ms);
            }
            if current.total.is_some_and(|total| current.received == total) {
                received_full_ms.get_or_insert(elapsed_ms);
            }
            if current
                .total
                .is_some_and(|total| current.durable_bytes == total)
            {
                durable_full_ms.get_or_insert(elapsed_ms);
            }
            let sample = json!({"ms":elapsed_ms,"state":current.state,"received":current.received,"durable":current.durable_bytes,"streams":current.metrics.active_streams,"rate":current.metrics.useful_bytes_per_second,"eta":current.metrics.eta_seconds,"reason":current.metrics.reason});
            if samples.len() < 2048 {
                samples.push(sample);
            } else {
                dropped += 1;
                if current.state.is_terminal() {
                    *samples.last_mut().expect("bounded nonempty samples") = sample;
                }
            }
            if current.state.is_terminal() || current.state == JobState::Paused {
                return Ok(json!({
                    "status": if current.state == JobState::Completed { "passed" } else { "failed" },
                    "driver":"liquid-core-f3-h2", "protocol":if options.ca_cert.is_some() { "https-alpn" } else { "h2c-prior-knowledge" }, "policy":policy,
                    "job":current, "elapsed_ms":elapsed_ms, "accepted_ms":accepted_ms,
                    "observed_received_full_ms":received_full_ms, "observed_durable_full_ms":durable_full_ms, "observed_finalizing_ms":finalizing_ms,
                    "sample_interval_ms":250, "samples":samples, "dropped_samples":dropped, "peak_active_streams":peak_active_streams,
                    "cpu_ms":null, "rss_bytes":null,
                    "measurement_note":"Phases observed at 250 ms; CPU/RSS are measured by the external owned-process sampler. Negotiated ALPN is recorded independently by the fixture. No public H2 service claim."
                }));
            }
            if start.elapsed() >= Duration::from_secs(options.timeout) {
                return Err("transfer_timeout_shutdown_requested".into());
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    fn job(reply: Reply) -> Result<Job, String> {
        match reply {
            Reply::Job(job) => Ok(job),
            Reply::Error(error) => Err(error.to_string()),
            _ => Err("unexpected_service_reply".into()),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::validate_loopback;
        #[test]
        fn fixture_url_rejects_dns_remote_hosts_and_credentials_without_echoing_them() {
            assert!(validate_loopback("http://127.0.0.1:1234/file", false).is_ok());
            assert!(validate_loopback("http://[::1]:1234/file", false).is_ok());
            assert!(validate_loopback("https://127.0.0.1:1234/file", true).is_ok());
            assert!(validate_loopback("http://127.0.0.1:1234/file", true).is_err());
            for url in [
                "http://localhost/file",
                "https://127.0.0.1/file",
                "http://192.0.2.1/file",
                "http://x:fixture-secret@127.0.0.1/file",
            ] {
                let error = validate_loopback(url, false).unwrap_err();
                assert!(!error.contains("fixture-secret"));
            }
        }
    }
}
