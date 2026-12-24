//! Version two handles public, independently verifiable browser offers.
//! No path, URL, credential, server header or free-form IPC error is echoed.
use super::{Binding, Client, Command, Reply, canonical_id};
use liquid_protocol::browser_capture::{CaptureAction, CaptureIdentity, CaptureOffer};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Operation {
    Hello {},
    Offer {
        url: String,
        filename: String,
        sha256: String,
        size: u64,
    },
    Start {
        browser_paused: bool,
    },
    Status {},
    Release {},
    Finish {},
}
#[derive(Deserialize)]
struct Frame {
    v: u32,
    request_id: String,
    binding_id: Option<String>,
    capture_id: Option<String>,
    browser_instance: Option<String>,
    download_id: Option<u64>,
    #[serde(flatten)]
    op: Operation,
}

fn error(id: &str, code: &str, outcome: &str, action: &str) -> Value {
    json!({"v":2,"request_id":id,"result":"error","code":code,"outcome":outcome,"action":action})
}

pub(super) async fn dispatch(
    client: &Client,
    binding: &Binding,
    bytes: &[u8],
) -> Result<Value, &'static str> {
    let frame: Frame = serde_json::from_slice(bytes).map_err(|_| "invalid_request")?;
    let id = &frame.request_id;
    if frame.v != 2 || canonical_id(id).is_none() {
        return Ok(error(
            "",
            "invalid_request",
            "not_dispatched",
            "correct_input",
        ));
    }
    if matches!(frame.op, Operation::Hello {}) {
        if frame.binding_id.is_some()
            || frame.capture_id.is_some()
            || frame.browser_instance.is_some()
            || frame.download_id.is_some()
        {
            return Ok(error(
                id,
                "invalid_request",
                "not_dispatched",
                "correct_input",
            ));
        }
        return Ok(match client.call(Command::GetProfileControl).await {
            Ok(Reply::ProfileControl(_)) => {
                json!({"v":2,"request_id":id,"result":"hello","binding_id":binding.binding_id,"automatic_takeover":true})
            }
            _ => error(id, "daemon_unavailable", "not_dispatched", "open_liquid"),
        });
    }
    if frame.binding_id.as_deref() != Some(&binding.binding_id) {
        return Ok(error(
            id,
            "binding_mismatch",
            "not_dispatched",
            "reconcile_binding",
        ));
    }
    let Some(capture_id) = frame.capture_id.as_deref().and_then(canonical_id) else {
        return Ok(error(
            id,
            "invalid_request",
            "not_dispatched",
            "correct_input",
        ));
    };
    let Some(browser_instance) = frame.browser_instance.as_deref().and_then(canonical_id) else {
        return Ok(error(
            id,
            "invalid_request",
            "not_dispatched",
            "correct_input",
        ));
    };
    let Some(download_id) = frame.download_id else {
        return Ok(error(
            id,
            "invalid_request",
            "not_dispatched",
            "correct_input",
        ));
    };
    let identity = CaptureIdentity {
        binding_id: canonical_id(&binding.binding_id).ok_or("binding_invalid")?,
        capture_id,
        browser_instance,
        download_id,
    };
    if !identity.valid() {
        return Ok(error(
            id,
            "invalid_request",
            "not_dispatched",
            "correct_input",
        ));
    }
    let action = match frame.op {
        Operation::Hello {} => unreachable!(),
        Operation::Offer {
            url,
            filename,
            sha256,
            size,
        } => CaptureAction::Offer {
            offer: CaptureOffer {
                url,
                directory: binding.intake_directory.clone(),
                filename,
                sha256,
                size,
            },
        },
        Operation::Start { browser_paused } => CaptureAction::Start { browser_paused },
        Operation::Status {} => CaptureAction::Status,
        Operation::Release {} => CaptureAction::Release,
        Operation::Finish {} => CaptureAction::Finish,
    };
    Ok(
        match client
            .call(Command::BrowserCapture {
                identity: identity.clone(),
                action,
            })
            .await
        {
            Ok(Reply::BrowserCapture(s)) if s.identity == identity => json!({
            "v":2,"request_id":id,"result":"takeover","binding_id":identity.binding_id,
            "capture_id":capture_id,"browser_instance":browser_instance,"download_id":download_id,
            "phase":s.phase,"job":s.job}),
            Ok(Reply::Error(p))
                if matches!(
                    p.code.as_str(),
                    "capture_invalid"
                        | "capture_conflict"
                        | "capture_capacity"
                        | "storage_quota_exceeded"
                        | "recovering"
                ) =>
            {
                error(id, &p.code, "rejected", "review_in_liquid")
            }
            _ => error(id, "outcome_unknown", "unknown", "retry_same_capture"),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::Frame;
    #[test]
    fn refuses_arbitrary_fields_control_headers_and_forged_directories() {
        for key in ["headers", "cookie", "directory", "job_id", "method"] {
            let invalid = serde_json::json!({"v":2,"request_id":"x","op":"offer","url":"https://example.test/f","size":32,"sha256":"fake","filename":"f",key:"forged"});
            assert!(serde_json::from_value::<Frame>(invalid).is_err(), "{key}");
        }
        for op in ["hello", "status", "release", "finish"] {
            let extra = serde_json::json!({"v":2,"request_id":"x","op":op,"headers":{"Cookie":"test-only"}});
            assert!(serde_json::from_value::<Frame>(extra).is_err(), "{op}");
        }
        assert!(serde_json::from_str::<Frame>(r#"{"v":2,"request_id":"x","op":"start"}"#).is_err());
    }
}
