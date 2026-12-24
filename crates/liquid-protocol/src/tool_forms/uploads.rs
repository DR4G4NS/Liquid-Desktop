use super::*;
use crate::uploads::{Backend, Destination, UploadRequest as U};
const REQUEST_ID: Input = Input::new(
    "request-id",
    InputKind::Text,
    false,
    "",
    "tools-uploads-field-request-id",
);
const LABEL: Input = Input::new(
    "label",
    InputKind::Text,
    true,
    "",
    "tools-uploads-field-label",
);
const BACKEND: Input = Input::new(
    "backend",
    InputKind::Choice,
    true,
    "webdav",
    "tools-uploads-field-backend",
)
.with_choices(&["webdav", "s3"]);
const BASE: Input = Input::new(
    "base",
    InputKind::Text,
    true,
    "",
    "tools-uploads-field-base",
);
const ACCOUNT: Input = Input::new(
    "account",
    InputKind::Text,
    true,
    "",
    "tools-uploads-field-account",
);
const USERNAME: Input = Input::new(
    "username",
    InputKind::Text,
    true,
    "",
    "tools-uploads-field-username",
);
const REGION: Input = Input::new(
    "region",
    InputKind::Text,
    false,
    "",
    "tools-uploads-field-region",
);
const ALLOW_LINKS: Input = Input::new(
    "allow-links",
    InputKind::Choice,
    true,
    "no",
    "tools-uploads-field-allow-links",
)
.with_choices(&["no", "yes"]);
const SOURCE: Input = Input::new(
    "source",
    InputKind::File,
    true,
    "",
    "tools-uploads-field-source",
);
const KEY: Input = Input::new("key", InputKind::Text, true, "", "tools-uploads-field-key");
const SHA256: Input = Input::new(
    "sha256",
    InputKind::Text,
    false,
    "",
    "tools-uploads-field-sha256",
);
const ID: Input = Input::new("id", InputKind::Text, true, "", "tools-uploads-field-id");
const DESTINATION: Input = Input::new(
    "destination",
    InputKind::Text,
    true,
    "",
    "tools-uploads-field-destination",
);
const EXPIRES_SECONDS: Input = Input::new(
    "expires-seconds",
    InputKind::Number,
    true,
    "3600",
    "tools-uploads-field-expires-seconds",
);
pub const TOOLS: &[Tool] = &[
    tool!(
        Uploads,
        "destinations",
        "tools-uploads-op-destinations",
        false,
        &[]
    ),
    tool!(
        Uploads,
        "add-destination",
        "tools-uploads-op-add-destination",
        true,
        &[
            REQUEST_ID,
            LABEL,
            BACKEND,
            BASE,
            ACCOUNT,
            USERNAME,
            REGION,
            ALLOW_LINKS
        ]
    ),
    tool!(
        Uploads,
        "remove-destination",
        "tools-uploads-op-remove-destination",
        true,
        &[ID]
    ),
    tool!(
        Uploads,
        "start",
        "tools-uploads-op-start",
        true,
        &[DESTINATION, SOURCE, KEY, SHA256, REQUEST_ID]
    ),
    tool!(Uploads, "jobs", "tools-uploads-op-jobs", false, &[]),
    tool!(Uploads, "status", "tools-uploads-op-status", false, &[ID]),
    tool!(Uploads, "pause", "tools-uploads-op-pause", false, &[ID]),
    tool!(Uploads, "resume", "tools-uploads-op-resume", false, &[ID]),
    tool!(Uploads, "abort", "tools-uploads-op-abort", true, &[ID]),
    tool!(
        Uploads,
        "confirm-remote",
        "tools-uploads-op-confirm-remote",
        true,
        &[ID]
    ),
    tool!(Uploads, "retire", "tools-uploads-op-retire", true, &[ID]),
    tool!(
        Uploads,
        "publish-link",
        "tools-uploads-op-publish-link",
        true,
        &[ID, EXPIRES_SECONDS, REQUEST_ID]
    ),
    tool!(Uploads, "links", "tools-uploads-op-links", false, &[]),
    tool!(
        Uploads,
        "reveal-link",
        "tools-uploads-op-reveal-link",
        true,
        &[ID]
    ),
    tool!(
        Uploads,
        "revoke-link",
        "tools-uploads-op-revoke-link",
        true,
        &[ID]
    ),
];
pub fn command(id: &'static str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let req = || {
        v.opt("request-id")
            .map(|_| v.checked_uuid("request-id"))
            .transpose()
            .map(|id| id.unwrap_or_else(Uuid::new_v4))
    };
    Ok(Command::Upload(match id {
        "destinations" => U::Destinations,
        "jobs" => U::Jobs,
        "links" => U::Links,
        "add-destination" => U::AddDestination {
            destination: Destination {
                id: req()?,
                label: v.get("label").into(),
                backend: match v.get("backend") {
                    "s3" => Backend::S3,
                    "webdav" => Backend::Webdav,
                    _ => return Err(FormError::UploadKind),
                },
                base: v.get("base").into(),
                account: v.checked_uuid("account")?,
                username: v.get("username").into(),
                region: v.opt("region"),
                allow_links: match v.get("allow-links") {
                    "yes" => true,
                    "no" => false,
                    _ => return Err(FormError::YesNo),
                },
            },
        },
        "start" => U::Start {
            request_id: req()?,
            destination: v.checked_uuid("destination")?,
            source: v.checked_path("source")?,
            key: v.get("key").into(),
            expected_sha256: v.opt("sha256"),
        },
        "status" => U::Status {
            id: v.checked_uuid("id")?,
        },
        "pause" => U::Pause {
            id: v.checked_uuid("id")?,
        },
        "resume" => U::Resume {
            id: v.checked_uuid("id")?,
        },
        "abort" => U::Abort {
            id: v.checked_uuid("id")?,
        },
        "retire" => U::Retire {
            id: v.checked_uuid("id")?,
        },
        "confirm-remote" => U::ConfirmRemote {
            id: v.checked_uuid("id")?,
        },
        "remove-destination" => U::RemoveDestination {
            id: v.checked_uuid("id")?,
        },
        "publish-link" => U::PublishLink {
            request_id: req()?,
            upload: v.checked_uuid("id")?,
            expires_seconds: v.checked_number("expires-seconds")?,
        },
        "revoke-link" => U::RevokeLink {
            id: v.checked_uuid("id")?,
        },
        "reveal-link" => U::RevealLink {
            id: v.checked_uuid("id")?,
        },
        _ => return Err(FormError::UnknownUpload(id)),
    }))
}
