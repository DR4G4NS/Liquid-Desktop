//! Fixed user receipt and paths, shared with the per-user installer.
use super::{
    ArtifactRole, ArtifactState as State, InstallPhase,
    binding::{Binding, CONFIG_NAME, config_root, valid_path},
    files as fs,
};
use fs::error;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    ffi::CStr,
    fs::File,
    io::{self, Read},
    path::PathBuf,
};
use uuid::Uuid;
pub const CURRENT_RECEIPT_VERSION: u8 = 2;
pub const INSTALLED: &CStr = c"installation-v1.json";
pub const REMOVING: &CStr = c"removing-v1.json";
pub fn digest(bytes: &[u8]) -> String {
    fs::hex(&Sha256::digest(bytes))
}
pub struct Layout {
    pub home: PathBuf,
    pub config: PathBuf,
    pub own: PathBuf,
}
impl Layout {
    pub fn new() -> io::Result<Self> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| valid_path(p))
            .ok_or_else(|| error("invalid HOME"))?;
        let config = config_root().ok_or_else(|| error("invalid configuration directory"))?;
        Ok(Self {
            own: config.join(CONFIG_NAME),
            config,
            home,
        })
    }
    pub fn dir(&self) -> PathBuf {
        self.own.join("native-host")
    }
    pub fn targets(&self) -> [Target; 4] {
        #[cfg(target_os = "linux")]
        let (chromium, firefox) = (
            self.config.join("chromium/NativeMessagingHosts"),
            self.home.join(".mozilla/native-messaging-hosts"),
        );
        #[cfg(target_os = "macos")]
        let (chromium, firefox) = (
            self.config.join("Chromium/NativeMessagingHosts"),
            self.config.join("Mozilla/NativeMessagingHosts"),
        );
        [
            Target {
                role: ArtifactRole::Executable,
                dir: self.dir(),
                name: c"liquid-native-host",
                mode: 0o700,
            },
            Target {
                role: ArtifactRole::ChromiumManifest,
                dir: chromium,
                name: c"liquid.native_host.json",
                mode: 0o600,
            },
            Target {
                role: ArtifactRole::FirefoxManifest,
                dir: firefox,
                name: c"liquid.native_host.json",
                mode: 0o600,
            },
            Target {
                role: ArtifactRole::Binding,
                dir: self.dir(),
                name: c"binding.json",
                mode: 0o600,
            },
        ]
    }
}
pub struct Target {
    pub role: ArtifactRole,
    pub dir: PathBuf,
    pub name: &'static CStr,
    pub mode: u32,
}
impl Target {
    pub fn path(&self) -> PathBuf {
        self.dir.join(self.name.to_str().expect("fixed ASCII name"))
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub version: u8,
    pub home: PathBuf,
    pub config: PathBuf,
    pub source: PathBuf,
    pub source_sha256: String,
    pub source_bytes: u64,
    pub binding: Binding,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub version: u8,
    pub installation_id: Uuid,
    pub plan: Plan,
}
impl Plan {
    pub fn id(&self) -> io::Result<String> {
        Ok(digest(&serde_json::to_vec(self)?))
    }
    pub fn data(&self, layout: &Layout, role: ArtifactRole) -> io::Result<Option<Vec<u8>>> {
        self.encode(layout, role, KeyOrder::Sorted)
    }
    fn encode(
        &self,
        layout: &Layout,
        role: ArtifactRole,
        order: KeyOrder,
    ) -> io::Result<Option<Vec<u8>>> {
        let bytes = match role {
            ArtifactRole::Executable => return Ok(None),
            ArtifactRole::Binding => order.encode(&self.binding)?,
            ArtifactRole::FirefoxManifest | ArtifactRole::ChromiumManifest => {
                // This declaration order exactly matches insertion order in the v1 writer.
                let manifest = self.binding.manifest(
                    layout.targets()[0].path(),
                    role == ArtifactRole::ChromiumManifest,
                );
                order.encode(&manifest)?
            }
        };
        Ok(Some(bytes))
    }
}
enum KeyOrder {
    Sorted,
    HistoricalDeclaration,
}
impl KeyOrder {
    fn encode(&self, fields: &impl Serialize) -> io::Result<Vec<u8>> {
        let mut bytes = match self {
            Self::Sorted => {
                let mut value = serde_json::to_value(fields)?;
                value.sort_all_objects();
                serde_json::to_vec_pretty(&value)?
            }
            Self::HistoricalDeclaration => serde_json::to_vec_pretty(fields)?,
        };
        bytes.push(b'\n');
        Ok(bytes)
    }
}
impl Receipt {
    pub fn expected(&self, layout: &Layout, role: ArtifactRole) -> io::Result<Expected> {
        let Some(bytes) = self.plan.data(layout, role)? else {
            return Ok(Expected {
                hash: self.plan.source_sha256.clone(),
                bytes: self.plan.source_bytes,
                historical_hash: None,
            });
        };
        // v1 producers serialized JSON maps with the order selected by
        // Cargo feature unification. v2 specifies the sorted bytes exactly.
        let historical_hash = if self.version == 1 {
            self.plan
                .encode(layout, role, KeyOrder::HistoricalDeclaration)?
                .map(|b| digest(&b))
        } else {
            None
        };
        Ok(Expected {
            hash: digest(&bytes),
            bytes: bytes.len() as u64,
            historical_hash,
        })
    }
}
pub struct Expected {
    pub hash: String,
    pub bytes: u64,
    historical_hash: Option<String>,
}
pub fn journal_tag(id: Uuid, bytes: &[u8]) -> String {
    format!("{id}:journal:{}", digest(bytes))
}
pub fn target_tag(id: Uuid, t: &Target) -> String {
    format!("{id}:{}", t.role)
}
fn load_receipt(dir: &File, name: &CStr, l: &Layout) -> io::Result<Option<Receipt>> {
    let Some(mut file) = fs::read(dir, name)? else {
        return Ok(None);
    };
    let meta = file.metadata()?;
    if !fs::structured_file(&meta, 0o600) || meta.len() > 32768 {
        return Err(error("foreign or invalid installation receipt"));
    }
    let mut b = Vec::new();
    (&mut file).take(32769).read_to_end(&mut b)?;
    if b.len() > 32768 {
        return Err(error("oversize installation receipt"));
    }
    let r: Receipt = serde_json::from_slice(&b)
        .map_err(|_| error("invalid receipt; preserve it for manual inspection"))?;
    if !matches!(r.version, 1 | CURRENT_RECEIPT_VERSION)
        || r.installation_id.is_nil()
        || r.plan.version != 1
        || r.plan.home != l.home
        || r.plan.config != l.config
        || fs::tag(&file)?.as_deref()
            != Some(fs::bound_tag(&file, &journal_tag(r.installation_id, &b))?.as_bytes())
    {
        return Err(error(
            "receipt has a different owner, scope or content; inspect existing files",
        ));
    }
    Ok(Some(r))
}
pub fn read_receipts(
    dir: Option<&File>,
    layout: &Layout,
) -> io::Result<(Option<Receipt>, Option<Receipt>)> {
    let Some(dir) = dir else {
        return Ok((None, None));
    };
    let active = load_receipt(dir, INSTALLED, layout)?;
    let removing = load_receipt(dir, REMOVING, layout)?;
    if active.is_some() && removing.is_some() {
        return Err(error("conflicting receipts; preserve both and inspect"));
    }
    Ok((active, removing))
}
pub fn state_at(
    dir: &File,
    name: &CStr,
    t: &Target,
    intent: Option<(Uuid, &Expected)>,
) -> io::Result<State> {
    let file = match fs::read(dir, name) {
        Ok(Some(f)) => f,
        Ok(None) => return Ok(State::Missing),
        Err(e)
            if matches!(
                e.raw_os_error(),
                Some(libc::ELOOP | libc::ENXIO | libc::ENODEV)
            ) =>
        {
            return Ok(State::Foreign);
        }
        Err(e) => return Err(e),
    };
    let Some((id, expected)) = intent else {
        return Ok(State::Foreign);
    };
    let m = file.metadata()?;
    if !m.is_file()
        || fs::tag(&file)?.as_deref() != Some(fs::bound_tag(&file, &target_tag(id, t))?.as_bytes())
    {
        return Ok(State::Foreign);
    }
    if !fs::structured_file(&m, t.mode) || m.len() != expected.bytes {
        return Ok(State::Modified);
    }
    let actual = fs::copy_digest(file.take(expected.bytes + 1), io::sink())?.0;
    if actual != expected.hash && expected.historical_hash.as_ref() != Some(&actual) {
        return Ok(State::Modified);
    }
    Ok(State::Owned)
}
pub fn inventory(l: &Layout, r: Option<&Receipt>) -> io::Result<Vec<State>> {
    let mut states = Vec::new();
    for t in &l.targets() {
        let h = r.map(|r| r.expected(l, t.role)).transpose()?;
        let state = match fs::directory(&t.dir, &l.own)? {
            Some(d) => state_at(
                &d,
                t.name,
                t,
                r.zip(h.as_ref()).map(|(r, h)| (r.installation_id, h)),
            )?,
            None => State::Missing,
        };
        states.push(state);
    }
    Ok(states)
}

pub fn phase(active: bool, removing: bool, states: &[State]) -> InstallPhase {
    if removing {
        InstallPhase::Removing
    } else if states
        .iter()
        .any(|s| matches!(s, State::Foreign | State::Modified))
    {
        InstallPhase::Conflict
    } else if !active {
        InstallPhase::Absent
    } else if states.contains(&State::Missing) {
        InstallPhase::Partial
    } else {
        InstallPhase::Installed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_manifest_bytes_are_independent_of_serde_json_map_features() {
        let binding = Binding {
            v: 1,
            binding_id: String::new(),
            profile: "test".into(),
            profile_directory: "/profile".into(),
            intake_directory: "/intake".into(),
            chromium_origin: "fixture".into(),
            firefox_addon_id: "qa@example.test".into(),
            firefox_manifest_path: "/firefox.json".into(),
        };
        let fields = binding.manifest("/a/bin".into(), true);
        let sorted = b"{\n  \"allowed_origins\": [\n    \"fixture\"\n  ],\n  \"description\": \"Liquid link review\",\n  \"name\": \"liquid.native_host\",\n  \"path\": \"/a/bin\",\n  \"type\": \"stdio\"\n}\n";
        let declaration = b"{\n  \"name\": \"liquid.native_host\",\n  \"type\": \"stdio\",\n  \"path\": \"/a/bin\",\n  \"description\": \"Liquid link review\",\n  \"allowed_origins\": [\n    \"fixture\"\n  ]\n}\n";
        assert_eq!(KeyOrder::Sorted.encode(&fields).unwrap(), sorted);
        assert_eq!(
            KeyOrder::HistoricalDeclaration.encode(&fields).unwrap(),
            declaration
        );
    }
}
