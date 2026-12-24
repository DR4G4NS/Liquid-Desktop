"""Inspect a set of Cargo PE or Mach-O products before native packaging."""

import hashlib
import os
import re
import shutil
import struct
import subprocess


TARGETS = (
    "x86_64-pc-windows-gnu",
    "x86_64-pc-windows-msvc",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
)


def imports(path, target):
    env = {**os.environ, "LC_ALL": "C"}
    if "-windows-" in target:
        with path.open("rb") as stream:
            header = stream.read(64)
            if len(header) != 64 or header[:2] != b"MZ":
                raise ValueError(f"missing DOS header in {path.name}")
            stream.seek(struct.unpack_from("<I", header, 60)[0])
            image = stream.read(26)
        if (
            len(image) != 26
            or image[:6] != b"PE\0\0\x64\x86"
            or image[24:26] != b"\x0b\x02"
            or struct.unpack_from("<H", image, 22)[0] & 0x2002 != 2
        ):
            raise ValueError(f"expected AMD64 PE32+ executable in {path.name}")
        # Dumpbin can print a UTF-8 source path even under a legacy Windows
        # code page. Only the import names have a defined ASCII representation.
        tool = shutil.which("llvm-objdump") or shutil.which("objdump")
        if tool:
            report = subprocess.check_output([tool, "-p", path], env=env)
            names = re.findall(rb"^\s*DLL Name:\s*(\S+)", report, re.M | re.I)
        else:
            report = subprocess.check_output(["dumpbin", "/DEPENDENTS", path], env=env)
            names = re.findall(rb"^\s+(\S+\.dll)\s*$", report, re.M | re.I)
        if not names:
            raise ValueError(f"no DLL import names recognized in {path.name}")
        return sorted({name.decode("ascii").lower() for name in names})
    arch = "arm64" if target.startswith("aarch64-") else "x86_64"
    subprocess.run(["lipo", "-verify_arch", arch, path], check=True, env=env)
    headers = subprocess.check_output(["otool", "-arch", arch, "-hv", path], text=True, env=env)
    if not re.search(r"\bEXECUTE\b", headers):
        raise ValueError(f"expected a Mach-O executable in {path.name}")
    report = subprocess.check_output(["otool", "-arch", arch, "-L", path], text=True, env=env)
    names = re.findall(r"^\s+(.+?) \(compatibility version ", report, re.M)
    if not names:
        raise ValueError(f"no linked libraries recognized in {path.name}")
    return sorted(set(names))


def files_and_units(bins, target, expected):
    files = []
    units = {}
    libraries = {}
    suffix = ".exe" if "-windows-" in target else ""
    for name in sorted(expected):
        path = bins / (name + suffix)
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"expected regular compiler output for {name}")
        digests = []
        for algorithm in ("sha1", "sha256"):
            with path.open("rb") as f:
                digest = hashlib.file_digest(f, algorithm).hexdigest()
            digests.append(dict(algorithm=algorithm.upper(), checksumValue=digest))
        libraries[name] = imports(path, target)
        ref = f"SPDXRef-File-{len(files) + 1}"
        files.append(
            dict(
                SPDXID=ref,
                fileName="./" + path.name,
                checksums=digests,
                licenseConcluded="NOASSERTION",
                copyrightText="NOASSERTION",
            )
        )
        units[name] = (ref, digests[-1]["checksumValue"])
    return files, units, libraries
