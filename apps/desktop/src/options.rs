//! Native form drafts. Parsing and shared protocol validation stay separate
//! from rendering; no network, persistence, or transfer policy runs here.
use gpui_kit::{App, AppContext, Entity, Window, component::input::InputState};
use liquid_protocol::{GlobalLimits, TransferMode, TransferPolicy, Uuid};

use crate::locale::Language;

pub fn input(value: String, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(window, cx);
        state.set_value(value, window, cx);
        state
    })
}

pub struct PolicyDraft {
    pub mode: TransferMode,
    pub streams: Entity<InputState>,
    pub rate: Entity<InputState>,
}

/// Client editor values can be copied without resolving inheritance or
/// discarding an incomplete edit during a multiline Add paste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyValues {
    pub mode: TransferMode,
    pub streams: String,
    pub rate: String,
}
impl PolicyValues {
    pub fn from_policy(policy: &TransferPolicy) -> Self {
        Self {
            mode: policy.mode,
            streams: policy.max_streams.to_string(),
            rate: policy
                .bytes_per_second
                .map(|n| n.to_string())
                .unwrap_or_default(),
        }
    }
}

impl PolicyDraft {
    pub fn values(&self, cx: &App) -> PolicyValues {
        PolicyValues {
            mode: self.mode,
            streams: self.streams.read(cx).value().to_string(),
            rate: self.rate.read(cx).value().to_string(),
        }
    }
    pub fn set_values(&mut self, values: PolicyValues, window: &mut Window, cx: &mut App) {
        self.mode = values.mode;
        self.streams
            .update(cx, |state, cx| state.set_value(values.streams, window, cx));
        self.rate
            .update(cx, |state, cx| state.set_value(values.rate, window, cx));
    }
    pub fn new(policy: &TransferPolicy, window: &mut Window, cx: &mut App) -> Self {
        Self {
            mode: policy.mode,
            streams: input(policy.max_streams.to_string(), window, cx),
            rate: input(
                policy
                    .bytes_per_second
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                window,
                cx,
            ),
        }
    }

    pub fn read(&self, cx: &App) -> Result<TransferPolicy, ()> {
        parse_policy(
            self.mode,
            &self.streams.read(cx).value(),
            &self.rate.read(cx).value(),
        )
    }
}

pub struct LimitsDraft {
    pub active_jobs: Entity<InputState>,
    pub global_streams: Entity<InputState>,
    pub host_streams: Entity<InputState>,
    pub writers: Entity<InputState>,
    pub global_rate: Entity<InputState>,
    pub host_rate: Entity<InputState>,
}

impl LimitsDraft {
    pub fn new(limits: &GlobalLimits, window: &mut Window, cx: &mut App) -> Self {
        Self {
            active_jobs: input(limits.active_jobs.to_string(), window, cx),
            global_streams: input(limits.global_streams.to_string(), window, cx),
            host_streams: input(limits.host_streams.to_string(), window, cx),
            writers: input(limits.volume_writers.to_string(), window, cx),
            global_rate: input(
                limits
                    .global_bytes_per_second
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                window,
                cx,
            ),
            host_rate: input(
                limits
                    .host_bytes_per_second
                    .map(|n| n.to_string())
                    .unwrap_or_default(),
                window,
                cx,
            ),
        }
    }

    pub fn read(&self, cx: &App) -> Result<GlobalLimits, ()> {
        let limits = GlobalLimits {
            active_jobs: count(&self.active_jobs.read(cx).value())?,
            global_streams: count(&self.global_streams.read(cx).value())?,
            host_streams: count(&self.host_streams.read(cx).value())?,
            volume_writers: count(&self.writers.read(cx).value())?,
            global_bytes_per_second: rate(&self.global_rate.read(cx).value())?,
            host_bytes_per_second: rate(&self.host_rate.read(cx).value())?,
        };
        limits.validate().map_err(|_| ())?;
        Ok(limits)
    }
}

pub enum SettingsKind {
    Policy(PolicyDraft),
    Mirrors {
        inputs: Vec<Entity<InputState>>,
        reviewing: bool,
    },
}

pub struct SettingsEditor {
    pub kind: SettingsKind,
    pub revision: u64,
    pub job: Option<(Uuid, String)>,
    pub pending_after: Option<u64>,
}

fn count(value: &str) -> Result<u16, ()> {
    let value = value.trim();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    value.parse().map_err(|_| ())
}

pub fn rate(value: &str) -> Result<Option<u64>, ()> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    let value = value.parse::<u64>().map_err(|_| ())?;
    Ok((value != 0).then_some(value))
}

pub fn parse_policy(mode: TransferMode, streams: &str, speed: &str) -> Result<TransferPolicy, ()> {
    let policy = TransferPolicy {
        mode,
        max_streams: count(streams)?,
        bytes_per_second: rate(speed)?,
    };
    policy.validate().map_err(|_| ())?;
    Ok(policy)
}

fn locale(lang: Language) -> liquid_i18n::Locale {
    lang
}
pub fn mode_label(mode: TransferMode, lang: Language) -> String {
    liquid_i18n::transfer_mode(locale(lang), mode)
}
pub fn invalid_options(lang: Language) -> String {
    liquid_i18n::text(
        locale(lang),
        "forms-gui-use-whole-numbers-1-64-jobs-streams-or-writers-per",
    )
}
/// Presentation only; the daemon remains the owner of inheritance resolution.
pub fn origin_label(origin: liquid_protocol::queues::OptionOrigin, lang: Language) -> String {
    liquid_i18n::option_origin(locale(lang), origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_form_obeys_shared_bounds_and_explicit_units() {
        let policy = parse_policy(TransferMode::Auto, "64", "1048576").unwrap();
        assert_eq!(policy.max_streams, 64);
        assert_eq!(policy.bytes_per_second, Some(1024 * 1024));
        assert_eq!(rate(" 0 "), Ok(None));
        assert_eq!(rate(""), Ok(None));
        for (streams, speed) in [
            ("65", ""),
            ("0", ""),
            ("2", "1.5"),
            ("2", "5MiB"),
            ("2", "1099511627777"),
            ("+2", ""),
        ] {
            assert!(parse_policy(TransferMode::Manual, streams, speed).is_err());
        }
    }
}
