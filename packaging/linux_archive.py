"""Build a portable Linux desktop preview with an inventory and a recovery check."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-unknown-linux-gnu"


def package(out: Path):
    if not sys.platform.startswith("linux"):
        raise ValueError("Build this archive on Linux x86-64")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    stem = f"liquid-desktop-{version}-linux-x86_64"
    if os.path.lexists(out):
        raise ValueError("Choose an unused output directory")
    out.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="liquid-linux-", dir=out.parent) as tmp:
        work = Path(tmp)
        build, bundle, drop = work / "build", work / "bundle", work / "drop"
        payload = bundle / "payload"
        platform = ("--flavor", "desktop", "--target", TARGET)
        env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
        env.setdefault("CARGO_TARGET_DIR", str(work / "target"))
        env.setdefault("RUSTFLAGS", f"--remap-path-prefix={ROOT}=/liquid --remap-path-prefix={Path.home()}=/user")

        def run(*args):
            subprocess.run(args, cwd=ROOT, env=env, check=True)

        run("cargo", "fetch", "--locked", "--target", TARGET)
        run(sys.executable, "packaging/supply/build.py", build, *platform)
        run(sys.executable, "packaging/stage.py", bundle, "--bins", build / "bin", "--flavor", "desktop")
        run(sys.executable, "packaging/supply/inventory.py", bundle, *platform,
            "--build-record", build / "cargo.jsonl", "--build-manifest", build / "manifest.json")
        drop.mkdir()
        archive = drop / f"{stem}.tar.gz"
        with tarfile.open(archive, "x:gz", compresslevel=6) as tar:
            tar.add(payload, arcname=stem)
        # Exercise the files extracted from the exact archive offered to the user.
        unpack = work / "check"
        with tarfile.open(archive, "r:gz") as tar:
            tar.extractall(unpack, filter="data")
        cli = unpack / stem / "bin/liquid"
        run(cli, "--version")
        run(sys.executable, "scripts/qa-f10-native-recovery.py", "--cli", cli,
            "--report", work / "recovery.json")
        with archive.open("rb") as source:
            sha = hashlib.file_digest(source, "sha256").hexdigest()
        (drop / f"{archive.name}.sha256").write_text(f"{sha}  {archive.name}\n", encoding="ascii")
        drop.rename(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    package(parser.parse_args().output.absolute())
