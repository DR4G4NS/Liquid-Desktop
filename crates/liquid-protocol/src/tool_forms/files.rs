use super::*;
use crate::file_transfers::{FileSource, FileTransferRequest as F};

const USERNAME: Input = Input::new(
    "username",
    InputKind::Text,
    false,
    "",
    "tools-files-username",
);
const PIN: Input = Input::new("host-pin", InputKind::Text, false, "", "tools-files-pin");
const KEY: Input = Input::new("ssh-key", InputKind::File, false, "", "tools-files-key");
const CA: Input = Input::new("ca-file", InputKind::File, false, "", "tools-files-ca");
const TLS: Input = Input::new(
    "tls-mode",
    InputKind::Choice,
    false,
    "implicit",
    "tools-files-tls",
)
.with_choices(&["implicit", "explicit"]);
const MAX: Input = Input::new(
    "max-bytes",
    InputKind::Number,
    true,
    "1073741824",
    "tools-files-max",
);
pub const TOOLS: &[Tool] = &[
    tool!(Files, "list", "tools-files-list", false, &[]),
    tool!(
        Files,
        "start",
        "tools-files-start",
        true,
        &[
            URL, OUTPUT, OPT_HASH, USERNAME, ACCOUNT, PIN, KEY, CA, TLS, MAX, REQUEST
        ]
    ),
    tool!(Files, "status", "tools-files-status", false, &[ID]),
    tool!(Files, "pause", "tools-files-pause", true, &[ID]),
    tool!(Files, "resume", "tools-files-resume", true, &[ID]),
    tool!(Files, "restart", "tools-files-restart", true, &[ID]),
    tool!(Files, "retire", "tools-files-retire", true, &[ID]),
    tool!(
        Files,
        "capabilities",
        "tools-files-capabilities",
        false,
        &[]
    ),
];
pub fn command(id: &'static str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let request = match id {
        "capabilities" => F::Capabilities,
        "list" => F::List,
        "status" => F::Status {
            id: v.checked_uuid("id")?,
        },
        "pause" => F::Pause {
            id: v.checked_uuid("id")?,
        },
        "resume" => F::Resume {
            id: v.checked_uuid("id")?,
        },
        "restart" => F::Restart {
            id: v.checked_uuid("id")?,
        },
        "retire" => F::Retire {
            id: v.checked_uuid("id")?,
        },
        "start" => {
            let opt_path = |id| v.opt(id).map(|_| v.checked_path(id)).transpose();
            let explicit_tls = match v.get("tls-mode") {
                "" | "implicit" => false,
                "explicit" => true,
                _ => return Err(FormError::TlsMode),
            };
            F::Start {
                request_id: if v.opt("request-id").is_some() {
                    v.checked_uuid("request-id")?
                } else {
                    Uuid::new_v4()
                },
                source: Box::new(FileSource {
                    url: v.get("url").into(),
                    username: v.opt("username"),
                    account: v
                        .opt("account")
                        .map(|_| v.checked_uuid("account"))
                        .transpose()?,
                    ssh_host_sha256: v.opt("host-pin"),
                    ssh_key: opt_path("ssh-key")?,
                    ca_file: opt_path("ca-file")?,
                    explicit_tls,
                }),
                output: v.checked_path("output")?,
                expected_sha256: v.opt("sha256"),
                max_bytes: v.checked_number("max-bytes")?,
            }
        }
        _ => return Err(FormError::UnknownFile),
    };
    Ok(Command::FileTransfer(request))
}
