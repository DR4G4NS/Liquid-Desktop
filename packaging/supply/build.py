#!/usr/bin/env python3
"""Build a local release candidate and record its frozen inputs and output digests."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PRODUCTS = {
    "headless": {"liquid-cli": ["liquid"], "liquid-daemon": ["liquidd"]},
    "desktop": {
        "liquid-cli": ["liquid"],
        "liquid-daemon": ["liquidd"],
        "liquid-desktop": ["liquid-desktop"],
        "liquid-native-host": ["liquid-native-host", "liquid-native-install"],
    },
}
INPUTS = ("apps", "crates", "vendor", "design", "Cargo.lock", "Cargo.toml", "rust-toolchain.toml")


def run(*command):
    return subprocess.check_output(command, cwd=ROOT, encoding="utf-8").strip()


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def snapshot():
    if run("git", "status", "--porcelain", "--", *INPUTS):
        raise ValueError("commit the source inputs or build in a clean checkout")
    return run("git", "rev-parse", "HEAD")


def build(
    output, flavor, cargo, rustc, target="x86_64-unknown-linux-gnu",
    profile="release", windows_release=False,
):
    if output.exists():
        raise ValueError("choose a new build evidence directory")
    commit = snapshot()
    compiler = run(rustc, "-Vv")
    if target.endswith("linux-gnu") and f"host: {target}" not in compiler.splitlines():
        raise ValueError("the Linux release builder requires a native x86-64 toolchain")
    # An explicit --target also describes the cross/host split of build scripts.
    command = [
        "build",
        "--manifest-path",
        str(ROOT / "Cargo.toml"),
        "--locked",
        "--offline",
        "--profile",
        profile,
        "--target",
        target,
        "--bins",
        "--message-format=json-render-diagnostics",
    ]
    packages = PRODUCTS[flavor]
    for package in packages:
        command.extend(["-p", package])
    environment = {**os.environ, "RUSTC": rustc}
    if windows_release:
        if target != "x86_64-pc-windows-msvc" or profile != "release" or os.name != "nt":
            raise ValueError("--windows-release requires a native x64 MSVC release")
        # Encode arguments separately. A Windows profile or repository path may
        # contain spaces. Do not embed private paths in panic and debug strings.
        cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
        flags = ["-C", "target-feature=+crt-static", "-C", "link-arg=/Brepro"]
        for source, alias in (
            (Path.home(), "/user"),
            (cargo_home, "/cargo"),
            (ROOT, "/liquid"),
            (Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve(), "/build"),
        ):
            flags.append(f"--remap-path-prefix={source}={alias}")
        environment.pop("RUSTFLAGS", None)
        environment["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    with tempfile.TemporaryDirectory(prefix=".liquid-build-", dir=output.parent) as tmp:
        stage = Path(tmp) / "build"
        bins = stage / "bin"
        bins.mkdir(parents=True)
        log = stage / "cargo.jsonl"
        with log.open("wb") as stream:
            subprocess.run(
                [cargo, *command],
                cwd=ROOT,
                stdout=stream,
                check=True,
                env=environment,
            )
        if snapshot() != commit:
            raise ValueError("source changed during compilation")
        expected = {n for names in packages.values() for n in names}
        digests = {}
        with log.open(encoding="utf-8") as stream:
            for line in stream:
                event = json.loads(line)
                if event.get("reason") != "compiler-artifact" or not event.get("executable"):
                    continue
                name = event["target"]["name"]
                if name in expected and "bin" in event["target"]["kind"]:
                    filename = name + (".exe" if "-windows-" in target else "")
                    shutil.copy2(event["executable"], bins / filename)
                    digests[name] = sha(bins / filename)
        if set(digests) != expected:
            raise ValueError("missing compiler output")
        # Keep invocation portable and do not copy user environment variables.
        public_command = ["cargo", *command]
        public_command[public_command.index("--manifest-path") + 1] = "Cargo.toml"
        manifest = dict(
            commit=commit,
            profile=profile,
            target=target,
            binaries_sha256=digests,
            cargo_lock_sha256=sha(ROOT / "Cargo.lock"),
            rustc_verbose=compiler,
            cargo_version=run(cargo, "-Vv"),
            command=public_command,
            cargo_messages_sha256=sha(log),
            source_trees={
                d: run("git", "rev-parse", commit + ":" + d) for d in INPUTS if (ROOT / d).is_dir()
            },
        )
        if windows_release:
            manifest["windows"] = dict(crt="static", linker=["/Brepro"], remap_paths=True)
        (stage / "manifest.json").write_text(
            json.dumps(manifest, sort_keys=True, indent=2) + "\n", encoding="utf-8", newline="\n"
        )
        stage.rename(output)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    p.add_argument("--flavor", choices=PRODUCTS, required=True)
    p.add_argument("--cargo", default="cargo")
    p.add_argument("--windows-release", action="store_true",
                   help="static MSVC runtime, reproducible linking and path remapping")
    p.add_argument("--profile", choices=("release", "dev"), default="release")
    p.add_argument(
        "--target",
        default="x86_64-unknown-linux-gnu",
        choices=(
            "x86_64-unknown-linux-gnu",
            "x86_64-pc-windows-gnu",
            "x86_64-pc-windows-msvc",
            "aarch64-apple-darwin",
            "x86_64-apple-darwin",
        ),
    )
    p.add_argument("--rustc", default=os.environ.get("RUSTC", "rustc"))
    args = p.parse_args()
    try:
        build(**vars(args))
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        p.exit(1, f"liquid-build: {error}\n")
