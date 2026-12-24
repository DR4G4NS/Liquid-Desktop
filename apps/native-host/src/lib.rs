#![cfg(any(target_os = "linux", target_os = "macos", windows))]

pub mod binding;
mod takeover;
#[cfg(unix)]
mod transport;
#[cfg(windows)]
#[path = "windows_transport.rs"]
mod transport;

use binding::{BATCH_NAME, Binding};
use liquid_protocol::{Command, PROTOCOL_VERSION, Reply, client::Client};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;

const TEXT_BYTES: usize = 49152;
const LINE_BYTES: usize = 8192;
const ENTRIES: usize = liquid_protocol::batch::MAX_BATCH_ENTRIES;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Hello {
        v: u32,
        request_id: String,
    },
    PrepareLinks {
        v: u32,
        request_id: String,
        binding_id: String,
        capture_id: String,
        text: String,
    },
}

fn canonical_id(input: &str) -> Option<Uuid> {
    let id = Uuid::parse_str(input).ok()?;
    (!id.is_nil() && id.to_string() == input).then_some(id)
}

fn valid_text(text: &str) -> Result<(), &'static str> {
    if text.len() > TEXT_BYTES {
        return Err("capacity_exceeded");
    }
    let mut count = 0;
    for line in text.split_inclusive('\n') {
        let line = if let Some(s) = line.strip_suffix('\n') {
            s.strip_suffix('\r').unwrap_or(s)
        } else {
            line
        };
        if line.len() > LINE_BYTES {
            return Err("capacity_exceeded");
        }
        if line.chars().any(char::is_control) {
            return Err("invalid_request");
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        count += 1;
        if count > ENTRIES {
            return Err("capacity_exceeded");
        }
        let url = url::Url::parse(line).map_err(|_| "unsupported_source")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("unsupported_source");
        }
    }
    if count == 0 {
        return Err("invalid_request");
    }
    Ok(())
}

fn error(id: &str, code: &str, outcome: &str, action: &str) -> Value {
    json!({"v":1,"request_id":id,"result":"error","code":code,"outcome":outcome,"action":action})
}
fn local_error(id: &str, code: &str) -> Value {
    error(
        id,
        code,
        "not_dispatched",
        if code == "binding_mismatch" {
            "reconcile_binding"
        } else {
            "correct_input"
        },
    )
}

async fn handle(client: &Client, binding: &Binding, request: Request) -> Value {
    let (v, id) = match &request {
        Request::Hello { v, request_id } | Request::PrepareLinks { v, request_id, .. } => {
            (*v, request_id.clone())
        }
    };
    if canonical_id(&id).is_none() {
        return local_error("", "invalid_request");
    }
    if v != 1 {
        return local_error(&id, "unsupported_version");
    }
    let (capture, command) = match request {
        Request::Hello { .. } => (None, Command::GetProfileControl),
        Request::PrepareLinks {
            binding_id,
            capture_id,
            text,
            ..
        } => {
            if binding_id != binding.binding_id {
                return local_error(&id, "binding_mismatch");
            }
            let Some(key) = canonical_id(&capture_id) else {
                return local_error(&id, "invalid_request");
            };
            if let Err(code) = valid_text(&text) {
                return local_error(&id, code);
            }
            (
                Some(key),
                Command::CreateBatch {
                    text,
                    directory: binding.intake_directory.clone(),
                    name: BATCH_NAME.into(),
                    idempotency_key: key,
                },
            )
        }
    };
    match (capture, client.call(command).await) {
        (None, Ok(Reply::ProfileControl(_))) => json!({
            "v":1,"request_id":id,"result":"hello","binding_id":binding.binding_id,"daemon":"ready",
            "ipc_version":PROTOCOL_VERSION,
            "capabilities":{"prepare_links":true,"automatic_takeover":false,"transfer_start":false,"session_transfer":false,"private_context":false},
            "limits":{"frame_bytes":transport::MAX_FRAME,"text_bytes":TEXT_BYTES,"entries":ENTRIES,"line_bytes":LINE_BYTES}
        }),
        (Some(key), Ok(Reply::Batch(b)))
            if b.revision > 0
                && !b.id.is_nil()
                && !b.entries.is_empty()
                && b.projections_valid() =>
        {
            json!({
                "v":1,"request_id":id,"result":"review_record","capture_id":key,"batch_id":b.id,"revision":b.revision,
                "entries":b.entries.len(),"accepted_entries":b.entries.iter().filter(|e| e.job_id.is_some()).count(),
                "invalid_entries":b.entries.iter().filter(|e|e.job_id.is_none() && e.problem.is_some()).count(),
                "durable":true,"next_action":"review_in_liquid"
            })
        }
        (_, Ok(Reply::Error(p))) => {
            let code = match p.code.as_str() {
                "idempotency_conflict" => "idempotency_conflict",
                "batch_removed" => "batch_removed",
                "batch_limit" | "batch_capacity" | "storage_quota_exceeded" => "capacity_exceeded",
                // Errors for which the daemon does not guarantee rollback must
                // retain the saved intent and be reconciled with the same ID.
                _ if capture.is_some() => {
                    return error(&id, "outcome_unknown", "unknown", "retry_same_capture");
                }
                _ => "daemon_rejected",
            };
            error(&id, code, "rejected", "review_in_liquid")
        }
        (None, _) => error(&id, "daemon_unavailable", "not_dispatched", "open_liquid"),
        (Some(_), _) => error(&id, "outcome_unknown", "unknown", "retry_same_capture"),
    }
}

pub fn run() -> Result<(), &'static str> {
    let binding = Binding::load()?;
    let args = std::env::args_os().skip(1).take(3).collect::<Vec<_>>();
    if !binding.accepts(&args) {
        return Err("origin_mismatch");
    }
    let pipes = transport::Pipes::stdio().map_err(|_| "native_pipes_required")?;
    serve(binding, pipes)
}

fn serve(binding: Binding, mut pipes: transport::Pipes) -> Result<(), &'static str> {
    let client = Client::new(binding.profile.clone()).map_err(|_| "binding_invalid")?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(2)
        .build()
        .map_err(|_| "host_unavailable")?;
    let result = (|| {
        while let Some(bytes) = pipes.next().map_err(|_| "invalid_or_timed_out_frame")? {
            #[derive(Deserialize)]
            struct Version {
                v: u32,
            }
            let version: Version = serde_json::from_slice(&bytes).map_err(|_| "invalid_request")?;
            let reply = if version.v == 2 {
                runtime.block_on(takeover::dispatch(&client, &binding, &bytes))?
            } else {
                let request: Request =
                    serde_json::from_slice(&bytes).map_err(|_| "invalid_request")?;
                runtime.block_on(handle(&client, &binding, request))
            };
            // reply contains only constants, UUIDs and numbers. No user text,
            // path, Problem or raw daemon payload reaches serialization.
            let close = matches!(
                reply["code"].as_str(),
                Some("daemon_unavailable" | "outcome_unknown")
            );
            pipes
                .send(&serde_json::to_vec(&reply).map_err(|_| "invalid_response")?)
                .map_err(|_| "output_unavailable")?;
            if close {
                break;
            }
        }
        Ok(())
    })();
    runtime.shutdown_timeout(Duration::from_secs(1));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the test binary can supply its own pipes. The production entry
    /// always loads the registered binding before it even opens stdio.
    #[test]
    #[ignore = "requires scripts/qa-extension-native.cjs and its isolated daemon"]
    fn packaged_extension_over_native_pipes() {
        use std::env;
        use std::path::PathBuf;
        use std::process::{Command, Stdio};
        let home = PathBuf::from(env::var_os("LIQUID_DATA_DIR").unwrap());
        assert!(home.is_absolute());
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("liquid-extension-qa-")
        );
        let target = env::var("LIQUID_EXTENSION_QA_TARGET").unwrap();
        assert!(matches!(target.as_str(), "chromium" | "firefox"));
        let profile = format!("extension-qa-{target}");
        let intake = home.join(format!("{target}-downloads"));
        let profile_dir = home.join("profiles").join(&profile);
        assert!(profile_dir.join("state.sqlite").is_file());
        assert!(intake.is_dir());

        #[cfg(windows)]
        let binding = {
            use liquid_protocol::browser_integration::windows_package;
            // Exercise the installer's DPAPI round-trip without applying the plan.
            let host = PathBuf::from(env::var_os("LIQUID_EXTENSION_QA_BIN").unwrap())
                .join("liquid-native-host.exe");
            let plan = windows_package::review(&profile, &intake, &host).unwrap();
            let hex = plan["registry"]["values"][0]["hex"].as_str().unwrap();
            let bytes: Vec<_> = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect();
            windows_package::open_binding(&bytes).unwrap()
        };
        #[cfg(unix)]
        let binding = {
            let ids: Value = serde_json::from_str(include_str!(
                "../../browser-extension/development-identity.json"
            ))
            .unwrap();
            let mut record = Binding {
                v: 1,
                binding_id: String::new(),
                profile: profile.clone(),
                profile_directory: profile_dir.clone(),
                intake_directory: intake.clone(),
                chromium_origin: ids["chromium_origin"].as_str().unwrap().into(),
                firefox_addon_id: ids["firefox_addon_id"].as_str().unwrap().into(),
                firefox_manifest_path: home.join("firefox.json"),
            };
            record.binding_id = record.fingerprint().unwrap();
            record
        };
        assert!(binding.valid());
        assert_eq!(binding.profile_directory, profile_dir);
        assert_eq!(binding.intake_directory, intake);
        let argv = if target == "firefox" {
            vec![
                binding.firefox_manifest_path.clone().into_os_string(),
                env::var_os("LIQUID_EXTENSION_QA_ID").unwrap(),
            ]
        } else {
            vec![
                env::var_os("LIQUID_EXTENSION_QA_ID").unwrap(),
                #[cfg(windows)]
                "--parent-window=0".into(),
            ]
        };
        assert!(binding.accepts(&argv));
        let script =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/qa-extension-native.cjs");
        let mut peer = Command::new(env::var_os("LIQUID_EXTENSION_QA_NODE").unwrap())
            .arg(script)
            .arg("--peer")
            .arg(&binding.binding_id)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let pipes = transport::Pipes::open(peer.stdout.take().unwrap(), peer.stdin.take().unwrap())
            .unwrap();
        let result = serve(binding, pipes);
        if result.is_err() {
            let _ = peer.kill();
        }
        let status = peer.wait().unwrap();
        assert_eq!(result, Ok(()));
        assert!(status.success());
    }
    #[test]
    fn literal_lines_have_independent_limits_before_trimming() {
        assert!(valid_text("  https://example.test/日?q=%2F&x=y  \r\n\n").is_ok());
        let line = format!("https://a/{}", "x".repeat(LINE_BYTES - 10));
        assert_eq!(line.len(), LINE_BYTES);
        assert!(valid_text(&line).is_ok());
        assert!(valid_text(&format!(" {line}")).is_err());
        assert!(valid_text(&"https://a/\n".repeat(ENTRIES)).is_ok());
        assert!(valid_text(&"https://a/\n".repeat(ENTRIES + 1)).is_err());
        for invalid in [
            "file:///a",
            "https://u:p@a/",
            "\thttps://a/",
            "https://a/\r",
            "\n\n",
        ] {
            assert!(valid_text(invalid).is_err());
        }
    }
    #[test]
    fn strict_messages_reject_duplicate_fields_and_arbitrary_ipc() {
        for raw in [
            r#"{"op":"hello","v":1,"v":1,"request_id":"x"}"#,
            r#"{"op":"hello","v":1,"request_id":"x","text":"secret"}"#,
            r#"{"op":"start","v":1,"request_id":"x"}"#,
            r#"{"op":"hello","request_id":"x","op":"hello","v":1}"#,
        ] {
            assert!(serde_json::from_str::<Request>(raw).is_err());
        }
        let id = Uuid::new_v4().to_string();
        assert!(canonical_id(&id).is_some());
        assert!(canonical_id(&id.replace('-', "")).is_none());
        assert!(canonical_id(&Uuid::nil().to_string()).is_none());
    }
}
