mod fs;
use crate::browser_integration::binding::{Binding, valid_path};
use crate::{
    browser_integration::{ArtifactState as State, InstallPhase, receipt::*},
    transport::profile_dir,
};
use fs::error;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::CString,
    fs::{File, OpenOptions},
    io::{self, Read, Seek},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use uuid::Uuid;
const HELP: &str = "plan --host PATH --profile NAME --intake DIR --chromium-id ID --firefox-id ID | apply SAME_OPTIONS --plan SHA256 | doctor | repair --installation-id UUID [--host PATH] | remove --installation-id UUID";
pub(super) type Options = BTreeMap<String, String>;
fn get<'a>(opts: &'a Options, k: &str) -> io::Result<&'a str> {
    opts.get(k).map(String::as_str).ok_or_else(|| error(HELP))
}
fn source(path: &Path) -> io::Result<File> {
    if !valid_path(path) {
        return Err(error("provide an absolute host executable path"));
    }
    let mut f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY)
        .open(path)?;
    let m = f.metadata()?;
    if !m.is_file()
        || m.len() > fs::LIMIT
        || m.mode() & 0o111 == 0
        || m.mode() & 0o022 != 0
        || (m.uid() != 0 && m.uid() != fs::uid())
    {
        return Err(error(
            "expected a trusted executable regular file up to 128 MiB",
        ));
    }
    let mut magic = [0; 4];
    f.read_exact(&mut magic)?;
    #[cfg(target_os = "linux")]
    if &magic != b"\x7fELF" {
        return Err(error("expected a Linux ELF host"));
    }
    #[cfg(target_os = "macos")]
    {
        // Native 32/64-bit Mach-O or a universal container, in either byte order.
        if ![0xfeedface_u32, 0xfeedfacf, 0xcafebabe, 0xcafebabf]
            .iter()
            .any(|m| magic == m.to_be_bytes() || magic == m.to_le_bytes())
        {
            return Err(error("expected a macOS Mach-O host"));
        }
        use crate::browser_integration::darwin::source_metadata;
        source_metadata(&f, false)?;
        // Reject bundle sources: the package signature and provenance apply
        // to the original bundle, not to a copied standalone executable.
        for parent in path.ancestors().skip(1) {
            if parent
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
            {
                return Err(error(
                    "use a standalone locally built host outside an application bundle",
                ));
            }
            let directory = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW_ANY)
                .open(parent)?;
            source_metadata(&directory, true)?;
        }
    }
    f.rewind()?;
    Ok(f)
}
fn make_plan(l: &Layout, o: &Options) -> io::Result<Plan> {
    let path = PathBuf::from(get(o, "--host")?);
    let (source_sha256, source_bytes) = fs::copy_digest(source(&path)?, io::sink())?;
    let profile = get(o, "--profile")?.to_owned();
    let intake = PathBuf::from(get(o, "--intake")?);
    if !valid_path(&intake) || !intake.is_dir() {
        return Err(error("intake must be an existing absolute directory"));
    }
    let mut binding = Binding {
        v: 1,
        binding_id: String::new(),
        profile_directory: profile_dir(&profile)?,
        profile,
        intake_directory: intake,
        chromium_origin: format!("chrome-extension://{}/", get(o, "--chromium-id")?),
        firefox_addon_id: get(o, "--firefox-id")?.into(),
        firefox_manifest_path: l.targets()[2].path(),
    };
    binding.binding_id = binding
        .fingerprint()
        .ok_or_else(|| error("invalid binding"))?;
    if !binding.valid() {
        return Err(error("invalid extension identity, profile or directory"));
    }
    if l.targets().iter().any(|t| t.path() == path) {
        return Err(error("host source must be outside managed targets"));
    }
    Ok(Plan {
        version: 1,
        home: l.home.clone(),
        config: l.config.clone(),
        source: path,
        source_sha256,
        source_bytes,
        binding,
    })
}
fn write_receipt(dir: &File, r: &Receipt) -> io::Result<()> {
    let bytes = serde_json::to_vec(r)?;
    if bytes.len() > 32768 {
        return Err(error("plan exceeds receipt limit"));
    }
    fs::publish(
        dir,
        INSTALLED,
        &journal_tag(r.installation_id, &bytes),
        0o600,
        bytes.as_slice(),
        &digest(&bytes),
    )
}
fn reconcile(l: &Layout, r: &Receipt, override_path: Option<&str>) -> io::Result<()> {
    if !r.plan.binding.valid() {
        return Err(error(
            "restore the data root or remove this binding before changing profiles",
        ));
    }
    let states = inventory(l, Some(r))?;
    if states
        .iter()
        .any(|s| matches!(s, State::Foreign | State::Modified))
    {
        return Err(error(
            "file conflict; inspect doctor, preserve or move changed files, then retry",
        ));
    }
    for (i, t) in l.targets().iter().enumerate() {
        if states[i] == State::Owned {
            continue;
        }
        let dir = fs::directory(&t.dir, true, &l.own)?.expect("created directory");
        let expected = r.expected(l, t.role)?;
        let tag = target_tag(r.installation_id, t);
        if let Some(bytes) = r.plan.data(l, t.role)? {
            fs::publish(&dir, t.name, &tag, t.mode, bytes.as_slice(), &expected.hash)?;
        } else {
            let p = override_path.map(Path::new).unwrap_or(&r.plan.source);
            fs::publish(&dir, t.name, &tag, t.mode, source(p)?, &expected.hash)?;
        }
    }
    Ok(())
}
fn remove_own(l: &Layout, r: &Receipt) -> io::Result<()> {
    for t in l.targets().iter().rev() {
        let Some(dir) = fs::directory(&t.dir, false, &l.own)? else {
            continue;
        };
        let expected = r.expected(l, t.role)?;
        let intent = Some((r.installation_id, &expected));
        let quarantine = CString::new(format!(".liquid-remove-{}-{}", r.installation_id, t.role))?;
        let mut q = state_at(&dir, &quarantine, t, intent)?;
        if matches!(q, State::Foreign | State::Modified) {
            return Err(error(
                "unmanaged quarantine name retained; inspect the target directory",
            ));
        }
        if q == State::Missing {
            match state_at(&dir, t.name, t, intent)? {
                State::Missing => continue,
                State::Owned => fs::move_new(&dir, t.name, &quarantine)?,
                _ => {
                    return Err(error(
                        "foreign or modified target retained; move it aside before retrying removal",
                    ));
                }
            }
            q = state_at(&dir, &quarantine, t, intent)?;
        }
        if q != State::Owned {
            if state_at(&dir, t.name, t, intent)? == State::Missing {
                fs::move_new(&dir, &quarantine, t.name)?;
            }
            return Err(error(
                "removal conflict; inspect files in destination directory",
            ));
        }
        fs::unlink(&dir, &quarantine)?;
        if state_at(&dir, t.name, t, intent)? != State::Missing {
            return Err(error("concurrently created target retained"));
        }
    }
    Ok(())
}
fn parse(mut it: impl Iterator<Item = String>) -> io::Result<(String, Options)> {
    let op = it.next().ok_or_else(|| error(HELP))?;
    let allowed: &[&str] = match op.as_str() {
        "plan" => &[
            "--host",
            "--profile",
            "--intake",
            "--chromium-id",
            "--firefox-id",
        ],
        "apply" => &[
            "--host",
            "--profile",
            "--intake",
            "--chromium-id",
            "--firefox-id",
            "--plan",
        ],
        "doctor" | "--help" => &[],
        "repair" => &["--installation-id", "--host"],
        "remove" => &["--installation-id"],
        _ => return Err(error(HELP)),
    };
    let mut opts = Options::new();
    while let Some(k) = it.next() {
        if !allowed.contains(&k.as_str())
            || opts
                .insert(k, it.next().ok_or_else(|| error(HELP))?)
                .is_some()
        {
            return Err(error(HELP));
        }
    }
    Ok((op, opts))
}
pub fn run(args: impl Iterator<Item = String>) -> io::Result<Value> {
    let (op, args) = parse(args)?;
    execute(&op, args, None)
}

pub(super) fn execute(op: &str, args: Options, bound_profile: Option<&str>) -> io::Result<Value> {
    if op == "--help" {
        return Ok(json!({"usage":HELP}));
    }
    let l = Layout::new()?;
    let plan = matches!(op, "apply" | "plan")
        .then(|| make_plan(&l, &args))
        .transpose()?;
    if op == "apply" && plan.as_ref().expect("plan").id()? != get(&args, "--plan")? {
        return Err(error("plan digest changed; review a new plan"));
    }
    let dir = fs::directory(&l.dir(), op == "apply", &l.own)?;
    if let Some(d) = &dir {
        fs::lock(d, matches!(op, "plan" | "doctor"))?;
    }
    let (mut active, removing) = read_receipts(dir.as_ref(), &l)?;
    let receipt = active.as_ref().or(removing.as_ref());
    if let Some(expected) = bound_profile {
        let current = receipt
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "installation missing"))?;
        if current.plan.binding.profile != expected || !current.plan.binding.valid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "different profile binding",
            ));
        }
    }
    let states = inventory(&l, receipt)?;
    let paths = l
        .targets()
        .into_iter()
        .zip(&states)
        .map(|(t, state)| json!({"role":t.role, "path":t.path(), "state":state}))
        .collect::<Vec<_>>();
    let conflicts = states
        .iter()
        .any(|s| matches!(s, State::Foreign | State::Modified));
    let phase = phase(active.is_some(), removing.is_some(), &states);
    let id = receipt.map(|r| r.installation_id);
    match op {
        "doctor" => {
            let matches_environment = receipt.map(|r| r.plan.binding.valid());
            let action = match phase {
                InstallPhase::Absent => {
                    "Run plan with your host path, extension identities, intake and profile."
                }
                InstallPhase::Removing => {
                    "Resume remove with this installation ID. Preserve any foreign files reported."
                }
                InstallPhase::Conflict => {
                    "Inspect foreign or modified paths and move them aside before a repair or removal."
                }
                _ if matches_environment == Some(false) => {
                    "Restore the profile data directory or remove this installation before changing its binding."
                }
                InstallPhase::Partial => {
                    "Run repair with this installation ID and, if needed, --host pointing to the same binary."
                }
                _ => {
                    "Open Liquid with the bound profile and use the extension to check the native connection."
                }
            };
            Ok(
                json!({"phase":phase,"installation_id":id,"targets":paths,"binding_matches_environment":matches_environment,"action":action}),
            )
        }
        "plan" => {
            let p = plan.expect("plan");
            Ok(
                json!({"phase":phase,"targets":paths,"plan_id":p.id()?,"plan":p,"installation_id":id,
                "applicable":!conflicts && removing.is_none() && active.as_ref().is_none_or(|r|r.plan.id().ok()==p.id().ok())}),
            )
        }
        "apply" => {
            if conflicts || removing.is_some() {
                return Err(error(
                    "installation conflicts or removal pending; inspect doctor",
                ));
            }
            let p = plan.expect("plan");
            let d = dir.as_ref().expect("created directory");
            if let Some(r) = &active {
                if r.plan.id()? != p.id()? {
                    return Err(error(
                        "different active plan; review removal before rebinding",
                    ));
                }
            } else {
                let r = Receipt {
                    version: CURRENT_RECEIPT_VERSION,
                    installation_id: Uuid::new_v4(),
                    plan: p,
                };
                write_receipt(d, &r)?;
                active = Some(r);
            }
            let r = active.as_ref().expect("durable receipt");
            reconcile(&l, r, None)?;
            Ok(
                json!({"phase":"installed","installation_id":r.installation_id,"binding_id":r.plan.binding.binding_id}),
            )
        }
        "repair" | "remove" => {
            let requested = Uuid::parse_str(get(&args, "--installation-id")?)
                .map_err(|_| error("invalid installation ID"))?;
            if op == "remove" && id.is_none() && !conflicts {
                return Ok(json!({"phase":"absent"}));
            }
            if id != Some(requested) {
                return Err(error("installation ID differs; inspect doctor"));
            }
            let r = receipt.expect("matched ID");
            if op == "repair" {
                if removing.is_some() {
                    return Err(error("removal pending; resume removal with the same ID"));
                }
                reconcile(&l, r, args.get("--host").map(String::as_str))?;
                return Ok(json!({"phase":"installed","installation_id":id}));
            }
            let d = dir.as_ref().expect("reading existing receipt");
            if removing.is_none() {
                if conflicts {
                    return Err(error(
                        "foreign or modified files retained; inspect doctor before removal",
                    ));
                }
                fs::move_new(d, INSTALLED, REMOVING)?;
            }
            remove_own(&l, r)?;
            fs::unlink(d, REMOVING)?;
            Ok(json!({"phase":"absent","removed_installation":id}))
        }
        _ => unreachable!(),
    }
}
