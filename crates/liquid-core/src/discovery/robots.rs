//! Same-origin robots groups, longest matching path and Allow precedence (RFC 9309).
use liquid_protocol::Problem;
use std::time::Duration;
use url::Url;

#[derive(Default)]
pub(super) struct Policy {
    rules: Vec<(String, bool)>,
    pub(super) delay: Duration,
}
#[derive(Default)]
struct Group {
    agents: Vec<String>,
    policy: Policy,
    has_records: bool,
}

fn invalid() -> Problem {
    Problem::new(
        "robots_unsupported",
        "No se pudo aplicar robots.txt con seguridad",
        "Usa la selección manual de enlaces del navegador",
    )
}

pub(super) fn parse(text: &str) -> Result<Policy, Problem> {
    let mut groups = Vec::new();
    let mut current = Group::default();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let Some((field, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match field.trim().to_ascii_lowercase().as_str() {
            "user-agent" => {
                if current.has_records {
                    groups.push(std::mem::take(&mut current));
                }
                current.agents.push(value.to_ascii_lowercase());
            }
            "allow" | "disallow" if !current.agents.is_empty() => {
                current.has_records = true;
                if !value.is_empty() {
                    if !value.starts_with('/') || value.len() > 8192 {
                        return Err(invalid());
                    }
                    current
                        .policy
                        .rules
                        .push((normalize(value), field.trim().eq_ignore_ascii_case("allow")));
                }
            }
            "crawl-delay" if !current.agents.is_empty() => {
                current.has_records = true;
                let seconds: f64 = value.parse().map_err(|_| invalid())?;
                current.policy.delay =
                    Duration::try_from_secs_f64(seconds).map_err(|_| invalid())?;
            }
            _ => {}
        }
    }
    groups.push(current);
    let matches = |g: &Group, target: &str| g.agents.iter().any(|v| v == target);
    let target = if groups.iter().any(|g| matches(g, "liquid")) {
        "liquid"
    } else {
        "*"
    };
    let mut result = Policy::default();
    for group in groups.into_iter().filter(|g| matches(g, target)) {
        result.rules.extend(group.policy.rules);
        result.delay = result.delay.max(group.policy.delay);
    }
    if result.delay > Duration::from_secs(5) || result.rules.len() > 256 {
        return Err(invalid());
    }
    Ok(result)
}

// Unreserved percent-encoded octets compare equal to their literal form.
// Reserved escapes remain escaped and non-ASCII path bytes use their URI form.
fn normalize(path: &str) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut result = Vec::with_capacity(path.len());
    let bytes = path.as_bytes();
    let mut pos = 0;
    while pos < bytes.len() {
        let mut byte = bytes[pos];
        let escaped = byte == b'%'
            && pos + 2 < bytes.len()
            && bytes[pos + 1].is_ascii_hexdigit()
            && bytes[pos + 2].is_ascii_hexdigit();
        if escaped {
            byte = u8::from_str_radix(&path[pos + 1..pos + 3], 16).expect("checked ASCII hex");
            pos += 2;
        }
        if !byte.is_ascii()
            || (escaped && !(byte.is_ascii_alphanumeric() || b"-._~".contains(&byte)))
        {
            result.extend([b'%', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
        } else {
            result.push(byte);
        }
        pos += 1;
    }
    String::from_utf8(result).expect("ASCII URI path")
}

fn matches(pattern: &str, path: &str) -> bool {
    let exact = pattern.ends_with('$');
    let pattern = pattern.strip_suffix('$').unwrap_or(pattern);
    let mut pieces = pattern.split('*');
    let first = pieces.next().unwrap_or_default();
    let Some(mut rest) = path.strip_prefix(first) else {
        return false;
    };
    let mut pieces = pieces.peekable();
    if pieces.peek().is_none() {
        return !exact || rest.is_empty();
    }
    while let Some(piece) = pieces.next() {
        if exact && pieces.peek().is_none() {
            return rest.ends_with(piece);
        }
        let Some(index) = rest.find(piece) else {
            return false;
        };
        rest = &rest[index + piece.len()..];
    }
    true
}

impl Policy {
    pub(super) fn allows(&self, url: &Url) -> bool {
        let path = normalize(&url[url::Position::BeforePath..url::Position::AfterQuery]);
        self.rules
            .iter()
            .filter(|(pattern, _)| matches(pattern, &path))
            .max_by_key(|(pattern, allow)| (pattern.len(), *allow))
            .is_none_or(|(_, allow)| *allow)
    }
}
