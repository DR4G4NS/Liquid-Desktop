use super::*;

#[cfg(target_os = "linux")]
fn linux_power(root: &Path) -> Option<bool> {
    let mut batteries = Vec::new();
    let mut online = None;
    for entry in std::fs::read_dir(root).ok()?.take(32).flatten() {
        let read = |key: &str| {
            std::fs::read_to_string(entry.path().join(key))
                .ok()
                .map(|v| v.trim().to_owned())
        };
        match read("type").as_deref() {
            Some("Battery") => batteries.push(match read("status").as_deref() {
                Some("Discharging") => Some(true),
                Some("Charging" | "Full" | "Not charging") => Some(false),
                _ => None,
            }),
            Some("Mains" | "USB" | "USB_C") => {
                if let Some(v) = read("online")
                    && matches!(v.as_str(), "0" | "1")
                {
                    online = Some(online.unwrap_or(false) || v == "1");
                }
            }
            _ => (),
        }
    }
    if let Some(connected) = online {
        return Some(!connected && !batteries.is_empty());
    }
    if batteries.contains(&Some(true)) {
        Some(true)
    } else if batteries.is_empty() || batteries.contains(&None) {
        None
    } else {
        Some(false)
    }
}
async fn observe_battery() -> Option<bool> {
    #[cfg(target_os = "linux")]
    {
        tokio::task::spawn_blocking(|| linux_power(Path::new("/sys/class/power_supply")))
            .await
            .ok()
            .flatten()
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status = SYSTEM_POWER_STATUS::default();
        // Windows writes one SYSTEM_POWER_STATUS value to this live stack slot.
        if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
            return None;
        }
        match status.ACLineStatus {
            0 => Some(true),
            1 => Some(false),
            _ => None,
        }
    }
    #[cfg(target_os = "macos")]
    {
        let output = tokio::time::timeout(
            Duration::from_secs(2),
            tokio::process::Command::new("/usr/bin/pmset")
                .kill_on_drop(true)
                .args(["-g", "batt"])
                .output(),
        )
        .await
        .ok()?
        .ok()?;
        if !output.status.success() {
            return None;
        }
        let first = std::str::from_utf8(&output.stdout).ok()?.lines().next()?;
        if first.contains("'Battery Power'") {
            Some(true)
        } else if first.contains("'AC Power'") {
            Some(false)
        } else {
            None
        }
    }
    #[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
    {
        None
    }
}
#[cfg(windows)]
fn windows_metering() -> Option<bool> {
    use windows_sys::Win32::{
        Foundation::{FreeLibrary, WIN32_ERROR},
        Networking::WinSock::{
            NL_NETWORK_CONNECTIVITY_HINT, NetworkConnectivityCostHintFixed,
            NetworkConnectivityCostHintUnrestricted, NetworkConnectivityCostHintVariable,
        },
        System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
    };
    type Query = unsafe extern "system" fn(*mut NL_NETWORK_CONNECTIVITY_HINT) -> WIN32_ERROR;
    // Resolve the optional Windows 10 2004 API from System32. Earlier releases
    // retain their normal daemon startup and report an unknown observation.
    let module = unsafe {
        LoadLibraryExW(
            windows_sys::core::w!("iphlpapi.dll"),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        return None;
    }
    let proc = unsafe { GetProcAddress(module, c"GetNetworkConnectivityHint".as_ptr().cast()) };
    let result = proc.and_then(|proc| {
        // The SDK declares this exact system ABI in netioapi.h. The DLL stays
        // loaded until after the synchronous query and its output are consumed.
        let query: Query = unsafe { std::mem::transmute(proc) };
        let mut hint = NL_NETWORK_CONNECTIVITY_HINT::default();
        if unsafe { query(&mut hint) } != 0 {
            return None;
        }
        let cost = hint.ConnectivityCost;
        if hint.Roaming
            || hint.OverDataLimit
            || hint.ApproachingDataLimit
            || cost == NetworkConnectivityCostHintFixed
            || cost == NetworkConnectivityCostHintVariable
        {
            Some(true)
        } else if cost == NetworkConnectivityCostHintUnrestricted {
            Some(false)
        } else {
            None
        }
    });
    unsafe {
        FreeLibrary(module);
    }
    result
}
async fn metering() -> Option<bool> {
    #[cfg(target_os = "linux")]
    {
        let bin = "/usr/bin/busctl";
        let output = tokio::time::timeout(
            Duration::from_secs(2),
            tokio::process::Command::new(bin)
                .kill_on_drop(true)
                .args([
                    "--system",
                    "--timeout=1s",
                    "get-property",
                    "org.freedesktop.NetworkManager",
                    "/org/freedesktop/NetworkManager",
                    "org.freedesktop.NetworkManager",
                    "Metered",
                ])
                .output(),
        )
        .await
        .ok()?
        .ok()?;
        if output.status.success() {
            match output.stdout.trim_ascii() {
                b"u 1" | b"u 3" => return Some(true),
                b"u 2" | b"u 4" => return Some(false),
                _ => (),
            }
        }
    }
    #[cfg(windows)]
    {
        tokio::task::spawn_blocking(windows_metering)
            .await
            .ok()
            .flatten()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
fn cap(policy: &ConditionPolicy, battery: Option<bool>, metered: Option<bool>) -> Option<u64> {
    [
        policy
            .battery_bytes_per_second
            .filter(|_| battery != Some(false)),
        policy
            .metered_bytes_per_second
            .filter(|_| metered != Some(false)),
    ]
    .into_iter()
    .flatten()
    .min()
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct DirectoryIdentity {
    object: liquid_protocol::file_identity::LocalFileIdentity,
    filesystem: Option<u128>,
    created: Option<Duration>,
}

struct VolumeObservation {
    identity: DirectoryIdentity,
    writable: bool,
}

fn observe_volume(path: &Path) -> Option<VolumeObservation> {
    use std::fs::OpenOptions;
    let mut open = OpenOptions::new();
    open.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Follow the selected mount or symlink and inspect the target descriptor.
        open.custom_flags(libc::O_DIRECTORY | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
        };
        open.access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    }
    let file = open.open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_dir() {
        return None;
    }
    let object = liquid_protocol::file_identity::identify(&file).ok()?;
    let created = metadata
        .created()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    #[cfg(unix)]
    let (filesystem, writable) = {
        use std::os::fd::AsRawFd;
        let fd = file.as_raw_fd();
        let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
        // fstatvfs fills the structure on success and faccessat checks the
        // effective user's rights relative to this same live directory.
        let info = unsafe {
            if libc::fstatvfs(fd, info.as_mut_ptr()) != 0 {
                return None;
            }
            info.assume_init()
        };
        let may_write = unsafe {
            libc::faccessat(fd, c".".as_ptr(), libc::W_OK | libc::X_OK, libc::AT_EACCESS) == 0
        };
        (
            Some(u128::from(info.f_fsid)),
            info.f_flag & libc::ST_RDONLY == 0 && may_write,
        )
    };
    #[cfg(windows)]
    let (filesystem, writable) = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ADD_FILE, FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
        };
        let writable = OpenOptions::new()
            .access_mode(FILE_ADD_FILE | FILE_TRAVERSE | FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .ok()
            .and_then(|f| liquid_protocol::file_identity::identify(&f).ok())
            .as_ref()
            == Some(&object);
        (None, writable)
    };
    #[cfg(not(any(unix, windows)))]
    let (filesystem, writable) = (None, false);
    Some(VolumeObservation {
        identity: DirectoryIdentity {
            object,
            filesystem,
            created,
        },
        writable: writable && !metadata.permissions().readonly(),
    })
}

// Flattening retains the settings shape previously written by ConditionPolicy.
// A legacy record acquires its binding at its first readable observation.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct SavedConditions {
    #[serde(flatten)]
    policy: ConditionPolicy,
    #[serde(default)]
    selection_generation: u64,
    #[serde(default)]
    volume_identity: Option<DirectoryIdentity>,
}
fn read_conditions(db: &Connection) -> Result<SavedConditions, Problem> {
    db.query_row("SELECT v FROM settings WHERE k='conditions'", [], |r| {
        r.get(0)
    })
    .optional()
    .map_err(db_err)?
    .map(decode)
    .transpose()
    .map(Option::unwrap_or_default)
}
fn commit_observation(
    db: &mut Connection,
    previous: &SavedConditions,
    policy: ConditionPolicy,
    observed: Option<VolumeObservation>,
) -> Result<Option<bool>, Problem> {
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(db_err)?;
    if &read_conditions(&tx)? != previous {
        return Ok(None);
    }
    let mut next = previous.clone();
    if next.policy.required_volume != policy.required_volume {
        next.selection_generation = next.selection_generation.checked_add(1).ok_or_else(full)?;
        next.volume_identity = None;
    }
    next.policy = policy;
    let available = if next.policy.required_volume.is_none() {
        true
    } else if let Some(v) = observed {
        next.volume_identity.get_or_insert(v.identity.clone()) == &v.identity && v.writable
    } else {
        false
    };
    if next != *previous {
        tx.execute("INSERT INTO settings(k,v) VALUES('conditions',?) ON CONFLICT(k) DO UPDATE SET v=excluded.v",[encode(&next)?]).map_err(db_err)?;
    }
    tx.commit().map_err(db_err)?;
    Ok(Some(available))
}
fn inspect_conditions(
    db: &mut Connection,
    change: Option<&ConditionPolicy>,
) -> Result<(ConditionPolicy, bool), Problem> {
    for _ in 0..4 {
        let previous = read_conditions(db)?;
        let policy = change.unwrap_or(&previous.policy);
        // A remote mount can be slow. Never hold a SQLite transaction across this probe.
        let observed = policy.required_volume.as_deref().and_then(observe_volume);
        if let Some(available) = commit_observation(db, &previous, policy.clone(), observed)? {
            return Ok((policy.clone(), available));
        }
    }
    Err(busy())
}
impl AutomationService {
    pub(crate) async fn conditions(&self) -> Result<Conditions, Problem> {
        self.observe_conditions(None).await
    }
    async fn observe_conditions(
        &self,
        change: Option<ConditionPolicy>,
    ) -> Result<Conditions, Problem> {
        let (policy, volume_available) = self
            .op(move |db| inspect_conditions(db, change.as_ref()))
            .await?;
        let on_battery = if policy.battery_bytes_per_second.is_some() {
            observe_battery().await
        } else {
            None
        };
        let metered = if policy.metered_bytes_per_second.is_some() {
            metering().await
        } else {
            None
        };
        let effective_cap = cap(&policy, on_battery, metered);
        self.engine.set_environment_cap(effective_cap)?;
        Ok(Conditions {
            policy,
            on_battery,
            metered,
            effective_cap,
            volume_available,
        })
    }
    pub(super) async fn set_conditions(
        &self,
        p: ConditionPolicy,
    ) -> Result<AutomationReply, Problem> {
        if !liquid_protocol::valid_rate(p.battery_bytes_per_second)
            || !liquid_protocol::valid_rate(p.metered_bytes_per_second)
            || p.required_volume
                .as_deref()
                .is_some_and(|p| !p.is_absolute() || p.as_os_str().len() > 1024)
        {
            return Err(invalid());
        }
        Ok(AutomationReply::Conditions(
            self.observe_conditions(Some(p)).await?,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_observations_respect_the_stricter_configured_limit() {
        let p = ConditionPolicy {
            battery_bytes_per_second: Some(100),
            metered_bytes_per_second: Some(20),
            required_volume: None,
        };
        assert_eq!(cap(&p, None, None), Some(20));
        assert_eq!(cap(&p, None, Some(false)), Some(100));
        assert_eq!(cap(&p, Some(false), Some(false)), None);
    }
}

#[cfg(all(target_os = "linux", test))]
mod linux_tests {
    use super::*;
    #[test]
    fn power_supply_transitions_ignore_missing_or_unknown_signals() {
        let root = tempfile::tempdir().unwrap();
        let battery = root.path().join("BAT0");
        let ac = root.path().join("AC");
        std::fs::create_dir(&battery).unwrap();
        std::fs::write(battery.join("type"), "Battery\n").unwrap();
        assert_eq!(linux_power(root.path()), None);
        std::fs::write(battery.join("status"), "Discharging\n").unwrap();
        assert_eq!(linux_power(root.path()), Some(true));
        std::fs::create_dir(&ac).unwrap();
        std::fs::write(ac.join("type"), "Mains\n").unwrap();
        std::fs::write(ac.join("online"), "1\n").unwrap();
        assert_eq!(linux_power(root.path()), Some(false));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod volume_tests {
    use super::*;
    use std::fs;
    fn open(path: &Path) -> Connection {
        let db = Connection::open(path).unwrap();
        db.busy_timeout(Duration::from_secs(2)).unwrap();
        db.execute_batch("CREATE TABLE IF NOT EXISTS settings(k TEXT PRIMARY KEY,v TEXT NOT NULL)")
            .unwrap();
        db
    }
    #[test]
    fn missing_mount_first_appearance_and_underlying_directory_survive_daemon_restart() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("volume");
        let mounted = tempfile::tempdir().unwrap();
        let db_path = root.path().join("profile.sqlite");
        let mut db = open(&db_path);
        let policy = ConditionPolicy {
            required_volume: Some(path.clone()),
            ..Default::default()
        };
        assert!(!inspect_conditions(&mut db, Some(&policy)).unwrap().1);
        assert!(read_conditions(&db).unwrap().volume_identity.is_none());
        symlink(mounted.path(), &path).unwrap();
        assert!(inspect_conditions(&mut db, None).unwrap().1);
        let bound = read_conditions(&db).unwrap();
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(!inspect_conditions(&mut db, Some(&policy)).unwrap().1);
        drop(db);
        let mut db = open(&db_path);
        let changed_cap = ConditionPolicy {
            battery_bytes_per_second: Some(2_000_000),
            ..policy.clone()
        };
        assert!(!inspect_conditions(&mut db, Some(&changed_cap)).unwrap().1);
        assert_eq!(
            read_conditions(&db).unwrap().volume_identity,
            bound.volume_identity
        );
        fs::rename(&path, root.path().join("underlying")).unwrap();
        symlink(mounted.path(), &path).unwrap();
        assert!(inspect_conditions(&mut db, None).unwrap().1);
        assert_eq!(
            read_conditions(&db).unwrap().selection_generation,
            bound.selection_generation
        );
        fs::remove_file(&path).unwrap();
        fs::rename(root.path().join("underlying"), &path).unwrap();
        assert!(
            inspect_conditions(&mut db, Some(&ConditionPolicy::default()))
                .unwrap()
                .1
        );
        assert!(inspect_conditions(&mut db, Some(&changed_cap)).unwrap().1);
        assert_ne!(
            read_conditions(&db).unwrap().volume_identity,
            bound.volume_identity
        );
    }
    #[test]
    fn stale_observer_cannot_bind_after_concurrent_clear_and_reselection() {
        let root = tempfile::tempdir().unwrap();
        let db_path = root.path().join("profile.sqlite");
        let path = root.path().join("device");
        let mut a = open(&db_path);
        let mut b = open(&db_path);
        let policy = ConditionPolicy {
            required_volume: Some(path.clone()),
            ..Default::default()
        };
        // Emulate an older profile with the original flattened policy shape.
        a.execute(
            "INSERT INTO settings VALUES('conditions',?)",
            [encode(&policy).unwrap()],
        )
        .unwrap();
        let earlier = read_conditions(&a).unwrap();
        assert_eq!(earlier.selection_generation, 0);
        fs::create_dir(&path).unwrap();
        let old = observe_volume(&path);
        inspect_conditions(&mut b, Some(&ConditionPolicy::default())).unwrap();
        fs::rename(&path, root.path().join("ejected")).unwrap();
        assert!(!inspect_conditions(&mut b, Some(&policy)).unwrap().1);
        assert!(
            commit_observation(&mut a, &earlier, policy.clone(), old)
                .unwrap()
                .is_none()
        );
        assert!(read_conditions(&a).unwrap().volume_identity.is_none());
        fs::create_dir(&path).unwrap();
        assert!(inspect_conditions(&mut a, None).unwrap().1);
        let replacement = read_conditions(&a).unwrap().volume_identity.unwrap();
        assert_eq!(replacement, observe_volume(&path).unwrap().identity);
        assert_ne!(
            replacement,
            observe_volume(&root.path().join("ejected"))
                .unwrap()
                .identity
        );
    }
}
