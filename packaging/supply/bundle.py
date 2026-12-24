#!/usr/bin/env python3
"""Sign and verify a Liquid directory bundle. Keys are supplied out of band."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile

MAX_FILES = 8192
MAX_TOTAL = 8 * 1024**3
MAX_MANIFEST = 4 * 1024**2
# RFC 8410 SubjectPublicKeyInfo for a 32-byte Ed25519 public key.
ED25519_DER_PREFIX = bytes.fromhex("302a300506032b6570032100")
FLAVORS = ("headless", "desktop")
FIELDS = {
    "format",
    "product",
    "version",
    "sequence",
    "schema_min",
    "schema_max",
    "target",
    "flavor",
    "files",
}
SAFE_PART = re.compile(r"[A-Za-z0-9_+.@-]+\Z")


class BundleError(ValueError):
    """A package, key or signature failed validation."""


def require(condition, message):
    if not condition:
        raise BundleError(message)


def regular_file(path, remaining):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        before = os.fstat(stream.fileno())
        require(stat.S_ISREG(before.st_mode), "expected a regular file")
        require(before.st_size <= remaining, "file exceeds package limit")
        content = hashlib.sha256()
        unread = before.st_size
        while unread:
            block = stream.read(min(unread, 256 * 1024))
            require(block, "file truncated during verification")
            content.update(block)
            unread -= len(block)
        require(not stream.read(1), "file grew during verification")
        digest = content.hexdigest()
        after = os.fstat(stream.fileno())
        require(
            (before.st_size, before.st_mtime_ns, before.st_ctime_ns)
            == (after.st_size, after.st_mtime_ns, after.st_ctime_ns),
            "file changed during verification",
        )
        return before.st_size, stat.S_IMODE(before.st_mode), digest


def read_limited(path, limit):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        info = os.fstat(stream.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_size <= limit, "invalid metadata file")
        data = stream.read(limit + 1)
        require(len(data) == info.st_size, "metadata file changed during verification")
        return data


def valid_name(name):
    require(isinstance(name, str) and len(name) <= 1024, "invalid payload path")
    parts = name.split("/")
    require(
        len(parts) <= 32
        and all(p not in ("", ".", "..") and len(p) <= 255 and SAFE_PART.fullmatch(p) for p in parts),
        "invalid payload path",
    )


def entries(payload):
    require(stat.S_ISDIR(payload.lstat().st_mode), "expected payload directory")
    files = []
    total = 0
    visited = 0
    stack = [payload]
    while stack:
        directory = stack.pop()
        require(
            not (stat.S_IMODE(directory.lstat().st_mode) & 0o7022), "unsafe payload directory permissions"
        )
        nonempty = False
        with os.scandir(directory) as listing:
            for item in listing:
                nonempty = True
                path = Path(item.path)
                name = path.relative_to(payload).as_posix()
                valid_name(name)
                visited += 1
                require(visited <= MAX_FILES * 2, "too many package entries")
                if item.is_dir(follow_symlinks=False):
                    stack.append(path)
                    continue
                require(item.is_file(follow_symlinks=False), "unsupported payload entry")
                size, mode, digest = regular_file(path, MAX_TOTAL - total)
                require(not (mode & 0o7022), "unsafe payload file permissions")
                total += size
                require(total <= MAX_TOTAL and len(files) < MAX_FILES, "payload exceeds package limit")
                files.append(dict(path=name, size=size, mode=mode, sha256=digest))
        require(nonempty, "empty directories are not part of the signed payload")
    require(files, "empty payload")
    return sorted(files, key=lambda f: f["path"])


def openssl(args, *, capture=False):
    result = subprocess.run(
        ["/usr/bin/openssl", *args],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        timeout=30,
        check=False,
    )
    if result.returncode:
        raise BundleError("OpenSSL rejected the key or signature")
    return result.stdout


def spki(key, public):
    args = ["pkey", "-in", str(key), "-passin", "pass:", "-pubout", "-outform", "DER"]
    if public:
        args.append("-pubin")
    data = openssl(args, capture=True)
    require(len(data) == 44 and data.startswith(ED25519_DER_PREFIX), "expected Ed25519 PEM key")
    return data


def metadata(m):
    require(isinstance(m, dict) and m.keys() == FIELDS, "unsupported manifest fields")
    require(
        type(m["format"]) is int and m["format"] == 1 and m["product"] == "liquid",
        "wrong product or format",
    )
    require(
        isinstance(m["version"], str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9.+-]{0,79}", m["version"]),
        "invalid version",
    )
    require(
        isinstance(m["target"], str) and re.fullmatch(r"[a-z0-9_]+(?:-[a-z0-9_]+){2,4}", m["target"]),
        "invalid target",
    )
    require(m["flavor"] in FLAVORS, "invalid flavor")
    for k in ("sequence", "schema_min", "schema_max"):
        require(type(m[k]) is int and 1 <= m[k] < 2**53, "invalid release sequence or schema")
    require(m["schema_min"] <= m["schema_max"], "invalid schema range")
    require(isinstance(m["files"], list) and 0 < len(m["files"]) <= MAX_FILES, "invalid file list")
    previous = ""
    total = 0
    for f in m["files"]:
        require(
            isinstance(f, dict) and f.keys() == {"path", "size", "mode", "sha256"}, "invalid file record"
        )
        valid_name(f["path"])
        require(f["path"] > previous, "unsorted or duplicate file path")
        previous = f["path"]
        require(type(f["size"]) is int and 0 <= f["size"] <= MAX_TOTAL, "invalid file size")
        require(
            type(f["mode"]) is int and 0 <= f["mode"] <= 0o777 and not (f["mode"] & 0o022),
            "unsafe file mode",
        )
        require(
            isinstance(f["sha256"], str) and re.fullmatch(r"[a-f0-9]{64}", f["sha256"]), "invalid SHA-256"
        )
        total += f["size"]
    require(total <= MAX_TOTAL, "package exceeds byte limit")


def encode(obj):
    return (json.dumps(obj, sort_keys=True, ensure_ascii=True, separators=(",", ":")) + "\n").encode(
        "ascii"
    )


def verify(bundle, trusted_key):
    """Verify a private staged or installed tree. Does not choose trust or activate it."""
    bundle = Path(bundle)
    require(stat.S_ISDIR(bundle.lstat().st_mode), "expected bundle directory")
    require(
        {p.name for p in bundle.iterdir()} == {"payload", "manifest.json", "manifest.sig"},
        "unexpected or missing bundle entry",
    )
    raw = read_limited(bundle / "manifest.json", MAX_MANIFEST)
    signature = read_limited(bundle / "manifest.sig", 64)
    require(len(signature) == 64, "invalid signature length")
    # Verify the same message bytes parsed below, using a public key selected by
    # the installer. The DER snapshot also removes a second read of the key.
    public = spki(trusted_key, True)
    with tempfile.TemporaryDirectory(prefix="liquid-verify-") as d:
        private = Path(d)
        (private / "manifest").write_bytes(raw)
        (private / "sig").write_bytes(signature)
        (private / "key").write_bytes(public)
        openssl(
            [
                "pkeyutl",
                "-verify",
                "-rawin",
                "-inkey",
                str(private / "key"),
                "-keyform",
                "DER",
                "-pubin",
                "-sigfile",
                str(private / "sig"),
                "-in",
                str(private / "manifest"),
            ]
        )
    manifest = json.loads(raw)
    require(raw == encode(manifest), "manifest is not canonical JSON")
    metadata(manifest)
    require(entries(bundle / "payload") == manifest["files"], "payload differs from signed manifest")
    return manifest


def sign(bundle, key, version, sequence, target, flavor, schema_min, schema_max):
    """Create the two metadata files in an unsigned builder-owned directory."""
    require(stat.S_ISDIR(bundle.lstat().st_mode), "expected bundle directory")
    require({p.name for p in bundle.iterdir()} == {"payload"}, "sign an unsigned staging directory")
    require(not Path(key).resolve().is_relative_to(bundle.resolve()), "keep signing key outside bundle")
    spki(key, False)
    manifest = dict(
        format=1,
        product="liquid",
        version=version,
        sequence=sequence,
        target=target,
        flavor=flavor,
        schema_min=schema_min,
        schema_max=schema_max,
        files=entries(bundle / "payload"),
    )
    metadata(manifest)
    raw = encode(manifest)
    require(len(raw) <= MAX_MANIFEST, "manifest too large")
    with tempfile.TemporaryDirectory(prefix=".liquid-sign-", dir=bundle.parent) as d:
        tmp = Path(d)
        (tmp / "manifest.json").write_bytes(raw)
        openssl(
            [
                "pkeyutl",
                "-sign",
                "-rawin",
                "-inkey",
                str(key),
                "-passin",
                "pass:",
                "-in",
                str(tmp / "manifest.json"),
                "-out",
                str(tmp / "manifest.sig"),
            ]
        )
        for name in ("manifest.json", "manifest.sig"):
            (tmp / name).chmod(0o644)
        os.link(tmp / "manifest.sig", bundle / "manifest.sig")
        try:
            os.link(tmp / "manifest.json", bundle / "manifest.json")
        except OSError:
            # Restore the unsigned builder-owned stage so signing can be retried.
            (bundle / "manifest.sig").unlink()
            raise
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="cmd", required=True)
    for cmd in ("verify", "sign"):
        sub = commands.add_parser(cmd)
        sub.add_argument("bundle", type=Path)
        sub.add_argument(
            "--key", type=Path, required=True, help="trusted public PEM for verify, private PEM for sign"
        )
        if cmd == "sign":
            for name in ("version", "target"):
                sub.add_argument("--" + name, required=True)
            sub.add_argument("--flavor", choices=FLAVORS, required=True)
            for name in ("sequence", "schema-min", "schema-max"):
                sub.add_argument("--" + name, type=int, required=True)
    args = vars(parser.parse_args())
    try:
        if args.pop("cmd") == "sign":
            m = sign(**args)
        else:
            m = verify(args["bundle"], args["key"])
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"liquid-bundle: {error}\n")
    print(json.dumps({k: m[k] for k in ("product", "version", "sequence", "target", "flavor")}))


if __name__ == "__main__":
    main()
