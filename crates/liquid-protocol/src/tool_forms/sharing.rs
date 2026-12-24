use super::*;
use crate::sharing::SharingRequest as R;
const BIND: Input = Input::new(
    "address",
    InputKind::Text,
    true,
    "127.0.0.1:0",
    "tools-sharing-field-bind",
);
const ADDR: Input = Input::new(
    "address",
    InputKind::Text,
    true,
    "",
    "tools-sharing-field-addr",
);
const OPTADDR: Input = Input::new(
    "address",
    InputKind::Text,
    false,
    "",
    "tools-sharing-field-optaddr",
);
const ADVERTISE: Input = Input::new(
    "discovery",
    InputKind::Choice,
    true,
    "off",
    "tools-sharing-field-advertise",
)
.with_choices(&["off", "on"]);
const IFACE: Input = Input::new(
    "interface",
    InputKind::Text,
    true,
    "127.0.0.1",
    "tools-sharing-field-iface",
);
const FP: Input = Input::new(
    "fingerprint",
    InputKind::Text,
    true,
    "",
    "tools-sharing-field-fp",
);
const LABEL: Input = Input::new(
    "label",
    InputKind::Text,
    true,
    "",
    "tools-sharing-field-label",
);
const FILE: Input = Input::new(
    "file",
    InputKind::File,
    true,
    "",
    "tools-sharing-field-file",
);
const OUTPUT: Input = Input::new(
    "output",
    InputKind::File,
    true,
    "",
    "tools-sharing-field-output",
);
const ID: Input = Input::new("id", InputKind::Text, true, "", "tools-sharing-field-id");
const REQUEST: Input = Input::new(
    "id",
    InputKind::Text,
    false,
    "",
    "tools-sharing-field-request",
);
const GRANT: Input = Input::new(
    "grant",
    InputKind::Text,
    true,
    "",
    "tools-sharing-field-grant",
);
const TTL: Input = Input::new(
    "ttl-seconds",
    InputKind::Number,
    true,
    "3600",
    "tools-sharing-field-ttl",
);
const REVIEW: Input = Input::new(
    "review",
    InputKind::Text,
    true,
    "",
    "tools-sharing-field-review",
);
const DIRECTORY: Input = Input::new(
    "directory",
    InputKind::Directory,
    true,
    "",
    "tools-sharing-field-directory",
);
pub const TOOLS: &[Tool] = &[
    tool!(
        Sharing,
        "preview-folder",
        "tools-sharing-op-preview-folder",
        false,
        &[FP, DIRECTORY, TTL]
    ),
    tool!(
        Sharing,
        "grant-folder",
        "tools-sharing-op-grant-folder",
        true,
        &[REVIEW]
    ),
    tool!(
        Sharing,
        "revoke-folder",
        "tools-sharing-op-revoke-folder",
        true,
        &[REVIEW]
    ),
    tool!(
        Sharing,
        "save-as",
        "tools-sharing-op-save-as",
        true,
        &[ID, OUTPUT]
    ),
    tool!(
        Sharing,
        "original-link",
        "tools-sharing-op-original",
        true,
        &[Input::new(
            "artifact",
            InputKind::Text,
            true,
            "",
            "tools-sharing-field-artifact"
        )]
    ),
    tool!(Sharing, "status", "tools-sharing-op-status", false, &[]),
    tool!(
        Sharing,
        "listen",
        "tools-sharing-op-listen",
        true,
        &[BIND, ADVERTISE]
    ),
    tool!(Sharing, "stop", "tools-sharing-op-stop", true, &[]),
    tool!(
        Sharing,
        "nearby",
        "tools-sharing-op-nearby",
        false,
        &[IFACE]
    ),
    tool!(
        Sharing,
        "discover",
        "tools-sharing-op-discover",
        false,
        &[ADDR]
    ),
    tool!(
        Sharing,
        "pair",
        "tools-sharing-op-pair",
        true,
        &[FP, LABEL, OPTADDR]
    ),
    tool!(Sharing, "peers", "tools-sharing-op-peers", false, &[]),
    tool!(Sharing, "unpair", "tools-sharing-op-unpair", true, &[FP]),
    tool!(
        Sharing,
        "grant",
        "tools-sharing-op-grant",
        true,
        &[FP, FILE, TTL, REQUEST]
    ),
    tool!(Sharing, "grants", "tools-sharing-op-grants", false, &[]),
    tool!(Sharing, "revoke", "tools-sharing-op-revoke", true, &[ID]),
    tool!(Sharing, "offers", "tools-sharing-op-offers", false, &[FP]),
    tool!(
        Sharing,
        "receive",
        "tools-sharing-op-receive",
        true,
        &[FP, GRANT, OUTPUT, REQUEST]
    ),
    tool!(
        Sharing,
        "transfers",
        "tools-sharing-op-transfers",
        false,
        &[]
    ),
    tool!(Sharing, "pause", "tools-sharing-op-pause", true, &[ID]),
    tool!(Sharing, "resume", "tools-sharing-op-resume", true, &[ID]),
    tool!(Sharing, "retire", "tools-sharing-op-retire", true, &[ID]),
];
pub fn command(id: &'static str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let fp = || v.get("fingerprint").trim().to_ascii_lowercase();
    let request = || {
        v.opt("id")
            .map(|s| s.parse().map_err(|_| FormError::RequestId))
            .transpose()
            .map(|s| s.unwrap_or_else(Uuid::new_v4))
    };
    let address = || v.get("address").parse().map_err(|_| FormError::BindAddress);
    Ok(Command::Sharing(match id {
        "preview-folder" => R::PreviewFolder {
            fingerprint: fp(),
            directory: v.checked_path("directory")?,
            ttl_seconds: v.checked_number("ttl-seconds")?,
        },
        "grant-folder" => R::GrantFolder {
            review: v.checked_uuid("review")?,
        },
        "revoke-folder" => R::RevokeFolder {
            review: v.checked_uuid("review")?,
        },
        "original-link" => R::OriginalLink {
            artifact: v.checked_uuid("artifact")?,
        },
        "status" => R::Status,
        "stop" => R::Stop,
        "peers" => R::Peers,
        "grants" => R::Grants,
        "transfers" => R::Transfers,
        "listen" => R::Listen {
            address: address()?,
            discovery: match v.get("discovery") {
                "on" => true,
                "off" => false,
                _ => return Err(FormError::DiscoveryToggle),
            },
        },
        "nearby" => R::Nearby {
            interface: v.checked_number("interface")?,
        },
        "discover" => R::Discover {
            address: address()?,
        },
        "pair" => R::Pair {
            fingerprint: fp(),
            label: v.get("label").to_owned(),
            address: v.opt("address").map(|_| address()).transpose()?,
        },
        "unpair" => R::Unpair { fingerprint: fp() },
        "grant" => R::Grant {
            id: request()?,
            fingerprint: fp(),
            file: v.checked_path("file")?,
            ttl_seconds: v.checked_number("ttl-seconds")?,
        },
        "revoke" => R::Revoke {
            id: v.checked_uuid("id")?,
        },
        "offers" => R::Offers { fingerprint: fp() },
        "receive" => R::Receive {
            id: request()?,
            fingerprint: fp(),
            grant: v.checked_uuid("grant")?,
            output: v.checked_path("output")?,
        },
        "save-as" => R::SaveAs {
            id: v.checked_uuid("id")?,
            output: v.checked_path("output")?,
        },
        "resume" => R::Resume {
            id: v.checked_uuid("id")?,
        },
        "pause" => R::Pause {
            id: v.checked_uuid("id")?,
        },
        "retire" => R::Retire {
            id: v.checked_uuid("id")?,
        },
        _ => return Err(FormError::UnknownSharing),
    }))
}
