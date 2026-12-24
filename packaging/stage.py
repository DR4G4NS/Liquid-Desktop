#!/usr/bin/env python3
"""Stage a local Linux package from the selected Cargo build output."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import struct
import subprocess
import tempfile

SOURCE = Path(__file__).resolve().parents[1]
HEADLESS = ("liquid", "liquidd")
DESKTOP = ("liquid-desktop", "liquid-native-host", "liquid-native-install")


def copy(source, destination, mode):
    if not stat.S_ISREG(source.lstat().st_mode):
        raise ValueError(f"expected a regular file at {source}")
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(mode)


def copy_platform_inventory(source, destination, binaries, target, flavor):
    """Bind a supplied target-specific inventory to the executables actually packaged."""

    def digest(path):
        with path.open("rb") as stream:
            return hashlib.file_digest(stream, "sha256").hexdigest()

    if source.is_symlink() or not source.is_dir():
        raise ValueError("provide a regular inventory directory")
    allowed = {"sbom.spdx.json", "third-party-notices.zip", "provenance.json", "build.json"}
    required = sorted(allowed)
    if (source / "README.txt").exists():
        allowed.add("README.txt")
    if {item.name for item in source.iterdir()} != allowed:
        raise ValueError(f"inventory requires {', '.join(required)} and optionally README.txt")
    for name in sorted(allowed):
        copy(source / name, destination / name, 0o644)
    prov = json.loads((destination / "provenance.json").read_bytes())
    build = json.loads((destination / "build.json").read_bytes())
    if (prov["target"], build["target"], prov["flavor"]) != (target, target, flavor):
        raise ValueError("the inventory belongs to a different target or flavor")
    expected = {p.stem: digest(p) for p in binaries}
    if expected != prov["binary_sha256"]:
        raise ValueError("the inventory executable hashes differ from the staged files")
    for field, doc in [
        ("sbom_sha256", "sbom.spdx.json"),
        ("notices_sha256", "third-party-notices.zip"),
        ("build_manifest_sha256", "build.json"),
    ]:
        if prov[field] != digest(destination / doc):
            raise ValueError(f"inventory hash mismatch for {doc}")


def stage(bins, output, flavor):
    if os.path.lexists(output):
        raise ValueError("use a new bundle output path")
    with tempfile.TemporaryDirectory(prefix=".liquid-stage-", dir=output.parent) as tmp:
        bundle = Path(tmp) / "bundle"
        payload = bundle / "payload"
        for name in HEADLESS + (DESKTOP if flavor == "desktop" else ()):
            src = bins / name
            with src.open("rb") as elf:
                header = elf.read(20)
            if (
                len(header) != 20
                or header[:6] != b"\x7fELF\x02\x01"
                or struct.unpack_from("<H", header, 18)[0] != 62
            ):
                raise ValueError(f"{name} is not a Linux x86-64 ELF executable")
            copy(src, payload / "bin" / name, 0o755)
        share = payload / "share/liquid"
        manager = share / "installer"
        copy(SOURCE / "packaging/install.py", manager / "install.py", 0o755)
        copy(SOURCE / "packaging/profile_data.py", manager / "profile_data.py", 0o644)
        copy(SOURCE / "packaging/supply/bundle.py", manager / "supply/bundle.py", 0o644)
        for name in ("LICENSE-APACHE", "LICENSE-MIT"):
            copy(SOURCE / name, share / "licenses" / name, 0o644)
        if flavor == "desktop":
            extension = SOURCE / "apps/browser-extension"
            for browser in ("firefox", "chromium"):
                root = share / "extensions" / browser
                root.parent.mkdir(exist_ok=True, parents=True)
                subprocess.run(
                    ["node", str(extension / "build.cjs"), browser, str(root)], check=True
                )
            copy(extension / "README.md", share / "extensions/README.md", 0o644)
        copy(SOURCE / "docs/liquid.1", payload / "share/man/es/man1/liquid.1", 0o644)
        document = "README.md" if flavor == "desktop" else "docs/CLI.md"
        copy(SOURCE / document, share / "docs" / Path(document).name, 0o644)
        for path in payload.rglob("*"):
            if path.is_dir():
                path.chmod(0o755)
            elif path.is_file() and not path.stat().st_mode & 0o111:
                path.chmod(0o644)
        payload.chmod(0o755)
        bundle.rename(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--bins", type=Path, required=True)
    parser.add_argument("--flavor", choices=("desktop", "headless"), required=True)
    args = parser.parse_args()
    stage(args.bins, args.output, args.flavor)
