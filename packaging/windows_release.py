"""Assemble a Windows package locally and expose only verified artifacts.

Use scripts/windows-release.ps1 for the MSVC environment. Installation, native
host registration, signing and publishing are deliberately separate operations.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def release(args):
    if os.name != "nt":
        raise ValueError("use a native Windows MSVC host")
    out = args.output.absolute()
    if os.path.lexists(out):
        raise ValueError("choose a new output directory to preserve an earlier package")
    if args.portable_only and (args.upgrade_from_msi or args.upgrade_from_msi_sha256):
        raise ValueError("MSI upgrade checks cannot run in portable-only mode")

    def upgrade_options(option, package, sha256):
        if package is None and sha256 is None:
            return []
        if not package or not sha256 or digest(package) != sha256:
            raise ValueError(f"provide {option} and its matching {option}-sha256")
        return [option, package.resolve(), option + "-sha256", sha256]

    portable_upgrade = upgrade_options("--upgrade-from", args.upgrade_from, args.upgrade_from_sha256)
    msi_upgrade = upgrade_options(
        "--upgrade-from-msi", args.upgrade_from_msi, args.upgrade_from_msi_sha256,
    )
    out.parent.mkdir(parents=True, exist_ok=True)
    if not args.portable_only:
        for name in ("candle.exe", "light.exe"):
            installed = Path(os.environ.get("WIX", "")) / "bin" / name
            if not shutil.which(name) and not (installed.is_absolute() and installed.is_file()):
                raise ValueError("set PATH or WIX to WiX 3, or select -PortableOnly")
    with tempfile.TemporaryDirectory(prefix="liquid-win-") as scratch:
        work = Path(scratch)
        build = work / "build"
        bins = build / "bin"
        inventory = work / "compliance"
        result = work / "result"
        reports = args.report_directory.absolute() if args.report_directory else work / "reports"
        reports.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ, PYTHONUTF8="1", PYTHONDONTWRITEBYTECODE="1")
        env.setdefault("CARGO_TARGET_DIR", str(work / "target"))
        env.setdefault("CARGO_BUILD_JOBS", "2")

        def run(script, *options, capture=None):
            print(f"Liquid · {script}", flush=True)
            command = [sys.executable, "-X", "utf8", "-B", str(ROOT / script), *options]
            if capture:
                with capture.open("wb") as stream:
                    subprocess.run(command, cwd=ROOT, env=env, check=True, stdout=stream)
            else:
                subprocess.run(command, cwd=ROOT, env=env, check=True)

        if not args.offline:
            subprocess.run(["cargo", "fetch", "--locked", "--target", TARGET],
                           cwd=ROOT, env=env, check=True)
        platform = ["--target", TARGET, "--flavor", args.flavor]
        run("packaging/supply/build.py", build, *platform, "--windows-release")
        run("packaging/supply/inventory.py", inventory, *platform, "--bins", bins,
            "--build-record", build / "cargo.jsonl", "--build-manifest", build / "manifest.json",
            *(["--patch-cache", args.patch_cache.resolve()] if args.patch_cache else []))
        run("scripts/qa-f10-supply.py", "--native-inventory", inventory, *platform,
            "--bins", bins, capture=reports / "supply.json")
        run("scripts/qa-f10-native-recovery.py", "--cli", bins / "liquid.exe",
            "--report", reports / "recovery.json")
        run("scripts/qa-f10-locales.py", "--bin-dir", bins, "--report", reports / "locales.json")
        run("packaging/windows.py", *platform, "--bins", bins, "--output", result,
            "--compliance", inventory, "--icon", ROOT / "design/liquid.ico",
            *(["--portable-only"] if args.portable_only else []))
        archive, = result.glob("*-portable.zip")
        archive_sha = digest(archive)
        checksum = archive.with_suffix(".zip.sha256")
        if checksum.read_text(encoding="ascii").strip() != f"{archive_sha}  {archive.name}":
            raise ValueError("portable ZIP checksum file mismatch")
        checks = ["--flavor", args.flavor, "--zip", archive, "--zip-sha256", archive_sha]
        qa = "scripts/qa-f10-install-windows.py"
        run(qa, "--portable-only", bins, "--require-static-crt", *checks, *portable_upgrade,
            "--report", reports / "portable.json")
        artifacts = [archive, checksum]
        if not args.portable_only:
            msi, = result.glob("*.msi")
            msi_sha = digest(msi)
            report = reports / "msi-image.json"
            run(qa, "--administrative-image", bins, *checks, *msi_upgrade, "--msi", msi,
                "--msi-sha256", msi_sha, "--report", report)
            if not json.loads(report.read_text(encoding="utf-8"))["installer"]["rollback_required"]:
                raise ValueError("the release MSI must reject upgrades without rollback")
            msi_checksum = msi.with_suffix(".msi.sha256")
            msi_checksum.write_text(f"{msi_sha}  {msi.name}\n", encoding="ascii", newline="\n")
            artifacts.extend([msi, msi_checksum])
        # Keep Cargo events and private machine paths out of the deliverables.
        # Stage on the destination volume so the directory rename is atomic.
        with tempfile.TemporaryDirectory(prefix=".liquid-stage-", dir=out.parent) as staging:
            ready = Path(staging) / "ready"
            ready.mkdir()
            for source in artifacts:
                destination = ready / source.name
                shutil.copyfile(source, destination)
                if digest(source) != digest(destination):
                    raise ValueError(f"destination copy differs for {source.name}")
            ready.rename(out)
        print(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--flavor", choices=("desktop", "headless"), default="desktop")
    parser.add_argument("--portable-only", action="store_true")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--patch-cache", type=Path)
    parser.add_argument("--report-directory", type=Path)
    parser.add_argument("--upgrade-from", type=Path, metavar="PREVIOUS_ZIP")
    parser.add_argument("--upgrade-from-sha256")
    parser.add_argument("--upgrade-from-msi", type=Path, metavar="PREVIOUS_MSI")
    parser.add_argument("--upgrade-from-msi-sha256")
    try:
        release(parser.parse_args())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"liquid-package: {error}\n")
