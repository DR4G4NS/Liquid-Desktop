use super::*;
use crate::automation::{AutomationRequest::*, ConditionPolicy, FeedSpec, HookSpec};
const CONTAINS: Input = Input::new(
    "contains",
    InputKind::Text,
    false,
    "",
    "tools-automation-field-contains",
);
const PERIOD: Input = Input::new(
    "interval",
    InputKind::Number,
    true,
    "3600",
    "tools-automation-field-interval",
);
const ENABLED: Input = Input::new(
    "enabled",
    InputKind::Choice,
    true,
    "yes",
    "tools-automation-field-enabled",
)
.with_choices(&["yes", "no"]);
const ONPUB: Input = Input::new(
    "on-publication",
    InputKind::Choice,
    true,
    "no",
    "tools-automation-field-on-publication",
)
.with_choices(&["yes", "no"]);
const BYTES_OPT: Input = Input::new(
    "include-bytes",
    InputKind::Choice,
    true,
    "no",
    "tools-automation-field-include-bytes",
)
.with_choices(&["yes", "no"]);
const BATTERY: Input = Input::new(
    "battery-bps",
    InputKind::Number,
    false,
    "",
    "tools-automation-field-battery-bps",
);
const METERED: Input = Input::new(
    "metered-bps",
    InputKind::Number,
    false,
    "",
    "tools-automation-field-metered-bps",
);
const VOLUME: Input = Input::new(
    "volume",
    InputKind::Directory,
    false,
    "",
    "tools-automation-field-volume",
);
const DAYS: Input = Input::new(
    "days",
    InputKind::Number,
    true,
    "30",
    "tools-automation-field-days",
);
pub const TOOLS: &[Tool] = &[
    tool!(Automation, "feeds", "tools-automation-feeds", false, &[]),
    tool!(
        Automation,
        "feed-preview",
        "tools-automation-feed-preview",
        false,
        &[URL, CONTAINS]
    ),
    tool!(
        Automation,
        "feed-save",
        "tools-automation-feed-save",
        true,
        &[REQUEST, LABEL, URL, CONTAINS, DIRECTORY, PERIOD, ENABLED]
    ),
    tool!(
        Automation,
        "feed-items",
        "tools-automation-feed-items",
        false,
        &[ID]
    ),
    tool!(
        Automation,
        "feed-poll",
        "tools-automation-feed-poll",
        true,
        &[ID]
    ),
    tool!(
        Automation,
        "feed-remove",
        "tools-automation-feed-remove",
        true,
        &[ID]
    ),
    tool!(Automation, "hooks", "tools-automation-hooks", false, &[]),
    tool!(
        Automation,
        "hook-save",
        "tools-automation-hook-save",
        true,
        &[REQUEST, LABEL, URL, ACCOUNT_ID, ENABLED, ONPUB, BYTES_OPT]
    ),
    tool!(
        Automation,
        "hook-remove",
        "tools-automation-hook-remove",
        true,
        &[ID]
    ),
    tool!(
        Automation,
        "deliveries",
        "tools-automation-deliveries",
        false,
        &[]
    ),
    tool!(
        Automation,
        "conditions",
        "tools-automation-conditions",
        false,
        &[]
    ),
    tool!(
        Automation,
        "set-conditions",
        "tools-automation-set-conditions",
        true,
        &[BATTERY, METERED, VOLUME]
    ),
    tool!(Automation, "stats", "tools-automation-stats", false, &[]),
    tool!(
        Automation,
        "retention",
        "tools-automation-retention",
        true,
        &[DAYS]
    ),
    tool!(
        Automation,
        "export",
        "tools-automation-export",
        true,
        &[OUTPUT]
    ),
    tool!(
        Automation,
        "clear-stats",
        "tools-automation-clear-stats",
        true,
        &[]
    ),
];
pub fn command(id: &'static str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let key = || {
        if v.opt("request-id").is_some() {
            v.checked_uuid("request-id")
        } else {
            Ok(Uuid::new_v4())
        }
    };
    let yes = |key| v.get(key) == "yes";
    let rate = |key| v.opt(key).map(|_| v.checked_number::<u64>(key)).transpose();
    Ok(Command::Automation(match id {
        "feeds" => Feeds,
        "feed-preview" => FeedPreview {
            url: v.get("url").into(),
            contains: v.get("contains").into(),
        },
        "feed-save" => FeedSave {
            spec: FeedSpec {
                id: key()?,
                name: v.get("label").into(),
                url: v.get("url").into(),
                contains: v.get("contains").into(),
                directory: v.checked_path("directory")?,
                interval_seconds: v.checked_number("interval")?,
                enabled: yes("enabled"),
            },
        },
        "feed-items" => FeedItems {
            id: v.checked_uuid("id")?,
        },
        "feed-poll" => FeedPoll {
            id: v.checked_uuid("id")?,
        },
        "feed-remove" => FeedRemove {
            id: v.checked_uuid("id")?,
        },
        "hooks" => Hooks,
        "hook-save" => HookSave {
            spec: HookSpec {
                id: key()?,
                name: v.get("label").into(),
                endpoint: v.get("url").into(),
                account: v.checked_uuid("account")?,
                enabled: yes("enabled"),
                on_publication: yes("on-publication"),
                include_bytes: yes("include-bytes"),
            },
        },
        "hook-remove" => HookRemove {
            id: v.checked_uuid("id")?,
        },
        "deliveries" => Deliveries,
        "conditions" => Conditions,
        "set-conditions" => SetConditions {
            policy: ConditionPolicy {
                battery_bytes_per_second: rate("battery-bps")?,
                metered_bytes_per_second: rate("metered-bps")?,
                required_volume: v
                    .opt("volume")
                    .map(|_| v.checked_path("volume"))
                    .transpose()?,
            },
        },
        "stats" => Stats,
        "retention" => Retention {
            days: v.checked_number("days")?,
        },
        "export" => Export {
            path: v.checked_path("output")?,
        },
        "clear-stats" => ClearStats,
        _ => return Err(FormError::UnknownAutomation(id)),
    }))
}
