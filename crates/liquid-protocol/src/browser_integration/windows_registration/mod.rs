//! User registration for Chromium and Firefox in the 64-bit HKCU view.
//! Installed executables are verified in place and never removed by this module.
mod files;
#[path = "model.rs"]
mod model;
mod registry;

use super::{
    ArtifactRole, ArtifactState as State, BrowserArtifact, BrowserStatus, InstallPhase,
    binding::{Binding, FILE_NAME, valid_path},
    setup::{Operation, Outcome, Review, SetupError},
    windows_binding, windows_package,
};
use model::{Phase, Stage, pair_state};
use registry::{Tx, Value, binary, string};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use uuid::Uuid;
use windows_sys::Win32::{
    Storage::FileSystem::{
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
    },
    System::Registry::REG_BINARY,
};

const KEY: &str = windows_binding::KEY;
const JOURNAL: &str = "RegistrationJournalV1";
const MARKER: &str = "LiquidInstallationV1";
const SLOTS: [(&str, &str); 3] = [
    (
        r"Software\Chromium\NativeMessagingHosts\liquid.native_host",
        "",
    ),
    (
        r"Software\Mozilla\NativeMessagingHosts\liquid.native_host",
        "",
    ),
    (KEY, windows_binding::VALUE),
];
fn blocked() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "registration conflict; inspect the receipt and preserve modified or foreign entries",
    )
}

struct Layout {
    base: PathBuf,
    dir: PathBuf,
    manifests: [PathBuf; 2],
}
impl Layout {
    fn get() -> io::Result<Self> {
        let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(blocked)?);
        if !valid_path(&base) {
            return Err(blocked());
        }
        let dir = base.join("Liquid").join("native-host");
        let manifests = [
            dir.join("chromium").join(FILE_NAME),
            dir.join("firefox").join(FILE_NAME),
        ];
        Ok(Self {
            base,
            dir,
            manifests,
        })
    }
    fn pin(&self, create: bool) -> io::Result<Vec<File>> {
        let mut dirs = Vec::new();
        for p in &self.manifests {
            dirs.extend(files::pin(
                &self.base,
                p.parent().expect("known directory"),
                create,
            )?)
        }
        Ok(dirs)
    }
    fn reviewed(&self) -> Vec<PathBuf> {
        self.manifests
            .iter()
            .cloned()
            .chain(SLOTS.iter().map(|(key, name)| {
                PathBuf::from(format!(
                    r"HKCU\{key} [{}]",
                    if name.is_empty() { "(default)" } else { name }
                ))
            }))
            .collect()
    }
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Journal {
    v: u8,
    id: Uuid,
    phase: Phase,
    host: PathBuf,
    host_hash: String,
    sealed: String,
    stages: [Option<Stage>; 2],
}
fn unhex(text: &str) -> io::Result<Vec<u8>> {
    if text.is_empty() || text.len() > 65536 || !text.len().is_multiple_of(2) || !text.is_ascii() {
        return Err(blocked());
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|c| {
            u8::from_str_radix(std::str::from_utf8(c).expect("ASCII"), 16).map_err(|_| blocked())
        })
        .collect()
}
impl Journal {
    fn binding(&self, l: &Layout) -> io::Result<Binding> {
        if self.v != 1
            || self.id.is_nil()
            || self
                .stages
                .iter()
                .flatten()
                .any(|s| s.nonce.is_nil() || s.file.number == 0)
            || !valid_path(&self.host)
            || self.host_hash.len() != 64
            || !self.host_hash.bytes().all(|v| v.is_ascii_hexdigit())
        {
            return Err(blocked());
        }
        let b = windows_package::open_binding(&unhex(&self.sealed)?)?;
        if b.firefox_manifest_path != l.manifests[1] {
            return Err(blocked());
        }
        Ok(b)
    }
    fn value(&self) -> io::Result<Value> {
        Ok(binary(serde_json::to_vec(self)?))
    }
    fn read(tx: &Tx) -> io::Result<Option<Self>> {
        let Some((kind, b)) = tx.get(KEY, JOURNAL)? else {
            return Ok(None);
        };
        if kind != REG_BINARY {
            return Err(blocked());
        }
        Ok(Some(serde_json::from_slice(&b)?))
    }
    fn reserve(tx: &Tx, old: Option<&Self>) -> io::Result<()> {
        if tx.get(KEY, JOURNAL)? != old.map(Self::value).transpose()? {
            return Err(blocked());
        }
        Ok(())
    }
    fn replace(&self, old: Option<&Self>) -> io::Result<()> {
        let tx = Tx::new()?;
        Self::reserve(&tx, old)?;
        tx.put(KEY, JOURNAL, &self.value()?)?;
        tx.commit()
    }
}
fn host_path() -> io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("liquid-native-host.exe"))
}
fn hash_host(path: &Path, expected: &str) -> io::Result<(State, Option<File>)> {
    let mut f = match OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((State::Missing, None)),
        Err(e) => return Err(e),
    };
    let m = f.metadata()?;
    if !m.is_file()
        || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || m.len() > 128 * 1024 * 1024
    {
        return Ok((State::Modified, None));
    }
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n])
    }
    let state = if windows_package::hex(&sha.finalize()) == expected {
        State::Owned
    } else {
        State::Modified
    };
    Ok((state, Some(f)))
}
struct Contents {
    files: [Vec<u8>; 2],
    values: [Value; 3],
}
impl Contents {
    fn get(l: &Layout, r: &Journal, b: &Binding) -> io::Result<Self> {
        Ok(Self {
            files: [
                serde_json::to_vec(&b.manifest(r.host.clone(), true))?,
                serde_json::to_vec(&b.manifest(r.host.clone(), false))?,
            ],
            values: [
                string(l.manifests[0].to_str().ok_or_else(blocked)?),
                string(l.manifests[1].to_str().ok_or_else(blocked)?),
                binary(unhex(&r.sealed)?),
            ],
        })
    }
}
fn slots(tx: &Tx, r: Option<&Journal>, c: Option<&Contents>) -> io::Result<Vec<State>> {
    let tag = r.map(|r| string(&r.id.to_string()));
    SLOTS
        .iter()
        .enumerate()
        .map(|(i, (key, name))| {
            let value = tx.get(key, name)?;
            let marker = tx.get(key, MARKER)?;
            // Chromium and Firefox consult the 32-bit view first. Some HKCU keys
            // are shared between views. Refuse an independent value/writer.
            if i < 2 {
                let value32 = tx.get32(key, name)?;
                let marker32 = tx.get32(key, MARKER)?;
                if !model::compatible_view(
                    value.as_ref(),
                    marker.as_ref(),
                    value32.as_ref(),
                    marker32.as_ref(),
                ) {
                    return Ok(State::Foreign);
                }
                // An unbranded Chromium tries Chrome's key in the same view
                // before its own key in the next view. Never edit the fallback.
                if i == 0
                    && value32.is_none()
                    && tx
                        .get32(
                            r"Software\Google\Chrome\NativeMessagingHosts\liquid.native_host",
                            "",
                        )?
                        .is_some()
                {
                    return Ok(State::Foreign);
                }
            }
            Ok(pair_state(
                value.as_ref(),
                marker.as_ref(),
                c.map(|p| &p.values[i]).unwrap_or(&(0, vec![])),
                tag.as_ref(),
            ))
        })
        .collect()
}
fn conflict(s: State) -> bool {
    matches!(s, State::Modified | State::Foreign)
}
fn combined(a: State, b: State) -> State {
    if conflict(a) {
        a
    } else if conflict(b) {
        b
    } else if a == State::Owned && b == State::Owned {
        State::Owned
    } else {
        State::Missing
    }
}
struct Report {
    status: BrowserStatus,
    receipt: Option<Journal>,
}
fn inventory(l: &Layout, profile: &str, tx: &Tx) -> io::Result<Report> {
    let r = Journal::read(tx)?;
    let b = r.as_ref().map(|r| r.binding(l)).transpose()?;
    let c = r
        .as_ref()
        .zip(b.as_ref())
        .map(|(r, b)| Contents::get(l, r, b))
        .transpose()?;
    let registered = slots(tx, r.as_ref(), c.as_ref())?;
    let mut artifacts = vec![BrowserArtifact {
        role: ArtifactRole::Executable,
        state: if let Some(r) = &r {
            hash_host(&r.host, &r.host_hash)?.0
        } else {
            State::Missing
        },
    }];
    for (i, role) in [
        ArtifactRole::ChromiumManifest,
        ArtifactRole::FirefoxManifest,
    ]
    .into_iter()
    .enumerate()
    {
        let (state, _) = files::inspect(
            &l.manifests[i],
            c.as_ref()
                .map(|c| c.files[i].as_slice())
                .unwrap_or_default(),
            r.as_ref().and_then(|r| r.stages[i].as_ref()),
            false,
        )?;
        artifacts.push(BrowserArtifact {
            role,
            state: combined(state, registered[i]),
        });
    }
    artifacts.push(BrowserArtifact {
        role: ArtifactRole::Binding,
        state: registered[2],
    });
    let phase = if artifacts.iter().any(|a| conflict(a.state)) {
        InstallPhase::Conflict
    } else {
        match r.as_ref().map(|r| r.phase) {
            None => InstallPhase::Absent,
            Some(Phase::Removing) => InstallPhase::Removing,
            Some(Phase::Installed) if artifacts.iter().all(|a| a.state == State::Owned) => {
                InstallPhase::Installed
            }
            _ => InstallPhase::Partial,
        }
    };
    Ok(Report {
        status: BrowserStatus {
            phase,
            artifacts,
            profile_matches: b.as_ref().map(|b| b.profile == profile),
            environment_matches: b.as_ref().map(Binding::valid),
        },
        receipt: r,
    })
}
pub(super) fn status(profile: &str) -> io::Result<BrowserStatus> {
    let l = Layout::get()?;
    let _dirs = l.pin(false)?;
    Ok(inventory(&l, profile, &Tx::new()?)?.status)
}
fn draft(l: &Layout, profile: &str, intake: &Path) -> io::Result<(Journal, Review)> {
    let p = windows_package::review(profile, intake, &host_path()?)?;
    let get = |key: &str| p[key].as_str().ok_or_else(blocked);
    let r = Journal {
        v: 1,
        id: Uuid::new_v4(),
        phase: Phase::Preparing,
        host: get("host")?.into(),
        host_hash: get("host_sha256")?.into(),
        sealed: p["registry"]["values"][0]["hex"]
            .as_str()
            .ok_or_else(blocked)?
            .into(),
        stages: [None, None],
    };
    let b = r.binding(l)?;
    let observed = inventory(l, profile, &Tx::new()?)?;
    let paths = l.reviewed();
    let receipt_id = observed.receipt.as_ref().map(|j| j.id);
    let same_intent = if let Some(j) = &observed.receipt {
        j.host == r.host && j.host_hash == r.host_hash && j.binding(l)?.binding_id == b.binding_id
    } else {
        false
    };
    let applicable = model::can_apply(observed.status.phase, same_intent);
    let bytes = serde_json::to_vec(&(
        1u8,
        &r.host,
        &r.host_hash,
        &b.binding_id,
        &paths,
        &observed.status,
        receipt_id,
    ))?;
    Ok((
        observed.receipt.unwrap_or(r),
        Review {
            profile: profile.into(),
            intake: intake.into(),
            paths,
            plan_id: windows_package::hex(&Sha256::digest(bytes)),
            applicable,
        },
    ))
}
fn ensure_file(l: &Layout, r: &mut Journal, bytes: &[u8], i: usize) -> io::Result<File> {
    let path = &l.manifests[i];
    let parent = path.parent().expect("known target");
    let (state, existing) = files::inspect(path, bytes, r.stages[i].as_ref(), false)?;
    if state == State::Owned {
        return existing.ok_or_else(blocked);
    }
    if state != State::Missing {
        return Err(blocked());
    }
    let mut ready = None;
    if let Some(stage) = &r.stages[i] {
        let (state, file) = files::inspect(
            &files::stage_path(parent, stage.nonce),
            bytes,
            Some(stage),
            true,
        )?;
        if conflict(state) {
            return Err(blocked());
        }
        ready = file;
    }
    let file = match ready {
        Some(f) => f,
        None => {
            let (stage, file) = files::prepare(parent, bytes)?;
            let old = r.clone();
            r.stages[i] = Some(stage);
            r.replace(Some(&old))?;
            // Once the COMMITTED receipt identifies it, a surviving stage can be
            // reopened by ID, a missing stage can be rebuilt, and no other file is adopted.
            files::disposition(&file, false)?;
            file
        }
    };
    files::publish(&file, path)?;
    drop(file);
    // Browser readers need not share DELETE or WRITE access. Pin the exact
    // published identity again with a read-only handle until registration commits.
    let (state, published) = files::inspect(path, bytes, r.stages[i].as_ref(), false)?;
    if state != State::Owned {
        return Err(blocked());
    }
    published.ok_or_else(blocked)
}
fn reconcile(l: &Layout, r: &mut Journal) -> io::Result<()> {
    if r.phase == Phase::Removing {
        return Err(blocked());
    }
    let b = r.binding(l)?;
    if !b.valid() {
        return Err(blocked());
    }
    let parent = r.host.parent().ok_or_else(blocked)?;
    let _program_dirs = files::pin(parent, parent, false)?;
    let (host_state, _host) = hash_host(&r.host, &r.host_hash)?;
    if host_state != State::Owned {
        return Err(blocked());
    }
    let contents = Contents::get(l, r, &b)?;
    for (i, path) in l.manifests.iter().enumerate() {
        let (state, _) = files::inspect(path, &contents.files[i], r.stages[i].as_ref(), false)?;
        if conflict(state) {
            return Err(blocked());
        }
        if let Some(proof) = &r.stages[i] {
            let stage = files::stage_path(path.parent().expect("known directory"), proof.nonce);
            if conflict(files::inspect(&stage, &contents.files[i], Some(proof), false)?.0) {
                return Err(blocked());
            }
        }
    }
    if slots(&Tx::new()?, Some(r), Some(&contents))?
        .into_iter()
        .any(conflict)
    {
        return Err(blocked());
    }
    let mut held = Vec::new();
    for i in 0..2 {
        held.push(ensure_file(l, r, &contents.files[i], i)?)
    }
    let tx = Tx::new()?;
    Journal::reserve(&tx, Some(r))?;
    let states = slots(&tx, Some(r), Some(&contents))?;
    if states.iter().copied().any(conflict) {
        return Err(blocked());
    }
    let tag = string(&r.id.to_string());
    for (i, (key, name)) in SLOTS.iter().enumerate() {
        if states[i] != State::Owned {
            tx.put(key, name, &contents.values[i])?;
            tx.put(key, MARKER, &tag)?;
        }
    }
    r.phase = Phase::Installed;
    tx.put(KEY, JOURNAL, &r.value()?)?;
    tx.commit()
}
fn remove(l: &Layout, r: &mut Journal) -> io::Result<()> {
    let b = r.binding(l)?;
    let contents = Contents::get(l, r, &b)?;
    let mut remove = Vec::new();
    for (i, target) in l.manifests.iter().enumerate() {
        let mut paths = vec![target.clone()];
        if let Some(stage) = &r.stages[i] {
            paths.push(files::stage_path(
                target.parent().expect("known directory"),
                stage.nonce,
            ))
        }
        for p in paths {
            let (state, file) = files::inspect(&p, &contents.files[i], r.stages[i].as_ref(), true)?;
            if conflict(state) {
                return Err(blocked());
            }
            if let Some(f) = file {
                remove.push(f)
            }
        }
    }
    let tx = Tx::new()?;
    Journal::reserve(&tx, Some(r))?;
    let states = slots(&tx, Some(r), Some(&contents))?;
    if states.iter().copied().any(conflict) {
        return Err(blocked());
    }
    for (key, value) in SLOTS {
        tx.remove(key, value)?;
        tx.remove(key, MARKER)?;
    }
    // A physically independent 32-bit entry survives a 64-bit deletion, even
    // if someone duplicated both bytes and the ownership tag. Do not strand it.
    for (key, name) in &SLOTS[..2] {
        if tx.get32(key, name)?.is_some() || tx.get32(key, MARKER)?.is_some() {
            return Err(blocked());
        }
    }
    r.phase = Phase::Removing;
    tx.put(KEY, JOURNAL, &r.value()?)?;
    tx.commit()?;
    for file in remove {
        files::disposition(&file, true)?;
        drop(file)
    }
    let tx = Tx::new()?;
    Journal::reserve(&tx, Some(r))?;
    tx.remove(KEY, JOURNAL)?;
    tx.commit()
}
fn check_id(l: &Layout, id: Uuid, profile: Option<&str>) -> io::Result<Journal> {
    let r = Journal::read(&Tx::new()?)?.ok_or_else(blocked)?;
    if r.id != id || profile.is_some_and(|p| !r.binding(l).is_ok_and(|b| b.profile == p)) {
        return Err(blocked());
    }
    Ok(r)
}
fn apply(profile: &str, intake: &Path, requested: &str) -> io::Result<()> {
    let l = Layout::get()?;
    {
        let _pins = l.pin(false)?;
        let (_, preflight) = draft(&l, profile, intake)?;
        if !preflight.applicable || preflight.plan_id != requested {
            return Err(blocked());
        }
    }
    let _dirs = l.pin(true)?;
    let _lock = files::lock(&l.dir)?;
    let (mut r, review) = draft(&l, profile, intake)?;
    if !review.applicable || review.plan_id != requested {
        return Err(blocked());
    }
    if Journal::read(&Tx::new()?)?.is_none() {
        r.replace(None)?;
    }
    reconcile(&l, &mut r)
}
fn mutate(id: Uuid, profile: Option<&str>, repairing: bool) -> io::Result<()> {
    let l = Layout::get()?;
    // Validate the requested receipt before creating or locking any directories.
    check_id(&l, id, profile)?;
    let _dirs = l.pin(true)?;
    let _lock = files::lock(&l.dir)?;
    let mut r = check_id(&l, id, profile)?;
    if repairing {
        reconcile(&l, &mut r)
    } else {
        remove(&l, &mut r)
    }
}
pub(super) fn execute(profile: &str, op: Operation) -> Result<Outcome, SetupError> {
    super::validate_profile(profile).map_err(|_| SetupError::InvalidProfile)?;
    if let Operation::Plan { intake } = &op
        && (!valid_path(intake) || !intake.is_dir())
    {
        return Err(SetupError::InvalidDirectory);
    }
    fn action(profile: &str, op: Operation) -> io::Result<Outcome> {
        match op {
            Operation::Plan { intake } => {
                let l = Layout::get()?;
                let _dirs = l.pin(false)?;
                Ok(Outcome::Plan(draft(&l, profile, &intake)?.1))
            }
            Operation::Apply(review) => {
                if review.profile != profile || !review.applicable {
                    return Err(blocked());
                }
                apply(profile, &review.intake, &review.plan_id)?;
                Ok(Outcome::Installed)
            }
            Operation::ReviewRemoval => {
                let l = Layout::get()?;
                let _dirs = l.pin(false)?;
                let v = inventory(&l, profile, &Tx::new()?)?;
                if v.status.profile_matches != Some(true)
                    || v.status
                        .artifacts
                        .iter()
                        .any(|a| a.role != ArtifactRole::Executable && conflict(a.state))
                {
                    return Err(blocked());
                }
                Ok(Outcome::Removal {
                    installation_id: v.receipt.ok_or_else(blocked)?.id,
                })
            }
            Operation::Remove { installation_id } => {
                mutate(installation_id, Some(profile), false)?;
                Ok(Outcome::Removed)
            }
        }
    }
    action(profile, op).map_err(|e| match e.kind() {
        io::ErrorKind::WouldBlock => SetupError::Busy,
        io::ErrorKind::NotFound => SetupError::HostMissing,
        io::ErrorKind::InvalidData | io::ErrorKind::AlreadyExists => SetupError::Changed,
        _ => SetupError::Unavailable,
    })
}
/// `package` remains the separate plan export for external Windows packagers.
pub fn cli(args: impl Iterator<Item = std::ffi::OsString>) -> io::Result<serde_json::Value> {
    use std::collections::BTreeMap;
    let mut args = args;
    let cmd = args
        .next()
        .and_then(|v| v.into_string().ok())
        .ok_or_else(blocked)?;
    let mut opts = BTreeMap::new();
    while let Some(arg) = args.next() {
        let key = arg.into_string().map_err(|_| blocked())?;
        if opts.insert(key, args.next().ok_or_else(blocked)?).is_some() {
            return Err(blocked());
        }
    }
    let mut take = |k: &str| {
        opts.remove(k)
            .and_then(|v| v.into_string().ok())
            .ok_or_else(blocked)
    };
    let out = match cmd.as_str() {
        "plan" | "apply" => {
            let profile = take("--profile")?;
            let intake = PathBuf::from(take("--intake")?);
            if cmd == "plan" {
                if !opts.is_empty() {
                    return Err(blocked());
                }
                let l = Layout::get()?;
                let _dirs = l.pin(false)?;
                serde_json::to_value(draft(&l, &profile, &intake)?.1)?
            } else {
                let plan = take("--plan")?;
                if !opts.is_empty() {
                    return Err(blocked());
                }
                apply(&profile, &intake, &plan)?;
                serde_json::json!({"state":"installed"})
            }
        }
        "repair" | "remove" => {
            let id = Uuid::parse_str(&take("--installation-id")?).map_err(|_| blocked())?;
            if !opts.is_empty() {
                return Err(blocked());
            }
            mutate(id, None, cmd == "repair")?;
            serde_json::json!({"state":if cmd=="repair"{"installed"}else{"removed"}})
        }
        "doctor" => {
            if !opts.is_empty() {
                return Err(blocked());
            }
            let l = Layout::get()?;
            let _dirs = l.pin(false)?;
            let mut info = inventory(&l, "default", &Tx::new()?)?;
            let profile = info
                .receipt
                .as_ref()
                .map(|r| r.binding(&l).map(|b| b.profile))
                .transpose()?;
            // Standalone doctor has no selected profile. SDK clients supply one.
            info.status.profile_matches = None;
            serde_json::json!({"status":info.status,"profile":profile,"installation_id":info.receipt.map(|r|r.id)})
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "plan --profile NAME --intake DIR | apply SAME --plan DIGEST | doctor | repair/remove --installation-id UUID",
            ));
        }
    };
    Ok(out)
}
