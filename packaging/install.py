#!/usr/bin/env python3
"""Install, update, inspect, roll back or remove a signed Liquid bundle on Linux."""

import argparse
from contextlib import ExitStack, closing, contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sqlite3
import stat
import sys
import tempfile
import time

# Verifying an immutable bundle must not add a Python bytecode cache inside it.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent / "supply"))
from bundle import encode, verify  # noqa: E402 (private modules also resolve under python -I)

sys.path.insert(0, str(Path(__file__).resolve().parent))
import profile_data  # noqa: E402 (private modules also resolve under python -I)

TARGET = "x86_64-unknown-linux-gnu"
HEADLESS = ("liquid", "liquidd", "liquid-package")
DESKTOP = ("liquid-desktop", "liquid-native-host", "liquid-native-install")
MARK = ".liquid-install"
ID_PATTERN = re.compile("[0-9a-f]{64}")


class InstallError(Exception):
    pass


def fail(message):
    raise InstallError(message)


def exists(path):
    return os.path.lexists(path)


def mkdirs(path, private_leaf=False):
    """Never descend through a link or an untrusted writable ancestor."""
    path = path.absolute()
    if ".." in path.parts:
        fail(f"Ambiguous directory path: {path}")
    for component in [*reversed(path.parents), path]:
        try:
            st = component.lstat()
        except FileNotFoundError:
            try:
                component.mkdir(mode=0o700)
            except FileExistsError:
                pass
            st = component.lstat()
        sticky_temp = st.st_uid == 0 and bool(st.st_mode & stat.S_ISVTX)
        if (
            not stat.S_ISDIR(st.st_mode)
            or st.st_uid not in (0, os.getuid())
            or (st.st_mode & 0o022 and not sticky_temp)
        ):
            fail(f"Directory is not controlled by this user: {component}")
    if private_leaf and (st.st_uid != os.getuid() or st.st_mode & 0o077):
        fail(f"Expected a private, user-owned directory: {path}")


def directory_sync(path):
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def acquire_lock(fd, mode):
    # daemon-stop acknowledges the request before the daemon closes its descriptors.
    deadline = time.monotonic() + 1.5
    while True:
        try:
            fcntl.flock(fd, mode | fcntl.LOCK_NB)
            return
        except BlockingIOError:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise
            time.sleep(min(0.025, remaining))


def write_atomic(path, data, mode=0o600):
    fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=".write-")
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(data)
            os.fchmod(stream.fileno(), mode)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(tmp, path)
        directory_sync(path.parent)
    finally:
        Path(tmp).unlink(missing_ok=True)


def raw(path, limit=1024 * 1024):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        st = os.fstat(stream.fileno())
        if not stat.S_ISREG(st.st_mode) or st.st_size > limit:
            fail(f"Unexpected type or size: {path}")
        data = stream.read(limit + 1)
        if len(data) > limit:
            fail(f"File exceeds the permitted size: {path}")
        return data


def digest(value):
    return hashlib.sha256(value).hexdigest()


def load_state(control):
    state = json.loads(raw(control / "installation.json"))
    if state.get("format") != 1 or state.get("flavor") not in ("desktop", "headless"):
        fail("Unrecognized installation receipt")
    for key in ("active", "previous"):
        if state[key] is not None and not ID_PATTERN.fullmatch(state[key]):
            fail("Invalid release reference in the installation receipt")
    if digest(raw(control / "trusted.pem", 8192)) != state["trusted_key"]:
        fail("The installed signing key differs from the installation receipt")
    return state


def save(control, state):
    write_atomic(control / "installation.json", (json.dumps(state, sort_keys=True) + "\n").encode())


def links(flavor):
    return HEADLESS + (DESKTOP if flavor == "desktop" else ())


LAUNCHER = b"""#!/usr/bin/env python3
import fcntl, hashlib, json, os, sys, tempfile
from pathlib import Path
tool = Path(sys.argv[0]).name
control = Path(__file__).resolve().parent
root = control.parent
try:
    fd = os.open(control / "lock", os.O_RDONLY | os.O_NOFOLLOW)
    fcntl.flock(fd, fcntl.LOCK_SH)
    state = json.loads((control / "installation.json").read_bytes())
    release = control / "versions" / state["active"] / "payload"
    if state["portable"]:
        os.environ["LIQUID_DATA_DIR"] = str(root / "data")
    if tool == "liquid-package":
        os.close(fd)
        os.execv(sys.executable, [sys.executable, "-I", "-B", str(release / "share/liquid/installer/install.py"), "--root", str(root), *sys.argv[1:]])
    if tool not in ("liquid","liquidd","liquid-desktop","liquid-native-host","liquid-native-install"):
        raise ValueError("unknown executable")
    home = Path.home()
    config = Path(os.environ.get("XDG_CONFIG_HOME", home / ".config"))
    data = Path(os.environ.get("LIQUID_DATA_DIR", Path(os.environ.get("XDG_DATA_HOME", home / ".local/share")) / "liquid"))
    if not all(p.is_absolute() and ".." not in p.parts for p in (home, config, data)):
        raise ValueError("Liquid requires absolute profile and configuration directories")
    entry = json.dumps([str(home), str(config), "" if state["portable"] else str(data)]).encode()
    registry = control / "locations"
    registry.mkdir(mode=0o700, exist_ok=True)
    name = registry / hashlib.sha256(entry).hexdigest()
    if not name.exists():
        with tempfile.NamedTemporaryFile(dir=registry) as temp:
            temp.write(entry)
            temp.flush()
            os.fsync(temp.fileno())
            try:
                os.link(temp.name, name)
            except FileExistsError:
                pass
        sync = os.open(registry, os.O_RDONLY | os.O_DIRECTORY)
        os.fsync(sync)
        os.close(sync)
    os.set_inheritable(fd, True)
    os.execv(release / "bin" / tool, [tool, *sys.argv[1:]])
except (OSError, TypeError, ValueError, KeyError) as error:
    sys.exit("Liquid cannot launch this installation. Inspect it with the package manager. " + str(error))
"""


def menu(root):
    # Desktop Entry Specification quoting is separate from shell quoting.
    path = str(root / "bin/liquid-desktop")
    if any(ord(c) < 32 for c in path):
        fail("Control characters are not allowed in installation paths")
    arg = "".join("\\" + c if c in '"`$\\' else c for c in path).replace("%", "%%")
    arg = arg.replace("\\", "\\\\")
    return (
        "[Desktop Entry]\nVersion=1.0\nType=Application\nName=Liquid\n"
        "Comment=Download manager\nIcon=folder-download\nTerminal=false\n"
        f'Exec="{arg}"\nCategories=Network;FileTransfer;\n'
    ).encode()


def outlets(root, state):
    for tool in links(state["flavor"]):
        yield root / "bin" / tool, "../" + MARK + "/launch.py"
        if not state["portable"]:
            yield Path(state["user_bin"]) / tool, str(root / "bin" / tool)
    if not state["portable"] and state["flavor"] == "desktop":
        yield Path(state["applications"]) / "org.liquid.Liquid.desktop", menu(root)


def ours(path, contents):
    if isinstance(contents, str):
        return path.is_symlink() and os.readlink(path) == contents
    return path.is_file() and not path.is_symlink() and raw(path) == contents


def provision(root, state):
    entries = list(outlets(root, state))
    for path, contents in entries:
        mkdirs(path.parent)
        if exists(path) and not ours(path, contents):
            fail(f"An existing file belongs to another installation: {path}")
    for path, contents in entries:
        if exists(path):
            continue
        if isinstance(contents, str):
            path.symlink_to(contents)
        else:
            # Commit a fully written menu entry without replacing a user's file.
            with tempfile.NamedTemporaryFile(dir=path.parent) as temp:
                temp.write(contents)
                temp.flush()
                os.fchmod(temp.fileno(), 0o644)
                os.fsync(temp.fileno())
                os.link(temp.name, path)
        directory_sync(path.parent)


def applications_dir():
    return (
        Path(os.environ["XDG_DATA_HOME"])
        if os.environ.get("XDG_DATA_HOME")
        else Path.home() / ".local/share"
    ) / "applications"


def data_dir(root, portable):
    if portable:
        return root / "data"
    return Path(os.environ.get("LIQUID_DATA_DIR", applications_dir().parent / "liquid"))


@contextmanager
def offline_profiles(root, state, manifest=None):
    """Respect the daemon's own exclusive lock before switching profile readers."""
    bases = {row[2] for row in locations(root, state)}
    with ExitStack() as stack:
        for base in sorted(bases):
            stack.enter_context(offline_data_root(base, manifest))
        yield


def locations(root, state):
    home = Path.home()
    current = (
        home,
        Path(os.environ.get("XDG_CONFIG_HOME", home / ".config")),
        data_dir(root, state["portable"]),
    )
    result = {current}
    registry = root / MARK / "locations"
    if exists(registry):
        mkdirs(registry, private_leaf=True)
        for item in registry.iterdir():
            if not ID_PATTERN.fullmatch(item.name):
                continue
            contents = raw(item, 16384)
            if digest(contents) != item.name:
                fail(f"Changed package location record: {item}")
            h, c, d = json.loads(contents)
            paths = (Path(h), Path(c), root / "data" if state["portable"] else Path(d))
            if any(not p.is_absolute() or ".." in p.parts for p in paths):
                fail(f"Invalid package location record: {item}")
            result.add(paths)
    return result


@contextmanager
def offline_data_root(base, manifest, only_profile=None):
    if not base.is_absolute():
        fail("LIQUID_DATA_DIR must be absolute")
    profiles = base / "profiles"
    with ExitStack() as stack:
        if exists(profiles):
            mkdirs(profiles)
            for profile in profiles.iterdir():
                if only_profile and profile.name != only_profile:
                    continue
                if profile.is_symlink():
                    fail(f"Refusing linked profile: {profile}")
                if not profile.is_dir():
                    continue
                mkdirs(profile, private_leaf=True)
                lock = profile / "daemon.lock"
                db = profile / "state.sqlite"
                if not exists(db) and not exists(lock):
                    continue
                if exists(lock):
                    fd = os.open(lock, os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
                    stack.callback(os.close, fd)
                    if not stat.S_ISREG(os.fstat(fd).st_mode):
                        fail(f"Invalid profile lock: {lock}")
                    try:
                        acquire_lock(fd, fcntl.LOCK_EX)
                    except BlockingIOError:
                        fail(
                            f"Stop the daemon for profile {profile.name} before changing the installation"
                        )
                if manifest and exists(db):
                    if not stat.S_ISREG(db.lstat().st_mode):
                        fail(f"Unexpected profile database: {db}")
                    # The main DB and its WAL are read together, as the daemon reads them.
                    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True)) as conn:
                        version = conn.execute("PRAGMA user_version").fetchone()[0]
                    if version in (26, 27) or (
                        version and not manifest["schema_min"] <= version <= manifest["schema_max"]
                    ):
                        fail(
                            f"Profile {profile.name} uses schema {version}; this package accepts "
                            f"{manifest['schema_min']}–{manifest['schema_max']}. Experimental schema 26/27 requires its original build."
                        )
        yield


def verify_release(folder, key):
    manifest = verify(folder, key)
    if manifest["product"] != "liquid" or manifest["target"] != TARGET:
        fail("This package targets a different product, operating system or architecture")
    flavor = manifest["flavor"]
    if flavor not in ("desktop", "headless"):
        fail("Unrecognized package flavor")
    listed = {row["path"] for row in manifest["files"]}
    required = {"bin/" + tool for tool in links(flavor) if tool != "liquid-package"}
    # A signed earlier installer can be self-contained. Stage checks each new
    # manager's own application files; rollback accepts the original layout.
    required.update(
        ("share/liquid/installer/install.py", "share/liquid/installer/supply/bundle.py")
    )
    if not required <= listed:
        fail("The signed payload lacks part of this installation flavor")
    for binary in required:
        if binary.startswith("bin/") and not (folder / "payload" / binary).stat().st_mode & 0o100:
            fail(f"Required executable has no execute permission: {binary}")
    return manifest


def stage_release(control, bundle, key):
    manifest = verify_release(bundle, key)
    doc = encode(manifest)
    release_id = digest(doc)
    versions = control / "versions"
    versions.mkdir(exist_ok=True, mode=0o700)
    mkdirs(versions, private_leaf=True)
    dest = versions / release_id
    if exists(dest):
        if dest.is_symlink() or digest(raw(dest / "manifest.json", 16 * 1024 * 1024)) != release_id:
            fail("The installed package identity has changed")
        if verify_release(dest, key) != manifest:
            fail("Installed manifest differs from the signed update")
        return manifest, release_id
    with tempfile.TemporaryDirectory(prefix=".staging-", dir=control) as tmp:
        draft = Path(tmp) / "bundle"
        payload = draft / "payload"
        payload.mkdir(parents=True)
        (draft / "manifest.json").write_bytes(doc)
        (draft / "manifest.sig").write_bytes(raw(bundle / "manifest.sig", 4096))
        for row in manifest["files"]:
            src = bundle / "payload" / row["path"]
            dst = payload / row["path"]
            dst.parent.mkdir(parents=True, exist_ok=True)
            with os.fdopen(
                os.open(src, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb"
            ) as source:
                st = os.fstat(source.fileno())
                if not stat.S_ISREG(st.st_mode) or st.st_size != row["size"]:
                    fail("Package file changed during staging")
                with dst.open("xb") as output:
                    left = row["size"]
                    while left:
                        chunk = source.read(min(left, 1024 * 1024))
                        if not chunk:
                            fail("Package file truncated during staging")
                        output.write(chunk)
                        left -= len(chunk)
                    if source.read(1):
                        fail("Package file grew during staging")
                    output.flush()
                    os.fchmod(output.fileno(), stat.S_IMODE(st.st_mode))
                    os.fsync(output.fileno())
        if verify_release(draft, key) != manifest:
            fail("Package manifest changed during staging")
        for metadata in ("manifest.json", "manifest.sig"):
            with (draft / metadata).open("rb") as f:
                os.fsync(f.fileno())
        for directory, _, _ in os.walk(draft, topdown=False):
            directory_sync(directory)
        draft.rename(dest)
        directory_sync(versions)
    return manifest, release_id


def inspect_release(control, release_id, *, folder=None):
    if folder is None:
        folder = control / "versions" / release_id
    if folder.is_symlink() or digest(raw(folder / "manifest.json", 16 * 1024 * 1024)) != release_id:
        fail("Installed release identity changed")
    return verify_release(folder, control / "trusted.pem")


def prune(control, keep):
    """Quarantine only authenticated package trees. Leave modified files intact."""
    # Interrupted removals are discoverable on the next maintenance operation.
    preserved = [str(p) for p in sorted(control.glob(".retired-*"))]
    versions = control / "versions"
    for folder in versions.iterdir() if versions.exists() else []:
        if folder.name in keep:
            continue
        if not ID_PATTERN.fullmatch(folder.name):
            preserved.append(str(folder))
            continue
        try:
            inspect_release(control, folder.name)
        except (InstallError, OSError, ValueError, RuntimeError):
            preserved.append(str(folder))
            continue
        # Recheck the detached tree before deletion, without an auto-cleaning
        # temporary directory: a newly appeared user file must survive a race.
        trash = Path(tempfile.mkdtemp(prefix=".retired-", dir=control))
        detached = trash / "bundle"
        try:
            folder.rename(detached)
            directory_sync(versions)
            directory_sync(trash)
            inspect_release(control, folder.name, folder=detached)
        except (InstallError, OSError, ValueError, RuntimeError):
            if exists(detached):
                preserved.append(str(detached))
            else:
                trash.rmdir()
                preserved.append(str(folder))
            continue
        shutil.rmtree(detached)
        trash.rmdir()
        directory_sync(control)
    return preserved


def activate(root, control, state, manifest, release_id):
    if manifest["flavor"] != state["flavor"]:
        fail("Install the other flavor in a separate installation root")
    with offline_profiles(root, state, manifest):
        if state["active"] and state["active"] != release_id and state["flavor"] == "desktop":
            new_hash = next(
                e["sha256"] for e in manifest["files"] if e["path"] == "bin/liquid-native-host"
            )
            for record, _ in native_receipts(control, state, root):
                if record["plan"]["source_sha256"] != new_hash:
                    fail(
                        "Remove the existing browser binding in Liquid Settings, apply the package, then register the new host"
                    )
        provision(root, state)
        old = state["active"]
        if old != release_id:
            state["previous"] = old
            state["active"] = release_id
        state["highest"] = max(state["highest"], manifest["sequence"])
        save(control, state)
    return prune(control, {state["active"], state["previous"]})


def try_rmdir(path):
    try:
        path.rmdir()
    except FileNotFoundError:
        pass
    except OSError:
        if not path.is_dir() or not any(path.iterdir()):
            raise


def native_receipts(control, state, root):
    if state["flavor"] != "desktop" or not state["active"]:
        return
    seen = set()
    for home, config, data in sorted(locations(root, state)):
        native = config / "liquid/native-host"
        receipt = native / "removing-v1.json"
        if not exists(receipt):
            receipt = native / "installation-v1.json"
        if receipt in seen:
            continue
        seen.add(receipt)
        if not exists(receipt):
            continue
        # Use the authenticated native-host uninstaller for its own installations.
        # A manually supplied host or another standalone copy is independent.
        mkdirs(receipt.parent)
        record = json.loads(raw(receipt))
        src = Path(record["plan"]["source"])
        try:
            parts = src.relative_to(control / "versions").parts
        except ValueError:
            continue
        if (
            len(parts) != 4
            or not ID_PATTERN.fullmatch(parts[0])
            or parts[1:] != ("payload", "bin", "liquid-native-host")
        ):
            continue
        binding = record["plan"]["binding"]
        env = dict(
            os.environ,
            HOME=str(home),
            XDG_CONFIG_HOME=str(config),
            LIQUID_DATA_DIR=str(Path(binding["profile_directory"]).parent.parent),
        )
        yield record, env


def remove_browser_integration(control, state, root):
    for record, env in native_receipts(control, state, root):
        inspect_release(control, state["active"])
        executable = control / "versions" / state["active"] / "payload/bin/liquid-native-install"
        proc = subprocess.run(
            [executable, "remove", "--installation-id", record["installation_id"]],
            capture_output=True,
            timeout=30,
            env=env,
        )
        if proc.returncode or json.loads(proc.stdout).get("phase") != "absent":
            fail(
                "The browser host has changed. Inspect it with liquid-native-install doctor and retry."
            )


def initial_state(args, root):
    pub = raw(args.key, 8192)
    manifest = verify_release(args.bundle, args.key)
    state = dict(
        format=1,
        active=None,
        previous=None,
        highest=-1,
        flavor=manifest["flavor"],
        portable=args.portable,
        trusted_key=digest(pub),
        launcher_sha256=digest(LAUNCHER),
        user_bin=str(Path.home() / ".local/bin"),
        applications=str(applications_dir()),
    )
    for path, _ in outlets(root, state):
        if exists(path):
            fail(f"An existing file belongs to another installation: {path}")
    return state, pub


def perform(args):
    if sys.platform != "linux" or platform.machine() != "x86_64":
        fail("This installer has been implemented for Linux x86-64")
    root = args.root.absolute()
    control = root / MARK
    creating = args.command == "install"
    # Reject malformed signatures and pre-existing user launchers before creating a root.
    fresh = initial_state(args, root) if creating and not exists(control) else None
    if not exists(root) and not creating:
        if args.command == "uninstall":
            return {"state": "absent"}
        fail("Installation root is absent")
    mkdirs(root, private_leaf=True)
    if not exists(control):
        if not creating:
            if args.command == "uninstall":
                return {"state": "absent"}
            fail("No Liquid installation receipt here")
        if any(
            p.name != "data" or not args.portable or p.is_symlink() or not p.is_dir()
            for p in root.iterdir()
        ):
            fail("Choose an empty installation directory")
        control.mkdir(mode=0o700, exist_ok=True)
    mkdirs(control, private_leaf=True)
    fd = os.open(control / "lock", os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    with os.fdopen(fd, "r+b") as lock:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            fail("Invalid installation lock")
        try:
            mode = fcntl.LOCK_SH if args.command == "status" else fcntl.LOCK_EX
            acquire_lock(lock, mode)
            if not os.path.samestat(os.fstat(fd), (control / "lock").lstat()):
                fail("Installation was removed concurrently. Retry from the original installer.")
        except BlockingIOError:
            fail("Close Liquid clients and stop its daemons before changing this installation")
        receipt = control / "installation.json"
        key = control / "trusted.pem"
        if exists(receipt):
            state = load_state(control)
        else:
            if not creating:
                fail("Installation incomplete; retry install with the original public key")
            state, pub = fresh or initial_state(args, root)
            if exists(key) and raw(key, 8192) != pub:
                fail("A different public key is pinned here")
            if not exists(key):
                write_atomic(key, pub)
            # A power loss after this point leaves a removable, retryable receipt.
            save(control, state)
        if creating and (
            raw(args.key, 8192) != raw(key, 8192) or args.portable != state["portable"]
        ):
            fail("Installed layout or signing key differs. Use the pinned installation.")
        if args.command in ("install", "update"):
            candidate = verify_release(args.bundle, key)
            candidate_id = digest(encode(candidate))
            if candidate_id != state["active"] and candidate["sequence"] <= state["highest"]:
                fail(
                    "Package sequence is already used or older. Use rollback for the previous verified release."
                )
            if candidate["flavor"] != state["flavor"]:
                fail("Changing the installation flavor requires a separate root")
            manifest, ident = stage_release(control, args.bundle, key)
            if manifest != candidate or ident != candidate_id:
                fail("The signed package changed during installation")
            launcher = control / "launch.py"
            if exists(launcher):
                if digest(raw(launcher)) != state.get("launcher_sha256", digest(LAUNCHER)):
                    fail(f"The installed launcher has been modified: {launcher}")
            else:
                write_atomic(launcher, LAUNCHER, 0o755)
                state["launcher_sha256"] = digest(LAUNCHER)
            leftovers = activate(root, control, state, manifest, ident)
        elif args.command == "rollback":
            if not state["previous"]:
                fail("There is no previous package to restore")
            ident = state["previous"]
            leftovers = activate(root, control, state, inspect_release(control, ident), ident)
        elif args.command in ("prepare-profile", "profile-data-plan"):
            if not state["active"]:
                fail("There is no active release")
            base = data_dir(root, state["portable"])
            profile = profile_data.profile_path(base, args.profile)
            if args.command == "prepare-profile":
                mkdirs(profile.parent)
                inspect_release(control, state["active"])
                cli = control / "versions" / state["active"] / "payload/bin/liquid"
                # A manager-initiated profile does not pass through the executable launcher.
                registry = control / "locations"
                mkdirs(registry, private_leaf=True)
                home = Path.home()
                config = Path(os.environ.get("XDG_CONFIG_HOME", home / ".config"))
                if not config.is_absolute() or ".." in config.parts:
                    fail("Use an absolute XDG_CONFIG_HOME directory")
                row = json.dumps(
                    [str(home), str(config), "" if state["portable"] else str(base)]
                ).encode()
                record = registry / digest(row)
                if not exists(record):
                    write_atomic(record, row)
                return profile_data.reserve(
                    profile,
                    cli,
                    dict(os.environ, LIQUID_DATA_DIR=str(base)),
                    offline_data_root(base, None, profile.name),
                )
            if not exists(profile):
                fail("The selected profile is absent")
            with offline_data_root(base, None, profile.name):
                return profile_data.plan(profile)
        elif args.command == "status":
            manifest = inspect_release(control, state["active"]) if state["active"] else None
            return {
                "state": "installed" if manifest else "removed",
                "release": state["active"],
                "previous": state["previous"],
                "highest_sequence": state["highest"],
                "version": manifest and manifest["version"],
                "flavor": state["flavor"],
                "portable": state["portable"],
                "root": str(root),
            }
        else:
            if bool(args.remove_profile_data) != bool(args.confirm_plan):
                fail(
                    "Specify both --remove-profile-data NAME and the reviewed --confirm-plan SHA256"
                )
            with offline_profiles(root, state):
                removed_metadata = []
                if args.remove_profile_data:
                    profile = profile_data.profile_path(
                        data_dir(root, state["portable"]), args.remove_profile_data
                    )
                    if not exists(profile):
                        fail("The selected profile is absent")
                    mkdirs(profile, private_leaf=True)
                    reviewed = profile_data.plan(profile)
                    if reviewed["plan_id"] != args.confirm_plan or not reviewed["remove"]:
                        fail("The data plan has changed or has no owned metadata. Review it again.")
                remove_browser_integration(control, state, root)
                if args.remove_profile_data:
                    removed_metadata.append(profile_data.remove(profile, reviewed))
                state["active"] = state["previous"] = None
                save(control, state)
                leftovers = []
                for path, contents in outlets(root, state):
                    if not exists(path):
                        continue
                    mkdirs(path.parent)
                    if ours(path, contents):
                        path.unlink()
                        directory_sync(path.parent)
                    else:
                        leftovers.append(str(path))
                registry = control / "locations"
                if exists(registry):
                    for item in registry.iterdir():
                        if (
                            ID_PATTERN.fullmatch(item.name)
                            and digest(raw(item, 16384)) == item.name
                        ):
                            item.unlink()
                        else:
                            leftovers.append(str(item))
                    try_rmdir(registry)
                leftovers += prune(control, set())
                launcher = control / "launch.py"
                if exists(launcher):
                    if (
                        not launcher.is_symlink()
                        and launcher.is_file()
                        and digest(raw(launcher)) == state.get("launcher_sha256", digest(LAUNCHER))
                    ):
                        launcher.unlink()
                    else:
                        leftovers.append(str(launcher))
                # Leave modified package trees available for inspection. On a clean
                # uninstall remove the pin and state, so a fresh install can pin anew.
                versions = control / "versions"
                if (
                    (not exists(versions) or not any(versions.iterdir()))
                    and not exists(launcher)
                    and not any(control.glob(".retired-*"))
                ):
                    try_rmdir(versions)
                    receipt.unlink()
                    key.unlink()
                    (control / "lock").unlink()
                    try_rmdir(control)
                    try_rmdir(root / "bin")
                    try_rmdir(root)
            return {
                "state": "removed",
                "removed_metadata": removed_metadata,
                "preserved": leftovers,
                "data": str(data_dir(root, state["portable"])),
            }
        return {
            "state": "installed",
            "release": state["active"],
            "previous": state["previous"],
            "version": manifest["version"]
            if args.command != "rollback"
            else inspect_release(control, ident)["version"],
            "preserved": leftovers,
            "bin": str(root / "bin"),
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.home() / ".local/lib/liquid")
    commands = parser.add_subparsers(required=True, dest="command")
    add = commands.add_parser("install", help="pin the release public key and install the package")
    add.add_argument("bundle", type=Path)
    add.add_argument("--key", type=Path, required=True)
    add.add_argument("--portable", action="store_true")
    commands.add_parser("update", help="install a newer signed package").add_argument(
        "bundle", type=Path
    )
    commands.add_parser(
        "rollback", help="activate the previously installed package if its schema fits"
    )
    commands.add_parser(
        "status", help="verify the active package and show the installation receipt"
    )
    commands.add_parser(
        "prepare-profile", help="initialize a new profile with durable ownership evidence"
    ).add_argument("profile")
    commands.add_parser(
        "profile-data-plan", help="review exactly which profile metadata can be removed"
    ).add_argument("profile")
    uninstall = commands.add_parser(
        "uninstall", help="remove verified program files; profiles are preserved by default"
    )
    uninstall.add_argument("--remove-profile-data", metavar="NAME")
    uninstall.add_argument("--confirm-plan", metavar="SHA256")
    args = parser.parse_args()
    try:
        result = perform(args)
    except (
        InstallError,
        OSError,
        ValueError,
        KeyError,
        sqlite3.Error,
        RuntimeError,
        subprocess.SubprocessError,
    ) as error:
        parser.exit(1, f"Liquid package: {error}\n")
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
