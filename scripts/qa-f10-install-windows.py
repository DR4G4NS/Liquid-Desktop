#!/usr/bin/env python3
"""Exercise a Windows portable ZIP in isolation or an MSI in a clean QA account."""

import argparse
import ctypes
import errno
import hashlib
import json
import os
import platform
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import zipfile
from ctypes import wintypes
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path, PurePosixPath

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "packaging"))
from windows import (
    DESKTOP,
    HEADLESS,
    PORTABLE_MARKER,
    SOURCE,
    guid,
    msi_version,
    pe,
    portable_guide,
)


def msi_failure_summary(words):
    """Keep only action identifiers and numeric errors from a temporary MSI log."""
    try:
        with Path(words[words.index("/l*v") + 1]).open("rb") as log:
            text = log.read(4 * 1024 * 1024).replace(b"\0", b"").decode("ascii", "ignore")
    except (ValueError, IndexError, OSError):
        return "installer log unavailable"
    actions = re.findall(r"Action ended \d+:\d+:\d+: (\w{1,64})\. Return value 3\.", text)
    errors = re.findall(r"\bError (\d{3,5})\b", text)
    return f"failed MSI actions={actions[:10]}, error codes={errors[:10]}"


def run(*words, env=None):
    r = subprocess.run(
        words, env=env, capture_output=True, timeout=120, check=False,
    )
    if r.returncode:
        detail = (msi_failure_summary(words) if words[0] == "msiexec.exe"
                  else r.stderr[-1500:].decode("utf-8", "replace"))
        raise RuntimeError(f"{words[0]} exited with {r.returncode}: {detail}")
    return r.stdout.decode("utf-8").strip()


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def visible_window(pid):
    user = ctypes.windll.user32
    found = []
    callback = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user.EnumWindows.argtypes = [callback, wintypes.LPARAM]
    user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user.IsWindowVisible.argtypes = [wintypes.HWND]
    user.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]

    @callback
    def owned(hwnd, unused):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user.IsWindowVisible(hwnd):
            rect = wintypes.RECT()
            if user.GetWindowRect(hwnd, ctypes.byref(rect)) and rect.right - rect.left >= 500:
                found.append(hwnd)
        return True

    user.EnumWindows(owned, 0)
    return found[0] if found else None


def check_input(a):
    if os.name != "nt":
        raise ValueError("run this acceptance test on Windows")
    if digest(a.zip) != a.zip_sha256:
        raise ValueError("ZIP digest differs from the reviewed package report")
    if a.upgrade_from or a.upgrade_from_sha256:
        if not a.portable_only or not a.upgrade_from or not a.upgrade_from_sha256:
            raise ValueError("specify --upgrade-from and its digest with --portable-only")
        if digest(a.upgrade_from) != a.upgrade_from_sha256 or a.upgrade_from_sha256 == a.zip_sha256:
            raise ValueError("provide a different ZIP matching its reviewed digest")
    if a.upgrade_from_msi or a.upgrade_from_msi_sha256:
        if a.portable_only or not a.upgrade_from_msi or not a.upgrade_from_msi_sha256:
            raise ValueError("provide --upgrade-from-msi and its digest only for installer tests")
        if (
            digest(a.upgrade_from_msi) != a.upgrade_from_msi_sha256
            or a.upgrade_from_msi_sha256 == a.msi_sha256
        ):
            raise ValueError("provide a different MSI matching its reviewed digest")
    if a.portable_only:
        if a.msi or a.msi_sha256 or a.require_signature or a.administrative_image:
            raise ValueError("do not pass MSI options when testing only the portable ZIP")
        return
    if a.require_static_crt:
        raise ValueError("--require-static-crt is a check for --portable-only")
    if not a.msi or not a.msi_sha256 or digest(a.msi) != a.msi_sha256:
        raise ValueError("an MSI and its reviewed digest are required for installer tests")
    if not a.require_signature:
        return
    for msi in (a.msi, a.upgrade_from_msi):
        if not msi:
            continue
        validity = run(
            "powershell.exe",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-AuthenticodeSignature -LiteralPath $env:LIQUID_QA_MSI).Status.ToString()",
            env=dict(os.environ, LIQUID_QA_MSI=str(msi.resolve())),
        )
        if validity != "Valid":
            raise ValueError("Authenticode chain is not valid in this account")


def unpack(archive, folder):
    names = set()
    for info in archive.infolist():
        entry = info.filename
        path = PurePosixPath(entry)
        folded = entry.casefold()
        if (
            entry != info.orig_filename or not path.parts
            or path.is_absolute() or path.as_posix() != entry
            or ".." in path.parts or folded in names
            or any(c in entry for c in '<>:"\\|?*')
            or any(p.endswith((" ", ".")) for p in path.parts)
        ):
            raise ValueError("unexpected or duplicate ZIP member")
        names.add(folded)
    archive.extractall(folder)


def relocate(folder, destination):
    # Windows can keep executables locked briefly after the shutdown ACK.
    deadline = time.monotonic() + 10
    while True:
        try:
            folder.rename(destination)
            return
        except PermissionError:
            if time.monotonic() > deadline:
                raise
            time.sleep(0.1)


def wait_for_shutdown(profile):
    # Shutdown acknowledges the command before SQLite has closed. Renaming
    # an executable can succeed even while its process owns the profile lock.
    import msvcrt

    deadline = time.monotonic() + 15
    with (profile / "daemon.lock").open("rb") as lock:
        while True:
            try:
                msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            except OSError as error:
                if error.errno != errno.EACCES or time.monotonic() >= deadline:
                    raise
                time.sleep(0.05)
            else:
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
                return


def portable_browser_plan(app, profile, isolated, inherited):
    """Compare DPAPI-bound plans without registering a host or retaining the sealed value."""
    Path(isolated["LOCALAPPDATA"]).mkdir(exist_ok=True)
    host = app / "bin/liquid-native-host.exe"

    def binding(root, env):
        plan = json.loads(
            run(root / "liquid-native-install.exe", "package", "--profile", profile,
                "--intake", app, env=env)
        )
        if (
            Path(plan["host"]) != host
            or plan["host_sha256"] != digest(host)
            or len(plan["manifests"]) != 2
            or any(Path(m["contents"]["path"]) != host for m in plan["manifests"])
        ):
            raise ValueError("portable browser host path or digest mismatch")
        return plan["binding_id"]

    launcher = binding(app, inherited)
    if binding(app / "bin", isolated) != launcher:
        raise ValueError("portable browser binding requires the launcher's environment")
    if binding(app / "bin", inherited) == launcher:
        raise ValueError("direct invocation ignored explicit LIQUID_DATA_DIR")


def replace_components(app, staged, previous, owned):
    """Keep data, partial files and chosen destinations at their original paths."""
    previous.mkdir()
    for name in sorted(owned):
        relocate(app / name, previous / name)
    for name in sorted(owned):
        relocate(staged / name, app / name)


def check_update(archive, app, names, profile, env):
    """Exercise a clean package refresh without simulating a schema migration."""
    work = app.parent
    staged, previous = work / "actualización", work / "anterior"
    with zipfile.ZipFile(archive) as package:
        unpack(package, staged)
    owned = names | {"bin", "README.txt"}
    if {p.name for p in staged.iterdir()} != owned:
        raise ValueError("unexpected files in the staged update")
    cli = app / "liquid.exe"
    try:
        appearance = run(
            cli, "--profile", profile, "--json", "appearance",
            "--compact", "on", "--confirm-exit", "off", "--revision", "0", env=env,
        )
        if json.loads(appearance)["reply"]["data"]["appearance"] != {
            "revision": 1, "compact": True, "confirm_exit": False,
        }:
            raise ValueError("portable launcher did not confirm the appearance settings")
        # Keep a real, unstarted queue entry alongside the two terminal jobs.
        hold = run(
            cli, "--profile", profile, "--json", "add", "http://127.0.0.1:1/held",
            "--hold", "--output", app / "held.bin", env=env,
        )
        pending = json.loads(hold)["reply"]["data"]
        catalog = run(cli, "--profile", profile, "--json", "jobs", "list", env=env)
        jobs = json.loads(catalog)["reply"]["data"]["entries"]
        ids = {row["job"]["state"]: row["job"]["id"] for row in jobs}
        if (
            len(jobs) != 3 or ids.keys() != {"completed", "failed", "held"}
            or ids["held"] != pending["id"] or pending["generation"] != 0
        ):
            raise ValueError("missing jobs before portable refresh")
    finally:
        run(cli, "--profile", profile, "daemon-stop", env=env)
        wait_for_shutdown(app / "data/profiles" / profile)

    def user_files():
        return {
            p.relative_to(app): digest(p) for p in app.rglob("*")
            if p.relative_to(app).parts[0] not in owned and p.is_file()
        }

    preserved = user_files()
    marker = app / "bin/liquid.portable"
    marker.write_bytes(b"Liquid portable v2\n")
    for program in (cli, app / "bin/liquid.exe"):
        rejected = subprocess.run(
            [program, "--profile", profile, "jobs", "list"],
            env=env, capture_output=True, timeout=20, check=False,
        )
        if rejected.returncode == 0:
            run(program, "--profile", profile, "daemon-stop", env=env)
            raise ValueError("a corrupt portable marker opened a profile")
        if b"liquid.portable" not in rejected.stderr or rejected.stdout:
            raise ValueError("the portable marker error is missing or unclear")
    marker.unlink()
    for name in names & {"liquid.exe", "liquid-desktop.exe"}:
        result = subprocess.run(
            [app / name, "--version"], capture_output=True, timeout=10, env=env, check=False,
            stdin=subprocess.DEVNULL,
        )
        if result.returncode != 1 or result.stdout or b"liquid.portable" not in result.stderr:
            raise ValueError("missing portable marker did not stop the launcher")
        if str(work).encode("utf-8") in result.stderr:
            raise ValueError("launcher error exposed a private path")
    replace_components(app, staged, previous, owned)
    if preserved != user_files():
        raise ValueError("portable refresh changed profile or destination files")
    return ids


def native_recovery(cli, root, refresh=None):
    recovery = runpy.run_path(str(Path(__file__).with_name("qa-f10-native-recovery.py")))
    with ThreadingHTTPServer(("127.0.0.1", 0), recovery["Asset"]) as origin:
        origin.requests = []
        origin.paused = threading.Event()
        runner = threading.Thread(target=origin.serve_forever)
        runner.start()
        try:
            proof = recovery["exercise"](cli, root, origin, after_shutdown=refresh)
        finally:
            origin.shutdown()
            runner.join()
    (profile,) = (root / "data/profiles").iterdir()
    wait_for_shutdown(profile)
    return profile, proof


def check_path_case(app, common, entries, env):
    """A differently cased Windows data path must use the running profile."""
    def daemon_pid():
        return int(run(
            "powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
            "Get-Process -Name liquidd | Where-Object { $_.Path -eq $env:LIQUID_QA_DAEMON }"
            " | Select-Object -ExpandProperty Id",
            env=dict(env, LIQUID_QA_DAEMON=str(app / "bin/liquidd.exe")),
        ))

    owner = daemon_pid()
    alias = app.with_name(app.name.upper()) / "DATA"
    if not alias.samefile(app / "data"):
        raise ValueError("portable test needs a case-insensitive Windows directory")
    catalog = run(
        app / "bin/liquid.exe", *common, "jobs", "list",
        env=dict(env, LIQUID_DATA_DIR=str(alias)),
    )
    if daemon_pid() != owner or json.loads(catalog)["reply"]["data"]["entries"] != entries:
        raise ValueError("the case variant changed the daemon or the portable queue")


def check_portable(a):
    with tempfile.TemporaryDirectory(prefix="Liquid QA á 東京 ") as temp:
        work = Path(temp)
        app = work / "portable primero"
        with zipfile.ZipFile(a.zip) as archive:
            unpack(archive, app)
        tools = HEADLESS + (DESKTOP if a.flavor == "desktop" else ())
        names = {name + ".exe" for name in tools}
        if {p.name for p in app.iterdir()} != names | {"README.txt", "bin"}:
            raise ValueError("unexpected root files in portable ZIP")
        guide = (app / "README.txt").read_text(encoding="utf-8-sig")
        heading = guide.partition("\n")[0].split()
        if len(heading) != 8 or heading[:2] != ["Liquid", "Portable"] or heading[-1] != a.flavor:
            raise ValueError("unexpected portable edition or header")
        version = heading[2]
        msi_version(version)
        if not all(word in guide for word in ("Español", "English", "daemon-stop")):
            raise ValueError("incomplete portable instructions")
        for document in ("AUXILIARES-WINDOWS.md", "PORTABLE.md"):
            if not (app / "bin/docs" / document).is_file():
                raise ValueError("missing Windows portable instructions")
        if (app / "bin/liquid.portable").read_bytes() != PORTABLE_MARKER:
            raise ValueError("portable marker mismatch")
        if {p.name for p in (app / "bin").glob("*.exe")} != names:
            raise ValueError("unexpected executable set")
        hashes = {}
        for name in sorted(names):
            hashes[name] = digest(app / "bin" / name)
            if hashes[name] != digest(a.portable_only / name):
                raise ValueError("packaged executable differs from the native build")
            if pe(app / name) != (2 if name == "liquid-desktop.exe" else 3):
                raise ValueError("wrong launcher subsystem")
        runtime_dlls = None
        if any(shutil.which(tool) for tool in ("dumpbin", "objdump", "llvm-objdump")):
            from supply.native_inputs import imports

            # The CLI, daemon and browser tools share one console launcher.
            # Inspect every distinct executable once.
            entrypoints = {digest(app / name): app / name for name in sorted(names)}
            runtime_dlls = sorted({
                dll for exe in [*entrypoints.values(), *sorted((app / "bin").glob("*.exe"))]
                for dll in imports(exe, "x86_64-pc-windows-msvc")
                if dll.startswith(("vcruntime", "msvcp1", "msvcr1", "concrt", "vccorlib"))
            })
        if a.require_static_crt and runtime_dlls is None:
            raise ValueError("--require-static-crt needs Dumpbin or Objdump")
        if a.require_static_crt and runtime_dlls:
            raise ValueError("portable build imports Visual C++ runtime DLLs: " + ", ".join(runtime_dlls))
        check_version(app, version, work)
        if a.flavor == "desktop":
            for browser in ("firefox", "chromium"):
                json.loads((app / "bin/extensions" / browser / "manifest.json").read_bytes())
            run(app / "liquid-desktop.exe", "--version")

        refresh = None
        if a.upgrade_from:
            staged, app = app, work / "versión anterior"
            owned = names | {"README.txt", "bin"}
            with zipfile.ZipFile(a.upgrade_from) as archive:
                unpack(archive, app)
            if (
                {p.name for p in app.iterdir()} != owned
                or (app / "bin/liquid.portable").read_bytes() != PORTABLE_MARKER
                or {p.name for p in (app / "bin").glob("*.exe")} != names
                or digest(app / "bin/liquidd.exe") == hashes["liquidd.exe"]
            ):
                raise ValueError("expected a compatible portable ZIP with a different daemon")

            def refresh(profile):
                wait_for_shutdown(app / "data/profiles" / profile)
                replace_components(app, staged, work / "respaldo", owned)
                if any(digest(app / "bin" / name) != hashes[name] for name in names):
                    raise ValueError("unexpected executable after portable upgrade")

        # Use the public launchers to pause, restart, resume conditionally, and
        # reject a second download with an incorrect SHA-256. No MSI or HKCU write.
        profile, proof = native_recovery(app / "liquid.exe", app, refresh)
        isolated = dict(os.environ, LOCALAPPDATA=str(work / "app data"))
        isolated.pop("LIQUID_DATA_DIR", None)
        expected_jobs = check_update(a.zip, app, names, profile.name, isolated)
        moved = work / "traslado 中文"
        relocate(app, moved)
        if not (moved / "data/profiles" / profile.name / "state.sqlite").is_file():
            raise ValueError("portable profile missing after relocation")
        external = work / "unrelated profiles"
        inherited = dict(isolated, LIQUID_DATA_DIR=str(external))
        if a.flavor == "desktop":
            portable_browser_plan(moved, profile.name, isolated, inherited)

        direct = moved / "bin/liquid.exe"
        common = ["--profile", profile.name, "--json"]
        # Starting a daemon must not leave a writer on either redirected CLI
        # pipe. Read through EOF *before* stopping it, including on Windows.
        with subprocess.Popen(
            [direct, *common, "jobs", "list"], env=isolated,
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        ) as client:
            try:
                output, errors = client.communicate(timeout=20)
                if client.returncode or errors:
                    raise ValueError("unexpected output from the direct CLI")
                entries = json.loads(output)["reply"]["data"]["entries"]
                jobs = {row["job"]["state"]: row["job"]["id"] for row in entries}
                if len(entries) != len(expected_jobs) or jobs != expected_jobs:
                    raise ValueError("portable recovery records missing after relocation")
                check_path_case(moved, common, entries, isolated)
                held = next(row["job"] for row in entries if row["job"]["state"] == "held")
                if held["generation"] or held["received"] or (moved / "held.bin").exists():
                    raise ValueError("a held job started during the update")
                preferences = run(moved / "liquid.exe", *common, "appearance", env=inherited)
                if json.loads(preferences)["reply"]["data"]["appearance"] != {
                    "revision": 1, "compact": True, "confirm_exit": False,
                }:
                    raise ValueError("portable settings were reset after update or relocation")
                report = run(moved / "liquid.exe", *common, "inspect", jobs["completed"], env=inherited)
                receipt = json.loads(report)["reply"]["data"]
                if receipt["verification"] != "matched" or receipt["id"] != jobs["completed"]:
                    raise ValueError("launcher and direct client observed different jobs")
                if external.exists() or (work / "app data/Liquid/profiles").exists():
                    raise ValueError("portable profile escaped its own directory")
            finally:
                if client.poll() is None:
                    client.kill()
                run(direct, *common, "daemon-stop", env=isolated)
                wait_for_shutdown(moved / "data/profiles" / profile.name)
        relocate(moved / "bin/liquidd.exe", work / "closed.exe")
        relocate(moved, work / "closed")
        report = {
            "platform": platform.platform(), "flavor": a.flavor, "scope": "portable ZIP only",
            "product_version": version,
            "zip_sha256": a.zip_sha256, "executable_hashes": hashes,
            "vc_runtime_dlls": runtime_dlls,
            "gui_launcher": a.flavor == "desktop", "browser_binding_plan": a.flavor == "desktop",
            "native_recovery": proof, "upgrade_from_sha256": a.upgrade_from_sha256,
            "same_build_refresh_preserved_profiles_and_jobs": True,
            "appearance_preserved_after_update_and_relocation": True,
            "held_job_unstarted_after_refresh": True,
            "corrupt_marker_rejected": True,
            "missing_marker_rejected_by_launcher": True,
            "portable_relocated": True, "direct_bin_profile": True, "external_profile_unused": True,
            "case_variant_same_daemon_and_queue": True,
            "redirected_cli_eof_before_daemon_shutdown": True,
        }
    if work.exists():
        raise ValueError("portable test workspace was not removed")
    return dict(report, temporary_workspace_removed=True)


def check_version(bins, version, root):
    env = dict(os.environ, LIQUID_DATA_DIR=str(root / "version"))
    versions = {}
    for tool in HEADLESS:
        versions[tool] = run(bins / (tool + ".exe"), "--version", env=env)
        if versions[tool] != f"{tool} {version}":
            raise ValueError(f"{tool} version differs from the package")
    return versions["liquid"]


def inspect_msi(msi, flavor):
    """Verify metadata and cost the target in a read-only Installer session."""
    # OpenPackage(..., 1) prevents changes to this computer. Verify that the
    # assignment is a plain string (type 51) before evaluating it in isolation.
    script = r"""
$ErrorActionPreference='Stop'
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase($env:LIQUID_QA_MSI, 0)
$view = $db.OpenView("SELECT Type, Source, Target, Action FROM CustomAction")
$view.Execute()
$row = $view.Fetch()
if ($view.Fetch() -or $row.StringData(4) -ne 'SetLiquidDirectory' -or
    $row.IntegerData(1) -ne 51 -or $row.StringData(2) -ne 'INSTALLDIR' -or
    $row.StringData(3) -ne ('[LocalAppDataFolder]Programs\' + $env:LIQUID_QA_NAME)) {
    throw 'unexpected MSI directory assignment'
}
$view.Close()
$tables = @{}
foreach ($table in 'Property', 'LaunchCondition', 'Upgrade', 'Registry', 'RemoveFile',
                   'Directory', 'Shortcut', 'InstallUISequence', 'InstallExecuteSequence') {
    $view = $db.OpenView("SELECT * FROM $table")
    $view.Execute()
    $tables[$table] = @(while ($row = $view.Fetch()) {
        $n = $row.GetType().InvokeMember("FieldCount", "GetProperty", $null, $row, $null)
        $fields = for ($i = 1; $i -le $n; $i++) { $row.StringData($i) }
        ,$fields
    })
    $view.Close()
}
$session = $installer.OpenPackage($env:LIQUID_QA_MSI, 1)
foreach ($action in 'CostInitialize', 'FileCost', 'SetLiquidDirectory', 'CostFinalize') {
    if ($action -eq 'SetLiquidDirectory' -and $session.Property('INSTALLDIR')) {
        throw 'unexpected directory before MSI costing'
    }
    if ($session.DoAction($action) -ne 1) { throw 'MSI costing failed' }
}
$expected = Join-Path $env:LOCALAPPDATA ('Programs\' + $env:LIQUID_QA_NAME + '\')
if ($session.Property('ALLUSERS') -or $session.Property('INSTALLDIR') -ne $expected) {
    throw 'unexpected MSI installation context or target'
}
$tables | ConvertTo-Json -Depth 4 -Compress
"""
    title = "Liquid" if flavor == "desktop" else "Liquid Headless"
    tables = json.loads(run(
        "powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script,
        env=dict(
            os.environ,
            LIQUID_QA_MSI=str(msi.resolve()),
            LIQUID_QA_NAME=title,
        ),
    ))
    props = dict(tables["Property"])
    version = props["ProductVersion"]
    msi_version(version)
    upgrade = "{" + guid("upgrade/" + flavor) + "}"
    product = "{" + guid(f"product/{flavor}/{version}") + "}"
    if (
        props["ProductName"] != title or props["UpgradeCode"] != upgrade
        or props["ProductCode"] != product
        or props["MSIRESTARTMANAGERCONTROL"] != "DisableShutdown"
        or props["MSIDISABLERMRESTART"] != "1" or props["REBOOT"] != "ReallySuppress"
    ):
        raise ValueError("unexpected MSI identity or restart policy")
    for table in ("InstallUISequence", "InstallExecuteSequence"):
        steps = {name: int(index) for name, _, index in tables[table]}
        conditions = {name: condition for name, condition, _ in tables[table]}
        if (
            conditions["SetLiquidDirectory"] != "NOT INSTALLDIR"
            or not steps["FindRelatedProducts"] < steps["LaunchConditions"]
            < steps["SetLiquidDirectory"] < steps["CostFinalize"]
        ):
            raise ValueError("unexpected MSI costing or launch sequence")
    # The execute sequence must remove the old product inside the rollback
    # boundary, before the actions that write the installation script.
    launch = dict(tables["LaunchCondition"])
    if (
        not steps["InstallInitialize"] < steps["RemoveExistingProducts"]
        < steps["ProcessComponents"] < steps["InstallFinalize"]
        or conditions["RemoveExistingProducts"]
        or "Installed OR NOT NEWERLIQUID" not in launch
        or not {"NEWERLIQUID", "OLDLIQUID"} <= set(props["SecureCustomProperties"].split(";"))
        or sorted(tables["Upgrade"]) != [
            [upgrade, "", version, "", "256", "", "OLDLIQUID"],
            [upgrade, version, "", "", "2", "", "NEWERLIQUID"],
        ]
    ):
        raise ValueError("invalid MSI upgrade policy or removal outside rollback boundary")
    package_key = "Software\\Liquid\\Packages\\" + flavor
    keys = {package_key, package_key + "\\Files", package_key + "\\Directories"}
    for _, hive, key, _, value, _ in tables["Registry"]:
        if hive != "1" or key not in keys or value != version:
            raise ValueError("MSI registry entry outside package scope")
    dirs = {"INSTALLDIR"}
    for _ in tables["Directory"]:
        dirs.update(key for key, parent, _ in tables["Directory"] if parent in dirs)
    removal = tables["RemoveFile"]
    if {r[3] for r in removal} != dirs or any(r[2] or r[4] != "2" for r in removal):
        raise ValueError("MSI must remove only empty application folders on uninstall")
    links = {title + " Terminal": ("[INSTALLDIR]liquid.exe", "tui")}
    if flavor == "desktop":
        links[title] = ("[INSTALLDIR]liquid-desktop.exe", "")
    actual = {r[2].split("|")[-1]: (r[4], r[5]) for r in tables["Shortcut"]}
    if links != actual or any(r[1] != "ProgramMenuFolder" for r in tables["Shortcut"]):
        raise ValueError("MSI Start menu shortcut mismatch")
    return {
        "version": version, "product_code": product, "upgrade_code": upgrade,
        "downgrade_guard": True, "removal_inside_transaction": True,
        "rollback_required": (
            "Installed OR NOT OLDLIQUID OR (NOT RollbackDisabled AND NOT DISABLEROLLBACK)" in launch
        ),
    }


def payload(folder):
    return {
        path.relative_to(folder).as_posix(): digest(path)
        for path in folder.rglob("*") if path.is_file()
    }


def portable_payload(archive, flavor, version):
    files = {}
    with zipfile.ZipFile(archive) as package:
        if package.read("bin/liquid.portable") != PORTABLE_MARKER:
            raise ValueError("missing or corrupt portable marker")
        if package.read("bin/docs/PORTABLE.md") != (SOURCE / "docs/PORTABLE.md").read_bytes():
            raise ValueError("portable documentation mismatch")
        if package.read("README.txt") != portable_guide(flavor, version):
            raise ValueError("unexpected portable guide, version or edition")
        for name in package.namelist():
            if name.startswith("bin/") and name not in ("bin/liquid.portable", "bin/docs/PORTABLE.md"):
                relative = PurePosixPath(name).relative_to("bin")
                if relative.is_absolute() or ".." in relative.parts or "\\" in str(relative):
                    raise ValueError("unexpected path in portable ZIP")
                with package.open(name) as stream:
                    files[str(relative)] = hashlib.file_digest(stream, "sha256").hexdigest()
    return files


def extract_image(msi, image):
    run(
        "msiexec.exe", "/a", msi.resolve(), "/qn", "/norestart", "/l*v",
        image.with_suffix(".log"), "TARGETDIR=" + str(image),
    )
    (exe,) = image.rglob("liquid.exe")
    if (exe.parent / "liquid.portable").exists():
        raise ValueError("MSI must not redirect installed profiles to a portable folder")
    return exe.parent


def upgrade_recovery(a, root, bins, refresh):
    """Switch packages between daemon shutdown and conditional resume."""
    def replace(profile):
        state = root / "data/profiles" / profile
        wait_for_shutdown(state)
        before = payload(state)
        refresh()
        if before != payload(state):
            raise ValueError("the installer modified a stopped Liquid profile")

    profile, proof = native_recovery(bins / "liquid.exe", root, replace)
    portable = root / "portable"
    with zipfile.ZipFile(a.zip) as package:
        unpack(package, portable)

    # Run both copies together with the same profile name and inherited data root.
    env = dict(os.environ, LIQUID_DATA_DIR=str(root / "data"))
    args = ["--json", "--profile", profile.name]

    def jobs(app):
        output = run(app / "liquid.exe", *args, "jobs", "list", env=env)
        return json.loads(output)["reply"]["data"]["entries"]

    try:
        native = jobs(bins)
        if len(native) != 2 or jobs(portable) or jobs(bins) != native:
            raise ValueError("portable and installed queue isolation failed")
    finally:
        for app, state in ((portable, portable / "data/profiles" / profile.name), (bins, profile)):
            if (state / "daemon.lock").is_file():
                run(app / "liquid.exe", *args, "daemon-stop", env=env)
                wait_for_shutdown(state)
    return {
        "previous_msi_sha256": a.upgrade_from_msi_sha256, "native_recovery": proof,
        "stopped_profile_unchanged": True, "simultaneous_portable_isolation": True,
    }


def administrative_image(a, current, previous, files):
    """Check native source images without registering either product."""
    with tempfile.TemporaryDirectory(prefix="liquid-msi-") as folder:
        root = Path(folder)
        bins = extract_image(a.msi, root / "admin")
        tools = HEADLESS + (DESKTOP if a.flavor == "desktop" else ())
        measured = {name + ".exe": digest(bins / (name + ".exe")) for name in tools}
        expected = {name: digest(a.administrative_image / name) for name in measured}
        if measured != expected:
            raise ValueError("Windows Installer image mismatch with the native build")
        if payload(bins) != files:
            raise ValueError("MSI administrative image differs from the portable payload")
        version = check_version(bins, current["version"], root)
        upgrade = None
        if previous:
            old = extract_image(a.upgrade_from_msi, root / "previous")
            if digest(old / "liquidd.exe") == measured["liquidd.exe"]:
                raise ValueError("MSI upgrade needs two different daemons")
            check_version(old, previous["version"], root)

            def swap_images():
                relocate(old, root / "backup")
                relocate(bins, old)
                if payload(old) != files:
                    raise ValueError("upgraded image does not match the new installer")

            upgrade = upgrade_recovery(a, root, old, swap_images)
        return {
            "platform": platform.platform(),
            "flavor": a.flavor,
            "scope": "administrative source image",
            "msi_sha256": a.msi_sha256,
            "zip_sha256": a.zip_sha256,
            "matching_files": len(files),
            "executable_hashes": measured,
            "native_cli_version": version,
            "installer": current, "previous_installer": previous, "image_upgrade": upgrade,
            "per_user_target_verified": True,
            "product_registered": False,
            "authenticode_verified": a.require_signature,
        }


def transaction_rollback(msi, target, files):
    """Exercise the unmodified MSI inside a disposable Installer transaction."""
    installer = ctypes.WinDLL("msi")
    handle, changed_owner = wintypes.UINT(), wintypes.HANDLE()
    installer.MsiBeginTransactionW.argtypes = [
        wintypes.LPCWSTR, wintypes.DWORD, ctypes.POINTER(wintypes.UINT),
        ctypes.POINTER(wintypes.HANDLE),
    ]
    installer.MsiSetInternalUI.argtypes = [wintypes.UINT, ctypes.POINTER(wintypes.HWND)]
    installer.MsiInstallProductW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR]
    installer.MsiEndTransaction.argtypes = [wintypes.DWORD]
    installer.MsiCloseHandle.argtypes = [wintypes.UINT]
    ctypes.windll.kernel32.CloseHandle.argtypes = [wintypes.HANDLE]

    def require_success(operation, *args):
        status = operation(*args)
        if status:
            raise RuntimeError(f"{operation.__name__} returned Windows Installer status {status}")

    previous_ui = installer.MsiSetInternalUI(2, None)  # INSTALLUILEVEL_NONE
    try:
        require_success(
            installer.MsiBeginTransactionW, "Liquid upgrade QA", 0,
            ctypes.byref(handle), ctypes.byref(changed_owner),
        )
        try:
            require_success(installer.MsiInstallProductW, str(msi.resolve()), "REBOOT=ReallySuppress")
            if payload(target) != files:
                raise ValueError("the trial upgrade did not apply the expected files")
        finally:
            # MSITRANSACTIONSTATE_ROLLBACK. Never commit this test transaction.
            require_success(installer.MsiEndTransaction, 0)
    finally:
        if handle.value:
            installer.MsiCloseHandle(handle)
        if changed_owner.value:
            ctypes.windll.kernel32.CloseHandle(changed_owner)
        installer.MsiSetInternalUI(previous_ui, None)


def registered_products(upgrade):
    enumerate_related = ctypes.windll.msi.MsiEnumRelatedProductsW
    enumerate_related.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, wintypes.LPWSTR]
    enumerate_related.restype = wintypes.UINT
    code = ctypes.create_unicode_buffer(39)
    products = []
    while True:
        status = enumerate_related(upgrade, 0, len(products), code)
        if status == 259:  # ERROR_NO_MORE_ITEMS
            return products
        if status != 0:
            raise RuntimeError(f"could not enumerate related products: {status}")
        products.append(code.value)


def package_marker(flavor):
    import winreg

    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Software\\Liquid\\Packages\\" + flavor) as key:
            try:
                return winreg.QueryValueEx(key, "Version")[0]
            except FileNotFoundError:
                if winreg.QueryInfoKey(key)[:2] != (0, 0):
                    raise ValueError("unexpected values or subkeys under the package marker")
    except FileNotFoundError:
        pass
    return None


def verify_registration(a, metadata, shortcuts):
    if (
        registered_products(metadata["upgrade_code"]) != [metadata["product_code"]]
        or package_marker(a.flavor) != metadata["version"]
        or not all(link.is_file() for link in shortcuts)
    ):
        raise ValueError("unexpected MSI registration, HKCU version or Start menu shortcuts")


def install_and_upgrade(a, work, target, current, previous, files, shortcuts, personal):
    initial = previous or current
    package = a.upgrade_from_msi or a.msi
    run("msiexec.exe", "/i", package.resolve(), "/qn", "/norestart", "/l*v", work / "install.log")
    verify_registration(a, initial, shortcuts)
    check_version(target, initial["version"], work)
    personal_file = target / "Nota personal 東京.txt"
    with personal_file.open("xb") as marker:
        marker.write(b"User content unrelated to Liquid.\n")
    personal[personal_file.name] = digest(personal_file)
    expected = files | personal
    if not previous:
        if payload(target) != expected:
            raise ValueError("installed files differ from the reviewed ZIP")
        return None

    def upgrade():
        before = payload(target)
        if before["liquidd.exe"] == files["liquidd.exe"]:
            raise ValueError("MSI upgrade needs two different daemons")
        transaction_rollback(a.msi, target, expected)
        verify_registration(a, previous, shortcuts)
        if payload(target) != before:
            raise ValueError("Windows Installer rollback did not restore the previous files")
        run("msiexec.exe", "/i", a.msi.resolve(), "/qn", "/norestart", "/l*v", work / "upgrade.log")
        verify_registration(a, current, shortcuts)
        check_version(target, current["version"], work)
        if payload(target) != expected:
            raise ValueError("the update lost user data or installed unexpected files")
        attempt = subprocess.run(
            ["msiexec.exe", "/i", package.resolve(), "/qn", "/norestart",
             "/log", work / "downgrade.log"],
            capture_output=True, timeout=120, check=False,
        )
        if attempt.returncode not in (1603, 1638) or payload(target) != expected:
            raise ValueError("downgrade was not refused cleanly")
        verify_registration(a, current, shortcuts)

    proof = upgrade_recovery(a, work, target, upgrade)
    return dict(proof, rollback_restored_prior_version=True, downgrade_refused=True)


def require_standard_account():
    # IsUserAnAdmin alone also permits a filtered UAC administrator. Query
    # TokenElevationType (18) on GetCurrentProcessToken()'s pseudo-handle.
    kind, size = wintypes.DWORD(), wintypes.DWORD()
    query = ctypes.windll.advapi32.GetTokenInformation
    query.argtypes = [
        wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD, wintypes.LPDWORD,
    ]
    query.restype = wintypes.BOOL
    if (
        ctypes.windll.shell32.IsUserAnAdmin()
        or not query(-4, 18, ctypes.byref(kind), ctypes.sizeof(kind), ctypes.byref(size))
        or size.value != ctypes.sizeof(kind) or kind.value != 1  # TokenElevationTypeDefault
    ):
        raise ValueError(
            "run the per-user installation test in a fresh non-administrative Windows QA account"
        )


def check(a):
    check_input(a)
    if a.portable_only:
        return check_portable(a)
    current = inspect_msi(a.msi, a.flavor)
    previous = None
    if a.upgrade_from_msi:
        previous = inspect_msi(a.upgrade_from_msi, a.flavor)
        if msi_version(previous["version"]) >= msi_version(current["version"]):
            raise ValueError("expected an older MSI of the same edition")
        if not current["rollback_required"]:
            raise ValueError("the new MSI permits upgrades with rollback disabled")
    files = portable_payload(a.zip, a.flavor, current["version"])
    if a.administrative_image:
        return administrative_image(a, current, previous, files)
    require_standard_account()
    upgrade = current["upgrade_code"]
    if registered_products(upgrade) or package_marker(a.flavor) is not None:
        raise ValueError("a related MSI is already registered; use a fresh QA account")
    target = (
        Path(os.environ["LOCALAPPDATA"])
        / "Programs"
        / ("Liquid" if a.flavor == "desktop" else "Liquid Headless")
    )
    if os.path.lexists(target):
        raise ValueError("installation path already exists; use a fresh QA account")
    menu = Path(os.environ["APPDATA"]) / "Microsoft/Windows/Start Menu/Programs"
    shortcuts = (
        ("Liquid.lnk", "Liquid Terminal.lnk")
        if a.flavor == "desktop"
        else ("Liquid Headless Terminal.lnk",)
    )
    shortcuts = [menu / name for name in shortcuts]
    if any(os.path.lexists(link) for link in shortcuts):
        raise ValueError("a target Start menu entry exists; use a fresh QA account")
    with tempfile.TemporaryDirectory(prefix="Liquid QA á 東京 ") as temp:
        work = Path(temp)
        data = work / "mis datos"
        destination = work / "Recepción.bin"
        env = dict(os.environ, LIQUID_DATA_DIR=str(data))
        for k in (
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
        ):
            env.pop(k, None)
        personal = {}
        owned_products = {m["product_code"] for m in (previous, current) if m}
        gui = None
        window = None
        body = bytes(range(256)) * 4096
        expected = hashlib.sha256(body).hexdigest()

        class Origin(BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Origin)
        threading.Thread(target=server.serve_forever, daemon=True).start()

        def cli(root, *words):
            return json.loads(
                run(root / "liquid.exe", "--json", "--profile", "qa", *words, env=env)
            )

        try:
            upgrade_report = install_and_upgrade(
                a, work, target, current, previous, files, shortcuts, personal,
            )
            if a.flavor == "desktop":
                gui = subprocess.Popen([target / "liquid-desktop.exe", "--profile", "qa"], env=env)
                deadline = time.monotonic() + 40
                while time.monotonic() < deadline and gui.poll() is None:
                    window = visible_window(gui.pid)
                    if window:
                        break
                    time.sleep(0.15)
                if not window:
                    raise RuntimeError("no visible GPUI window for the installed executable")
            added = cli(
                target,
                "add",
                f"http://127.0.0.1:{server.server_port}/fixture",
                "--output",
                str(destination),
                "--sha256",
                expected,
                "--wait",
            )
            if added["reply"]["data"]["state"] != "completed" or digest(destination) != expected:
                raise ValueError("the installed app did not publish the verified file")
        finally:
            server.shutdown()
            server.server_close()
            if gui and gui.poll() is None:
                if window:
                    ctypes.windll.user32.PostMessageW(wintypes.HWND(window), 0x10, 0, 0)  # WM_CLOSE
                try:
                    gui.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    gui.terminate()
                    gui.wait(timeout=10)
            try:
                if (data / "profiles/qa/daemon.lock").exists():
                    cli(target, "daemon-stop")
                    wait_for_shutdown(data / "profiles/qa")
                before_uninstall = payload(data)
                upgrade_profile = payload(work / "data")
            finally:
                for code in registered_products(upgrade):
                    if code in owned_products:
                        run("msiexec.exe", "/x", code, "/qn", "/norestart",
                            "/l*v", work / "remove.log")
                preserved = bool(personal) and payload(target) == personal
                if preserved:
                    (target / next(iter(personal))).unlink()
                    target.rmdir()
        if (
            not preserved or os.path.lexists(target) or registered_products(upgrade)
            or package_marker(a.flavor) is not None or any(os.path.lexists(p) for p in shortcuts)
        ):
            raise ValueError("uninstall lost the personal file or left package data behind")
        if (
            digest(destination) != expected or "profiles/qa/state.sqlite" not in before_uninstall
            or payload(data) != before_uninstall or payload(work / "data") != upgrade_profile
        ):
            raise ValueError("uninstall modified a user profile or destination")
        portable = work / "portable primero"
        with zipfile.ZipFile(a.zip) as archive:
            unpack(archive, portable)
        try:
            cli(portable, "list")
        finally:
            if (portable / "data/profiles/qa/daemon.lock").exists():
                cli(portable, "daemon-stop")
                wait_for_shutdown(portable / "data/profiles/qa")
        moved = work / "otra unidad simulada"
        relocate(portable, moved)
        if not (moved / "data/profiles/qa/state.sqlite").is_file():
            raise ValueError("relocated portable profile is missing")
        try:
            if cli(moved, "list")["reply"]["kind"] != "snapshot":
                raise ValueError("relocated portable snapshot is missing")
        finally:
            cli(moved, "daemon-stop")
            wait_for_shutdown(moved / "data/profiles/qa")
        return {
            "platform": platform.platform(),
            "flavor": a.flavor,
            "msi_sha256": a.msi_sha256,
            "zip_sha256": a.zip_sha256,
            "scope": "per-user installation",
            "installer": current, "previous_installer": previous, "installed_upgrade": upgrade_report,
            "authenticode_verified": a.require_signature,
            "non_admin": True,
            "hkcu_version_and_shortcuts_verified": True,
            "personal_file_preserved": True,
            "visible_gpui_window": bool(window),
            "exact_bytes": len(body),
            "sha256": expected,
            "msi_removal": True,
            "profile_retained": True,
            "portable_relocated": True,
        }


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument(
        "--upgrade-from", type=Path, metavar="PREVIOUS_ZIP",
        help="start with a reviewed older portable and replace it at the pause checkpoint",
    )
    p.add_argument("--upgrade-from-sha256")
    p.add_argument("--msi", type=Path)
    p.add_argument("--msi-sha256")
    p.add_argument(
        "--upgrade-from-msi", type=Path, metavar="PREVIOUS_MSI",
        help="verify an earlier installer and resume a paused download across the upgrade",
    )
    p.add_argument("--upgrade-from-msi-sha256")
    p.add_argument("--zip", required=True, type=Path)
    p.add_argument("--zip-sha256", required=True)
    p.add_argument("--flavor", choices=("desktop", "headless"), required=True)
    p.add_argument("--require-signature", action="store_true")
    p.add_argument(
        "--require-static-crt", action="store_true",
        help="reject direct Visual C++ redistributable imports in the portable ZIP",
    )
    p.add_argument(
        "--portable-only",
        type=Path,
        metavar="NATIVE_BIN_DIR",
        help="check the ZIP, native transfers and relocation without installing anything",
    )
    p.add_argument(
        "--administrative-image",
        type=Path,
        metavar="NATIVE_BIN_DIR",
        help="check MSI administrative extraction, native PE hashes and ZIP equivalence instead of a per-user install",
    )
    p.add_argument("--report", type=Path)
    a = p.parse_args()
    report = json.dumps(check(a), indent=2)
    if a.report:
        a.report.write_text(report + "\n", encoding="utf-8")
    else:
        print(report)
