#!/usr/bin/env python3
"""Create offline build provenance, SPDX 2.3 and license texts before signing a package."""

import argparse
from collections import defaultdict
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib
from urllib.parse import quote
import uuid
import zipfile

sys.dont_write_bytecode = True
from xim_notices import compare as compare_xim  # noqa: E402 (read-only package sources)
import native_inputs  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
COMPONENTS = {
    "liquid": "liquid-cli",
    "liquidd": "liquid-daemon",
    "liquid-desktop": "liquid-desktop",
    "liquid-native-host": "liquid-native-host",
    "liquid-native-install": "liquid-native-host",
}
NOTICE = re.compile(
    r"(?:^|[-_])(?:licen[sc]es?|copying|copyright|notice|unlicense|ofl|ftl|gplv2)(?:[._-]|$)", re.I
)
EXTERNAL = [
    ("curl", "FTP, FTPS and SFTP transports", "https://curl.se/docs/copyright.html"),
    ("libarchive", "archive extraction", "https://www.libarchive.org/"),
    ("CPython", "isolated archive and torrent helpers", "https://docs.python.org/3/license.html"),
    ("libtorrent-rasterbar with Python bindings", "BitTorrent", "https://www.libtorrent.org/"),
    (
        "FFmpeg and ffprobe",
        "media probing and muxing; licenses depend on the installed build",
        "https://ffmpeg.org/legal.html",
    ),
    (
        "yt-dlp",
        "optional extractor; distribution licenses depend on the precise artifact",
        "https://github.com/yt-dlp/yt-dlp#licensing",
    ),
]


class InventoryError(ValueError):
    pass


def need(ok, message):
    if not ok:
        raise InventoryError(message)


def run(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8")


def sha(path, algo="sha256"):
    with path.open("rb") as f:
        return hashlib.file_digest(f, algo).hexdigest()


def json_file(path, data):
    path.write_text(
        json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8", newline="\n",
    )


def cargo_graph(cargo, target, roots):
    host_line = re.search(r"^host: (\S+)$", run(cargo, "-Vv"), re.M)
    need(host_line, "Cargo did not report its host target")
    host = host_line.group(1)
    metadata = {}
    # Target filtering can omit a host-only dependency of a build script or macro.
    # The tree below still determines which of these packages belongs to the product.
    for platform in dict.fromkeys([target, host]):
        meta = json.loads(
            run(
                cargo,
                "metadata",
                "--manifest-path",
                str(ROOT / "Cargo.toml"),
                "--locked",
                "--offline",
                "--filter-platform",
                platform,
                "--format-version",
                "1",
            )
        )
        metadata.update((p["id"], p) for p in meta["packages"])
    # Cargo tree selects the shipping root packages and build/proc-macro deps.
    # metadata alone resolves additional workspace members and dev-dependencies.
    tree = run(
        cargo,
        "tree",
        "--manifest-path",
        str(ROOT / "Cargo.toml"),
        "--locked",
        "--offline",
        "--edges",
        "normal,build",
        "--target",
        target,
        "--charset",
        "ascii",
        "--prefix",
        "depth",
        *[v for root in roots for v in ("-p", root)],
    )
    by_name = defaultdict(list)
    for p in metadata.values():
        by_name[(p["name"], p["version"])].append(p)
    deps = defaultdict(set)
    packages = {}
    stack = []
    for line in tree.splitlines():
        if not line or line == "[build-dependencies]":
            continue
        match = re.fullmatch(r"(\d+)(\S+) v(\S+)(?: .*)?", line)
        need(match, f"unrecognized Cargo tree entry: {line!r}")
        depth, name, version = match.groups()
        matches = by_name[(name, version)]
        need(len(matches) == 1, f"ambiguous identity for {name} {version}")
        package = matches[0]
        key = package["id"]
        depth = int(depth)
        need(depth <= len(stack), "invalid Cargo tree depth")
        stack = stack[:depth]
        if stack:
            deps[stack[-1]].add(key)
        stack.append(key)
        packages[key] = package
    return packages, deps, metadata


def inspect_payload(payload, target):
    units = {}
    files = []
    needed = {}
    for path in sorted(payload.rglob("*")):
        if path.is_symlink():
            raise InventoryError("staging tree contains a symlink")
        if path.is_dir():
            continue
        need(path.is_file(), "non-regular staged file")
        name = path.relative_to(payload).as_posix()
        with path.open("rb") as f:
            header = f.read(20)
            elf = header.startswith(b"\x7fELF")
        if elf:
            machine = {"x86_64-unknown-linux-gnu": 62, "aarch64-unknown-linux-gnu": 183}[target]
            need(
                len(header) == 20
                and header[4:6] == bytes([2, 1])
                and int.from_bytes(header[18:20], "little") == machine,
                f"ELF target mismatch: {name}",
            )
        file_id = f"SPDXRef-File-{len(files) + 1}"
        files.append(
            dict(
                SPDXID=file_id,
                fileName="./" + name,
                checksums=[
                    {"algorithm": alg.upper(), "checksumValue": sha(path, alg)}
                    for alg in ("sha1", "sha256")
                ],
                licenseConcluded="NOASSERTION",
                copyrightText="NOASSERTION",
            )
        )
        if elf:
            need(
                path.parent == payload / "bin" and path.name in COMPONENTS,
                f"unclassified native binary in payload: {name}",
            )
            dynamic = subprocess.check_output(
                ["readelf", "-d", path], env={**os.environ, "LC_ALL": "C"}, text=True
            )
            needed[path.name] = re.findall(r"\(NEEDED\).*?\[([^\]]+)\]", dynamic)
            units[path.name] = (file_id, files[-1]["checksums"][1]["checksumValue"])
    return files, units, needed


def license_paths(folder, package):
    if package["name"] in COMPONENTS.values() or package["name"] in (
        "liquid-i18n",
        "liquid-core",
        "liquid-protocol",
    ):
        return [(name, ROOT / name) for name in ("LICENSE-MIT", "LICENSE-APACHE")]
    paths = set()
    declared = package.get("license_file")
    if declared:
        p = (folder / declared).resolve()
        need(p.is_relative_to(folder.resolve()) and p.is_file(), "invalid Cargo license-file")
        paths.add(p)
    for p in folder.rglob("*"):
        rel = p.relative_to(folder)
        if not p.is_file() or p.is_symlink():
            continue
        if NOTICE.search(p.name) or any(d.lower() == "licenses" for d in rel.parts[:-1]):
            # Fonts and Code/README examples are not license texts.
            if p.stat().st_size <= 2 * 1024**2 and b"\0" not in p.read_bytes():
                paths.add(p)
    return [(p.relative_to(folder).as_posix(), p) for p in sorted(paths)]


def zip_entry(archive, name, data):
    info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
    info.external_attr = 0o644 << 16
    info.compress_type = zipfile.ZIP_DEFLATED
    archive.writestr(info, data)


def cargo_inventory(packages, lock, notices, blobs, originals):
    output = []
    notice_index = {}
    ids = {}
    vendored = {}
    archive_checks = {"verified": 0, "lock_only": []}
    supplemental = json.loads((HERE / "upstream-notices.json").read_text(encoding="utf-8"))
    for idx, p in enumerate(sorted(packages.values(), key=lambda x: (x["name"], x["version"]))):
        name, version = p["name"], p["version"]
        key = name + "@" + version
        folder = Path(p["manifest_path"]).parent
        ref = f"SPDXRef-Cargo-{idx + 1}-{name.replace('_', '-')}"
        ids[p["id"]] = ref
        license_expression = re.sub(r"\s*/\s*", " OR ", p["license"] or "NOASSERTION")
        files = []

        def add(label, body, **extra):
            digest = hashlib.sha256(body).hexdigest()
            if digest not in blobs:
                zip_entry(notices, "texts/" + digest + ".txt", body)
                blobs.add(digest)
            files.append(dict(path=label, sha256=digest, **extra))

        for label, path in license_paths(folder, p):
            add(label, path.read_bytes())
        if not files:
            for original in supplemental.get(key, []):
                digest = original["sha256"]
                body = originals.read(digest + ".txt")
                need(
                    hashlib.sha256(body).hexdigest() == digest, f"supplemental notice differs for {key}"
                )
                add(
                    original["path"],
                    body,
                    url=original["url"],
                    reference_only=original.get("reference_only", False),
                )
            if any(f.get("reference_only") for f in files):
                # Keep the package's declaration and any source-level notices together
                # with the reference text. Do not invent a copyright holder.
                original = folder / "Cargo.toml.orig"
                declaration = original if original.is_file() else folder / "Cargo.toml"
                add(declaration.name, declaration.read_bytes())
                for candidate in [folder / "README.md", folder / "src/lib.rs"]:
                    if candidate.is_file():
                        text = candidate.read_bytes()
                        if re.search(rb"copyright|## licen[sc]e", text, re.I):
                            add(candidate.relative_to(folder).as_posix(), text)
        need(files, f"no license material for {key}; inspect upstream and register its notices")
        notice_index[key] = dict(
            declared=p["license"], authors=p["authors"], repository=p["repository"], files=files
        )
        component = dict(
            SPDXID=ref,
            name=name,
            versionInfo=version,
            filesAnalyzed=False,
            licenseDeclared=license_expression,
            licenseConcluded="NOASSERTION",
            copyrightText="NOASSERTION",
            downloadLocation="NOASSERTION",
        )
        if p["source"]:
            need(
                p["source"] == "registry+https://github.com/rust-lang/crates.io-index",
                f"unhandled dependency source for {key}",
            )
            digest = lock[(name, version, p["source"])]["checksum"]
            cache = folder.parents[2] / "cache" / folder.parent.name / (folder.name + ".crate")
            if folder.parent.parent.name == "src" and cache.is_file():
                need(sha(cache) == digest, f"cached crate differs from Cargo.lock: {key}")
                archive_checks["verified"] += 1
            else:
                archive_checks["lock_only"].append(key)
            component.update(
                downloadLocation=f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                checksums=[dict(algorithm="SHA256", checksumValue=digest)],
                externalRefs=[
                    dict(
                        referenceCategory="PACKAGE-MANAGER",
                        referenceType="purl",
                        referenceLocator=f"pkg:cargo/{name}@{quote(version, safe='')}",
                    )
                ],
            )
        else:
            relative = folder.relative_to(ROOT).as_posix()
            component["sourceInfo"] = f"Workspace source {relative}."
            if relative.startswith("vendor/"):
                component["sourceInfo"] = f"Patched in {relative}. See the included vendor inventory."
                vendored[name] = dict(
                    path=relative,
                    version=version,
                    repository=p["repository"],
                    tree=run("git", "rev-parse", "HEAD:" + relative).strip(),
                )
        output.append(component)
    return output, ids, notice_index, vendored, archive_checks


def packaging_sources(payload):
    packaging = HERE.parent
    sources = [
        "stage.py",
        "supply/inventory.py",
        "supply/native_inputs.py",
        "supply/xim_notices.py",
        "supply/upstream-notices.json",
        "supply/upstream-notices.zip",
    ]
    digests = {name: sha(packaging / name) for name in sources}
    manager = payload / "share/liquid/installer"
    for staged in sorted(manager.rglob("*.py")):
        name = staged.relative_to(manager).as_posix()
        source_hash = sha(packaging / name)
        need(sha(staged) == source_hash, "staged installer differs from packaging sources: " + name)
        digests[name] = source_hash
    need("install.py" in digests and "supply/bundle.py" in digests, "missing signed installer sources")
    return digests


def copied_documents(payload, flavor):
    # Packager documentation may have its own revision after the Rust sources
    # are frozen. Bind the copy to the assembly checkout and its recorded path.
    root = HERE.parents[1]
    doc = "README.md" if flavor == "desktop" else "docs/CLI.md"
    sources = {
        "share/liquid/licenses/LICENSE-MIT": "LICENSE-MIT",
        "share/liquid/licenses/LICENSE-APACHE": "LICENSE-APACHE",
        "share/liquid/docs/" + Path(doc).name: doc,
        "share/man/es/man1/liquid.1": "docs/liquid.1",
    }
    if flavor == "desktop":
        sources["share/liquid/extensions/README.md"] = "apps/browser-extension/README.md"
    records = {}
    for name, original in sources.items():
        digest = sha(root / original)
        need(sha(payload / name) == digest, "packaged document differs from its source: " + name)
        records[name] = dict(source=original, sha256=digest)
    return records


def build_units(path, units, resolved, artifact_dir):
    """Recover the build's observed features and match its compiler outputs."""
    matched = {}
    seen = defaultdict(set)
    success = False
    local = {(p["name"], p["version"]): p for p in resolved.values() if not p["source"]}
    with path.open("r", encoding="utf-8") as f:
        for line in f:
            need(not success, "unexpected events after Cargo build completion")
            record = json.loads(line)
            if record.get("reason") == "build-finished":
                need(record["success"] is True, "Cargo build failed")
                success = True
            if record.get("reason") != "compiler-artifact":
                continue
            key = record["package_id"]
            pkg = resolved.get(key)
            if not pkg and key.startswith("path+file:"):
                # The builder may have used a different absolute checkout path.
                fragment = key.rsplit("#", 1)[-1]
                name, sep, version = fragment.partition("@")
                if not sep:
                    name, version = key.split("#")[0].rsplit("/", 1)[-1], fragment
                pkg = local.get((name, version))
            need(pkg, f"compiler artifact outside the resolved Cargo metadata: {key}")
            seen[pkg["id"]].add(tuple(sorted(record["features"])))
            name = record["target"]["name"]
            if name in units and "bin" in record["target"]["kind"] and record.get("executable"):
                exe = Path(record["executable"])
                if artifact_dir:
                    suffix = ".exe" if record["executable"].lower().endswith(".exe") else ""
                    exe = artifact_dir / (name + suffix)
                need(
                    pkg["name"] == COMPONENTS[name] and exe.is_file() and sha(exe) == units[name][1],
                    f"{name} differs from compiler artifact",
                )
                matched[name] = dict(
                    package=COMPONENTS[name], sha256=units[name][1], profile=record["profile"]
                )
    need(success, "Cargo did not record successful build completion")
    need(
        matched.keys() == units.keys(), "one or more staged binaries have no matching compiler artifact"
    )
    features = {
        resolved[k]["name"] + "@" + resolved[k]["version"]: sorted(sets) for k, sets in seen.items()
    }
    return dict(
        cargo_jsonl_sha256=sha(path),
        verified_binaries=matched,
        executable_source="archived_builder_copy" if artifact_dir else "cargo_output_path",
        observed_feature_sets=features,
    ), set(seen)


def sqlite_runtime(packages, notices, index):
    pkg = next(p for p in packages.values() if p["name"] == "libsqlite3-sys")
    folder = Path(pkg["manifest_path"]).parent / "sqlite3"
    # rusqlite's bundled feature selects this amalgamation in Cargo.toml.
    with (folder / "sqlite3.c").open("rb") as f:
        header = f.read(8192)
    version = re.search(rb"version ([0-9]+\.[0-9]+\.[0-9]+)\.", header)
    notice = re.search(rb"/\*\n\*\* 2001 September 15.+?\*/", header, re.S)
    need(version and notice, "inspect updated SQLite amalgamation and notices")
    version = version[1].decode()
    path = "embedded/sqlite/copyright.txt"
    zip_entry(notices, path, notice[0] + b"\n")
    index["sqlite@" + version] = dict(files=[path], source="https://sqlite.org/copyright.html")
    return dict(
        name="sqlite",
        versionInfo=version,
        SPDXID="SPDXRef-SQLite",
        filesAnalyzed=False,
        licenseDeclared="blessing",
        licenseConcluded="NOASSERTION",
        copyrightText="NOASSERTION",
        downloadLocation="https://sqlite.org/download.html",
        sourceInfo="Bundled amalgamation from "
        + pkg["name"]
        + " "
        + pkg["version"]
        + ". sqlite3.c SHA-256 "
        + sha(folder / "sqlite3.c"),
    )


def rust_runtime(rustc, notices, index):
    version = run(rustc, "-Vv").strip()
    details = dict(line.split(": ", 1) for line in version.splitlines()[1:] if ": " in line)
    need(
        details.get("release") and re.fullmatch(r"[0-9a-f]{40}", details.get("commit-hash", "")),
        "unknown Rust toolchain identity",
    )
    # The minimal rust-docs installation ships its standard library notices here.
    docs = Path(run(rustc, "--print", "sysroot").strip()) / "share/doc/rust"
    material = [docs / "COPYRIGHT-library.html", *sorted((docs / "licenses").glob("*.txt"))]
    need(
        material[0].is_file() and len(material) > 1,
        "install rust-docs for this exact toolchain to collect its library notices",
    )
    paths = []
    for file in material:
        path = "embedded/rust/" + file.relative_to(docs).as_posix()
        zip_entry(notices, path, file.read_bytes())
        paths.append(path)
    url = "https://github.com/rust-lang/rust/tree/" + details["commit-hash"] + "/library"
    index["rust-std@" + details["release"]] = dict(files=paths, source=url)
    component = dict(
        name="rust-std",
        versionInfo=details["release"],
        SPDXID="SPDXRef-RustStd",
        filesAnalyzed=False,
        licenseDeclared="NOASSERTION",
        licenseConcluded="NOASSERTION",
        copyrightText="NOASSERTION",
        downloadLocation=url,
        sourceInfo="Toolchain standard library and compiler runtime. See component notices in embedded/rust.",
    )
    return version, component


def validate_builder(manifest_path, record, units, target, rust_version, expected_profile="release"):
    build = json.loads(manifest_path.read_text(encoding="utf-8"))
    need(
        build.get("target") == target and build.get("profile") == expected_profile,
        "builder target or profile differs",
    )
    for binary in record["verified_binaries"].values():
        profile = binary["profile"]
        need(profile["test"] is False, "compiler produced a test executable")
        if expected_profile == "release":
            need(
                profile["debug_assertions"] is False and profile["opt_level"] != "0",
                "expected optimized distribution compiler artifacts",
            )
        else:
            need(profile["debug_assertions"] is True, "expected development compiler artifacts")
    commit = build.get("commit", "")
    need(re.fullmatch(r"[0-9a-f]{40}", commit), "invalid source commit")
    for tree in ("apps", "crates", "vendor", "design"):
        reported = build["source_trees"][tree]
        need(
            run("git", "rev-parse", commit + ":" + tree).strip() == reported,
            "incorrect source tree: " + tree,
        )
    paths = ("apps", "crates", "vendor", "design", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
    changed = run("git", "diff", "--name-only", commit, "--", *paths)
    untracked = run("git", "ls-files", "--others", "--exclude-standard", "--", *paths)
    need(not changed and not untracked, "inventory checkout differs from the build source")
    need(build["cargo_lock_sha256"] == sha(ROOT / "Cargo.lock"), "Cargo.lock differs from the build")
    need(build["rustc_verbose"].strip() == rust_version, "Rust toolchain differs from the build")
    need(
        build["cargo_messages_sha256"] == record["cargo_jsonl_sha256"],
        "Cargo event log differs from build record",
    )
    need(
        all(build["binaries_sha256"].get(n) == digest for n, (_, digest) in units.items()),
        "payload differs from builder digests",
    )


def create(
    bundle,
    target,
    flavor,
    cargo,
    rustc,
    build_record,
    build_manifest,
    patch_cache,
    artifact_dir,
    bins=None,
    profile="release",
    linker_notices=None,
):
    bundle = Path(bundle)
    expected = set(COMPONENTS) if flavor == "desktop" else {"liquid", "liquidd"}
    if bins is None:
        need(
            target == "x86_64-unknown-linux-gnu" and profile == "release" and not linker_notices,
            "Linux bundles require a native release inventory",
        )
        payload = bundle / "payload"
        destination = payload / "share/liquid/compliance"
        files, units, libraries = inspect_payload(payload, target)
    else:
        need(
            target in native_inputs.TARGETS and build_record and build_manifest,
            "native binary inventories require a PE/Mach-O target, Cargo log and builder manifest",
        )
        need(not bundle.is_symlink(), "choose a fresh inventory destination")
        destination = bundle
        files, units, libraries = native_inputs.files_and_units(bins, target, expected)
    need(not destination.exists(), "use a fresh inventory destination")
    need(units.keys() == expected, "staged native binaries do not match selected flavor")
    roots = sorted({COMPONENTS[n] for n in units})
    packages, dependencies, resolved = cargo_graph(cargo, target, roots)
    co_built = set()
    record = None
    if artifact_dir:
        need(
            build_record and build_manifest,
            "archived outputs require both Cargo JSONL and the builder manifest",
        )
        need(
            not artifact_dir.resolve().is_relative_to(bundle.resolve()),
            "use the original builder output directory",
        )
    if build_record:
        record, observed = build_units(build_record, units, resolved, artifact_dir)
        selected = set(packages)
        co_built = observed - selected
        record["selected_graph_unbuilt"] = sorted(
            resolved[k]["name"] + "@" + resolved[k]["version"] for k in selected - observed
        )
        # Keep link-time/build-time notices conservative when Cargo unified
        # features across binaries. Distinguish co-built inputs in the SPDX graph.
        for key in co_built:
            packages[key] = resolved[key]
    lock = {
        (p["name"], p["version"], p.get("source")): p
        for p in tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    }
    epoch = (
        os.environ.get("SOURCE_DATE_EPOCH") or run("git", "show", "-s", "--format=%ct", "HEAD").strip()
    )
    created = datetime.fromtimestamp(int(epoch), timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    document_name = "Liquid-" + flavor + "-" + target
    relations = []

    def relation(left, kind, right):
        relations.append(dict(spdxElementId=left, relationshipType=kind, relatedSpdxElement=right))

    relation("SPDXRef-DOCUMENT", "DESCRIBES", "SPDXRef-Liquid")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=bundle.parent, prefix=".liquid-inventory-") as tmp:
        work = Path(tmp) / "compliance"
        work.mkdir()
        with (
            zipfile.ZipFile(work / "third-party-notices.zip", "w") as notices,
            zipfile.ZipFile(HERE / "upstream-notices.zip") as originals,
        ):
            blobs = set()
            records, ids, index, vendor, archive_checks = cargo_inventory(
                packages, lock, notices, blobs, originals
            )
            for pkg in packages.values():
                if pkg["id"] in co_built:
                    relations.append(
                        dict(
                            spdxElementId="SPDXRef-Liquid",
                            relationshipType="OTHER",
                            relatedSpdxElement=ids[pkg["id"]],
                            comment="Compiler artifact from the same multi-product build.",
                        )
                    )
                if pkg["name"] in roots:
                    relation("SPDXRef-Liquid", "DEPENDS_ON", ids[pkg["id"]])
                for dep in sorted(dependencies[pkg["id"]]):
                    relation(ids[pkg["id"]], "DEPENDS_ON", ids[dep])
            data = ROOT / "crates/liquid-core/src/calendar/tzdb"
            zone_files = []
            for item in ("LICENSE", "LICENSE-APACHE", "README.md"):
                path = "embedded/tzdata/" + item
                zip_entry(notices, path, (data / item).read_bytes())
                zone_files.append(path)
            index["tzdata@2026.6"] = dict(
                files=zone_files, source="https://pypi.org/project/tzdata/2026.6/"
            )
            if linker_notices:
                for item in sorted(linker_notices.iterdir()):
                    need(item.is_file() and not item.is_symlink(), "invalid linker notice")
                    notice = "embedded/linker/" + item.name
                    zip_entry(notices, notice, item.read_bytes())
                    index["linker/" + item.name] = dict(files=[notice])
            rust_version, rust_component = rust_runtime(rustc, notices, index)
            records.append(rust_component)
            records.append(sqlite_runtime(packages, notices, index))
            sqlite_sys = next(p for p in packages.values() if p["name"] == "libsqlite3-sys")
            relation(ids[sqlite_sys["id"]], "DEPENDS_ON", "SPDXRef-SQLite")
            relation("SPDXRef-Liquid", "DEPENDS_ON", rust_component["SPDXID"])
            zip_entry(notices, "patched-sources.md", (ROOT / "vendor/README.md").read_bytes())
            patch_checker = ROOT / "scripts/verify-gpui-patch.py"
            zip_entry(notices, "patched/verify-gpui-patch.py", patch_checker.read_bytes())
            if patch_cache:
                comparison = subprocess.check_output(
                    [sys.executable, "-B", patch_checker],
                    cwd=ROOT,
                    env={**os.environ, "CARGO_HOME": str(patch_cache.resolve())},
                )
                report = json.loads(comparison)
                need(report, "empty GPUI patch comparison")
                zip_entry(notices, "patched/gpui-comparison.json", comparison)
                xim_report = compare_xim(ROOT, patch_cache)
                zip_entry(
                    notices,
                    "patched/xim-comparison.json",
                    json.dumps(xim_report, indent=2, sort_keys=True).encode() + b"\n",
                )
                report.update(xim_report)
                for name in vendor.keys() & report.keys():
                    vendor[name]["verified_upstream_archive_sha256"] = report[name]["archive_sha256"]
            for name, info in vendor.items():
                folder = ROOT / info["path"]
                for filename in ("LIQUID.md", ".cargo_vcs_info.json"):
                    source_note = folder / filename
                    if source_note.is_file():
                        archive_path = "patched/" + name + "/" + filename
                        zip_entry(notices, archive_path, source_note.read_bytes())
                        info.setdefault("notices", []).append(archive_path)
            zip_entry(
                notices,
                "index.json",
                json.dumps(index, ensure_ascii=False, indent=2, sort_keys=True).encode(),
            )
        records.append(
            dict(
                name="tzdata",
                versionInfo="2026.6",
                SPDXID="SPDXRef-TZData",
                filesAnalyzed=False,
                licenseDeclared="Apache-2.0",
                licenseConcluded="NOASSERTION",
                copyrightText="NOASSERTION",
                downloadLocation="https://pypi.org/project/tzdata/2026.6/",
                sourceInfo="Compiled IANA 2026f data with upstream notices in third-party-notices.zip.",
            )
        )
        core = next(p for p in packages.values() if p["name"] == "liquid-core")
        relation(ids[core["id"]], "DEPENDS_ON", "SPDXRef-TZData")
        payload_sha1 = sorted(f["checksums"][0]["checksumValue"] for f in files)
        records.append(
            dict(
                name=document_name,
                SPDXID="SPDXRef-Liquid",
                downloadLocation="NOASSERTION",
                filesAnalyzed=True,
                licenseDeclared="MIT OR Apache-2.0",
                licenseConcluded="NOASSERTION",
                copyrightText="NOASSERTION",
                packageVerificationCode=dict(
                    packageVerificationCodeValue=hashlib.sha1("".join(payload_sha1).encode()).hexdigest()
                ),
                comment=(
                    "Staged distribution content before this inventory. The signed manifest includes the completed compliance tree."
                    if bins is None
                    else "Cargo program binaries before native container assembly. Container assets, external launchers and signing are audited separately."
                ),
            )
        )
        for file in files:
            relation("SPDXRef-Liquid", "CONTAINS", file["SPDXID"])
        for name, (fid, _) in units.items():
            pkg = next(p for p in packages.values() if p["name"] == COMPONENTS[name])
            relation(fid, "GENERATED_FROM", ids[pkg["id"]])
        relations.sort(
            key=lambda rel: (rel["spdxElementId"], rel["relationshipType"], rel["relatedSpdxElement"])
        )
        identity = json.dumps([document_name, created, records, files, relations], sort_keys=True)
        namespace = str(uuid.uuid5(uuid.NAMESPACE_URL, identity))
        document = dict(
            spdxVersion="SPDX-2.3",
            dataLicense="CC0-1.0",
            SPDXID="SPDXRef-DOCUMENT",
            name=document_name,
            documentNamespace="https://github.com/DR4G4NS/Liquid-Desktop/sbom/" + namespace,
            creationInfo=dict(created=created, creators=["Tool: Liquid inventory 1"]),
            packages=records,
            files=files,
            relationships=relations,
        )
        json_file(work / "sbom.spdx.json", document)
        git_commit = run("git", "rev-parse", "HEAD").strip()
        tree_status = run(
            "git",
            "status",
            "--porcelain",
            "--",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            "apps",
            "vendor",
            "crates",
        )
        provenance = dict(
            format=1,
            created=created,
            target=target,
            flavor=flavor,
            inventory_checkout=git_commit,
            inventory_checkout_sources_dirty=bool(tree_status),
            lock_sha256=sha(ROOT / "Cargo.lock"),
            toolchain_file_sha256=sha(ROOT / "rust-toolchain.toml"),
            cargo=run(cargo, "--version", "--verbose").strip(),
            rustc=rust_version,
            sbom_sha256=sha(work / "sbom.spdx.json"),
            notices_sha256=sha(work / "third-party-notices.zip"),
            binary_sha256={n: d for n, (_, d) in units.items()},
            optional_unbundled=[
                dict(name=name, used_for=purpose, upstream_license=license_url)
                for name, purpose, license_url in EXTERNAL
            ],
        )
        if bins is None:
            provenance.update(
                native_elf_needed=libraries,
                installer_requirements=[
                    dict(
                        name="Python",
                        minimum="3.11",
                        upstream_license="https://docs.python.org/3/license.html",
                    ),
                    dict(
                        name="OpenSSL",
                        minimum="3.0",
                        upstream_license="https://openssl-library.org/source/license/",
                    ),
                ],
                packaging_sources_sha256=packaging_sources(payload),
                copied_documents=copied_documents(payload, flavor),
            )
        else:
            provenance.update(
                binary_inventory_scope="Cargo product binaries before native container assembly",
                linked_libraries=libraries,
                build_profile=profile,
                inventory_sources_sha256={
                    p: sha(HERE / p)
                    for p in (
                        "inventory.py",
                        "native_inputs.py",
                        "xim_notices.py",
                        "upstream-notices.json",
                        "upstream-notices.zip",
                    )
                },
                linker_notices_sha256={p.name: sha(p) for p in sorted(linker_notices.iterdir())}
                if linker_notices
                else {},
            )
        provenance.update(patched_cargo_sources=vendor, registry_archive_checks=archive_checks)
        if build_record:
            provenance["build_artifacts"] = record
        if build_manifest:
            need(build_record, "a builder manifest requires its Cargo JSONL record")
            validate_builder(
                build_manifest, provenance["build_artifacts"], units, target, rust_version, profile
            )
            provenance["build_manifest_sha256"] = sha(build_manifest)
            (work / "build.json").write_bytes(build_manifest.read_bytes())
        json_file(work / "provenance.json", provenance)
        (work / "README.txt").write_text(
            "sbom.spdx.json identifies the staged files and the locked Cargo graph for this target and flavor.\n"
            "Build dependencies and procedural macros are included. third-party-notices.zip contains their license and\n"
            "notice material indexed by name and version. Embedded timezone data have a separate entry.\n"
            "provenance.json records host-provided native libraries and optional, separately installed helpers.\n"
            + (
                "Verify the bundle manifest with an independently trusted key before installation.\n"
                if bins is None
                else "This inventory covers the Cargo programs before container assembly and platform signing.\n"
            ),
            encoding="utf-8", newline="\n",
        )
        # A Debian archive can install these as root for ordinary users to read.
        for item in work.iterdir():
            item.chmod(0o644)
        work.chmod(0o755)
        work.rename(destination)
    return dict(
        spdx_packages=len(records),
        cargo_packages=len(packages),
        relationships=len(relations),
        staged_files=len(files),
        co_built_cargo_packages=len(co_built),
        verified_build_record=bool(build_record),
        binaries=sorted(units),
    )


def main():
    global ROOT
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument(
        "--target", required=True, choices=["x86_64-unknown-linux-gnu", *native_inputs.TARGETS]
    )
    parser.add_argument("--flavor", choices=["headless", "desktop"], required=True)
    parser.add_argument("--cargo", default="cargo")
    parser.add_argument(
        "--bins",
        type=Path,
        help="for Windows/macOS, inventory these Cargo binaries into the output directory",
    )
    parser.add_argument("--profile", choices=("release", "dev"), default="release")
    parser.add_argument(
        "--linker-notices",
        type=Path,
        help="directory of applicable toolchain notice files to embed with a native binary inventory",
    )
    parser.add_argument(
        "--artifact-dir",
        type=Path,
        help="compare to the builder's archived bin/ directory and its manifest instead of live Cargo paths",
    )
    parser.add_argument(
        "--patch-cache",
        type=Path,
        help="verify GPUI diffs against pinned upstream crate archives in this Cargo home",
    )
    parser.add_argument("--rustc", default=os.environ.get("RUSTC", "rustc"))
    parser.add_argument(
        "--source", type=Path, default=ROOT, help="matching source checkout containing Cargo.lock"
    )
    parser.add_argument(
        "--build-record",
        type=Path,
        help="JSONL from cargo build --message-format=json-render-diagnostics",
    )
    parser.add_argument(
        "--build-manifest", type=Path, help="public, credential-free builder record to include verbatim"
    )
    args = parser.parse_args()
    import_context = args.source.resolve()
    del args.source
    ROOT = import_context
    try:
        print(json.dumps(create(**vars(args))))
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        parser.exit(1, f"liquid-inventory: {error}\n")


if __name__ == "__main__":
    main()
