#!/usr/bin/env python3
"""Build an offline Debian package that carries a verified per-user Liquid installer."""

import argparse
import gzip
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from install import verify_release  # noqa: E402 (private modules also resolve under python -I)


DEPLOY = """#!/bin/sh
set -eu
base=/usr/lib/liquid-distribution
manager="$base/bundle/payload/share/liquid/installer/install.py"
case "${1:-}" in
    install)
        shift
        exec /usr/bin/python3 -I -B "$manager" install "$base/bundle" --key "$base/release.pub" "$@"
        ;;
    portable)
        [ "$#" -eq 2 ] || { echo "Usage: liquid-deploy portable DIRECTORY" >&2; exit 2; }
        exec /usr/bin/python3 -I -B "$manager" --root "$2" install "$base/bundle" --key "$base/release.pub" --portable
        ;;
    update)
        shift
        exec /usr/bin/python3 -I -B "$manager" update "$base/bundle" "$@"
        ;;
    status|rollback|uninstall)
        exec /usr/bin/python3 -I -B "$manager" "$@"
        ;;
    *)
        echo "Usage: liquid-deploy {install|portable DIRECTORY|update|status|rollback|uninstall}" >&2
        exit 2
        ;;
esac
"""


def run(args, **kwargs):
    return subprocess.run(args, text=True, check=True, **kwargs)


def build(bundle, key, output):
    if os.path.lexists(output):
        raise ValueError("choose an unused .deb output")
    output = output.absolute()
    if run(["dpkg", "--print-architecture"], capture_output=True).stdout.strip() != "amd64":
        raise ValueError("build this Debian package on an amd64 Debian host")
    manifest = verify_release(bundle, key)
    headless = manifest["flavor"] == "headless"
    names = ("liquid-download-manager", "liquid-download-manager-headless")
    name, other = names if not headless else names[::-1]
    version = f"{manifest['version']}-1.seq{manifest['sequence']}"
    run(["dpkg", "--validate-version", version])
    with tempfile.TemporaryDirectory(prefix=".liquid-deb-", dir=output.parent) as tmp:
        tmp = Path(tmp)
        root = tmp / "root"
        base = root / "usr/lib/liquid-distribution"
        base.mkdir(parents=True)
        # Copy into a private staging tree and verify that tree before packaging.
        shutil.copytree(bundle, base / "bundle", symlinks=True)
        shutil.copyfile(key, base / "release.pub")
        base.joinpath("release.pub").chmod(0o644)
        copied = verify_release(base / "bundle", base / "release.pub")
        if copied != manifest:
            raise ValueError("the signed bundle changed while staging")
        for entry in (base / "bundle").rglob("*"):
            if entry.is_dir():
                entry.chmod(0o755)
        for f in ("manifest.sig", "manifest.json"):
            (base / "bundle" / f).chmod(0o644)
        (base / "bundle").chmod(0o755)
        command = root / "usr/bin/liquid-deploy"
        command.parent.mkdir(parents=True)
        command.write_text(DEPLOY)
        command.chmod(0o755)
        # dpkg-shlibdeps resolves versioned symbols against Debian's package database.
        (tmp / "debian").mkdir()
        (tmp / "debian/control").write_text(
            f"Source: {name}\nSection: net\n\nPackage: {name}\nArchitecture: amd64\n"
        )
        elf_args = ["-e" + str(file) for file in sorted((base / "bundle/payload/bin").iterdir())]
        deps = run(["dpkg-shlibdeps", "-O", *elf_args], cwd=tmp, capture_output=True).stdout.strip()
        if not deps.startswith("shlibs:Depends="):
            raise ValueError("dpkg-shlibdeps returned no runtime dependency list")
        depends = [
            deps.removeprefix("shlibs:Depends="),
            "python3 (>= 3.11)",
            "openssl (>= 3.0)",
            "ca-certificates",
        ]
        if not headless:
            depends.extend(
                (
                    "libvulkan1",
                    "libfontconfig1",
                    "libwayland-client0",
                    "libx11-xcb1",
                    "mesa-vulkan-drivers | vulkan-icd",
                    "fonts-dejavu-core | fonts-liberation",
                )
            )
        info = root / "DEBIAN"
        info.mkdir()
        (info / "control").write_text(
            f"Package: {name}\nVersion: {version}\nSection: net\nPriority: optional\nArchitecture: amd64\n"
            f"Maintainer: Liquid contributors <liquid@localhost>\nDepends: {', '.join(depends)}\n"
            f"Conflicts: {other}\n"
            f"Description: Liquid download manager ({manifest['flavor']}) per-user distribution\n"
            " Run liquid-deploy install in each user account. Updates and rollback verify\n"
            " the signed bundle and the compatibility of the user's local profiles.\n"
        )
        doc = root / "usr/share/doc" / name
        doc.mkdir(parents=True)
        doc.joinpath("copyright").write_text(
            "Liquid original work: MIT OR Apache-2.0. Full texts and component notices\n"
            "are in /usr/lib/liquid-distribution/bundle/payload/share/liquid/.\n"
        )
        (info / "control").chmod(0o644)
        (doc / "copyright").chmod(0o644)
        manual = base / "bundle/payload/share/man/es/man1/liquid.1"
        dest = root / "usr/share/man/es/man1/liquid.1.gz"
        dest.parent.mkdir(parents=True)
        with (
            manual.open("rb") as source,
            dest.open("xb") as gz,
            gzip.GzipFile(filename="", mode="wb", fileobj=gz, mtime=0) as out,
        ):
            shutil.copyfileobj(source, out)
        dest.chmod(0o644)
        # Use a fixed epoch for identical signed inputs. Debian owns all payload paths.
        epoch = int(os.environ.get("SOURCE_DATE_EPOCH", "0"))
        for directory in [root, *root.rglob("*")]:
            if directory.is_dir():
                directory.chmod(0o755)
            os.utime(directory, (epoch, epoch))
        env = dict(os.environ, SOURCE_DATE_EPOCH=str(epoch))
        deb = tmp / "liquid.deb"
        run(
            [
                "dpkg-deb",
                "--root-owner-group",
                "--threads-max=1",
                "-Zgzip",
                "-z1",
                "--build",
                root,
                deb,
            ],
            env=env,
        )
        os.link(deb, output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("--key", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    build(args.bundle, args.key, args.output)
