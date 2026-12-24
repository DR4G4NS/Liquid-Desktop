#!/usr/bin/env python3
"""Exercise the signed bundle boundary and audit a completed local package."""

import argparse
import copy
from datetime import datetime, timezone
import hashlib
import json
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "packaging/supply"))
import bundle as signed  # noqa: E402 (resolve the repository verifier)

# spdx/spdx-spec v2.3.1, schemas/spdx-schema.json.
SPDX_SCHEMA_SHA256 = "4126dc29f15e92feec92e9622f4939131ad58b125d6f578aa93e980a6e6f3212"


def check(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def generate_key(private, public):
    signed.openssl(["genpkey", "-algorithm", "ED25519", "-out", str(private)])
    signed.openssl(["pkey", "-in", str(private), "-pubout", "-out", str(public)])


def signature_tests(root):
    private = root / "test-key.pem"
    pub = root / "test-public.pem"
    other = root / "other-public.pem"
    generate_key(private, pub)
    generate_key(root / "other-key.pem", other)
    source = root / "bundle"
    payload = source / "payload"
    payload.mkdir(parents=True)
    file = payload / "file"
    file.write_bytes(b"Liquid test\n")
    file.chmod(0o644)
    manifest = signed.sign(
        source, private, "0.1.0-test", 7, "x86_64-unknown-linux-gnu", "headless", 28, 29
    )
    check(signed.verify(source, pub) == manifest, "valid fixture must verify")
    manifest_path = source / "manifest.json"
    sig = source / "manifest.sig"
    good_data = manifest_path.read_bytes()
    good_sig = sig.read_bytes()
    results = ["valid_ed25519"]

    def rejects(label, trusted=pub):
        try:
            signed.verify(source, trusted)
        except (ValueError, OSError, subprocess.SubprocessError):
            results.append(label)
        else:
            raise AssertionError(f"fixture incorrectly accepted: {label}")

    rejects("wrong_public_key", other)
    non_ed = root / "ec-key.pem"
    signed.openssl(
        ["genpkey", "-algorithm", "EC", "-pkeyopt", "ec_paramgen_curve:P-256", "-out", str(non_ed)]
    )
    signed.openssl(["pkey", "-in", str(non_ed), "-pubout", "-out", str(other)])
    rejects("wrong_key_algorithm", other)
    sig.write_bytes(good_sig[:32])
    rejects("truncated_signature")
    sig.write_bytes(bytes([good_sig[0] ^ 1]) + good_sig[1:])
    rejects("altered_signature")
    sig.write_bytes(good_sig)
    manifest_path.write_bytes(signed.encode({**manifest, "sequence": 8}))
    rejects("altered_signed_sequence")
    manifest_path.write_bytes(good_data)
    file.write_bytes(b"liquid test\n")
    rejects("modified_file_same_size")
    file.unlink()
    rejects("missing_file")
    file.symlink_to(private)
    rejects("symlink")
    file.unlink()
    file.write_bytes(b"Liquid test\n")
    file.chmod(0o755)
    rejects("changed_mode")
    file.chmod(0o644)
    extra = payload / "extra"
    extra.write_bytes(b"")
    rejects("extra_file")
    extra.unlink()
    extra.mkdir()
    rejects("unsigned_empty_directory")
    extra.rmdir()
    (source / "sidecar").touch()
    rejects("unsigned_top_level_entry")
    (source / "sidecar").unlink()
    payload.chmod(0o777)
    rejects("writable_payload_directory")
    payload.chmod(0o755)

    # Even a correctly signed malformed document must be rejected.
    def resign(data):
        manifest_path.write_bytes(data)
        signed.openssl(
            [
                "pkeyutl",
                "-sign",
                "-rawin",
                "-inkey",
                str(private),
                "-in",
                str(manifest_path),
                "-out",
                str(sig),
            ]
        )

    malformed = copy.deepcopy(manifest)
    malformed["files"][0]["path"] = "../file"
    resign(signed.encode(malformed))
    rejects("signed_parent_reference")
    resign(signed.encode({**manifest, "files": manifest["files"] * 2}))
    rejects("signed_duplicate_file")
    resign(signed.encode({**manifest, "format": True}))
    rejects("signed_invalid_format")
    resign(signed.encode({**manifest, "schema_min": 30}))
    rejects("signed_invalid_schema_range")
    resign(json.dumps(manifest, indent=4).encode())
    rejects("signed_noncanonical_json")
    manifest_path.write_bytes(good_data)
    sig.write_bytes(good_sig)
    check(signed.verify(source, pub) == manifest, "fixture not restored")
    return results


def check_assembly(commit, provenance, signed_files):
    """Validate the packager's sources independently of the earlier Rust build."""
    check(re.fullmatch(r"[a-f0-9]{40}", commit), "expected the complete assembly commit SHA")
    sources = {
        "packaging/" + name: digest for name, digest in provenance["packaging_sources_sha256"].items()
    }
    sources.update((info["source"], info["sha256"]) for info in provenance["copied_documents"].values())
    for path, expected in sources.items():
        raw = subprocess.check_output(["git", "cat-file", "blob", commit + ":" + path], cwd=ROOT)
        check(hashlib.sha256(raw).hexdigest() == expected, "assembly source differs at " + path)
    extensions = {}
    if provenance["flavor"] == "desktop":
        # Run the explicitly selected revision's generator with only its tracked inputs.
        with tempfile.TemporaryDirectory(prefix="liquid-assembly-extension-") as temp:
            folder = Path(temp)
            prefix = "apps/browser-extension/"
            tracked = subprocess.check_output(
                [
                    "git",
                    "ls-tree",
                    "-rz",
                    "--name-only",
                    commit,
                    "--",
                    prefix + "build.cjs",
                    prefix + "development-identity.json",
                    prefix + "package.json",
                    prefix + "src/",
                    "design/liquid.ico",
                ],
                cwd=ROOT,
            )
            for name in tracked.decode().strip("\0").split("\0"):
                check(
                    name.startswith(prefix) or name == "design/liquid.ico",
                    "unexpected extension input path",
                )
                # Preserve the relative paths used by the tracked generator,
                # including the shared icon outside apps/browser-extension.
                destination = folder / name
                destination.parent.mkdir(exist_ok=True, parents=True)
                destination.write_bytes(
                    subprocess.check_output(["git", "cat-file", "blob", commit + ":" + name], cwd=ROOT)
                )
            for browser in ("firefox", "chromium"):
                output = folder / browser
                subprocess.run(
                    ["node", folder / prefix / "build.cjs", browser, output], check=True
                )
                actual = {
                    p.relative_to(output).as_posix(): digest(p) for p in output.rglob("*") if p.is_file()
                }
                label = f"share/liquid/extensions/{browser}/"
                packaged = {
                    n.removeprefix(label): h for n, h in signed_files.items() if n.startswith(label)
                }
                check(actual == packaged, f"extension {browser} differs from the assembly revision")
                extensions[browser] = len(actual)
    return dict(commit=commit, sources_sha256=sources, reproduced_extension_files=extensions)


def inspect_package(path, key, schema, require_build, assembly_commit=None):
    manifest = signed.verify(path, key)
    payload = path / "payload"
    compliance = payload / "share/liquid/compliance"
    signed_files = {f["path"]: f["sha256"] for f in manifest["files"]}
    provenance = json.loads((compliance / "provenance.json").read_text())
    check(
        (provenance["target"], provenance["flavor"]) == (manifest["target"], manifest["flavor"]),
        "inventory identity differs from signed package",
    )
    for name, sha256 in provenance["binary_sha256"].items():
        check(signed_files["bin/" + name] == sha256, "binary digest differs from provenance")
    for document_name, origin in provenance.get("copied_documents", {}).items():
        check(signed_files[document_name] == origin["sha256"], "packaged document differs from source")
    manager = "share/liquid/installer/"
    for name, content_hash in signed_files.items():
        if name.startswith(manager) and name.endswith(".py"):
            check(
                provenance["packaging_sources_sha256"].get(name.removeprefix(manager)) == content_hash,
                "installed manager differs from its recorded source",
            )
    expected = {k: v for k, v in signed_files.items() if not k.startswith("share/liquid/compliance/")}
    report = audit_inventory(compliance, provenance, expected, schema, require_build)
    report.update(
        sequence=manifest["sequence"],
        manifest_sha256=digest(path / "manifest.json"),
        public_key_spki_sha256=hashlib.sha256(signed.spki(key, True)).hexdigest(),
        signature_bytes=(path / "manifest.sig").stat().st_size,
        signed_files=len(signed_files),
    )
    if assembly_commit:
        report["verified_assembly"] = check_assembly(assembly_commit, provenance, signed_files)
    return report


def inspect_native(compliance, bins, target, flavor, schema):
    import native_inputs
    from inventory import COMPONENTS

    provenance = json.loads((compliance / "provenance.json").read_text())
    build = json.loads((compliance / "build.json").read_text())
    check(
        (provenance["target"], build["target"], provenance["flavor"]) == (target, target, flavor),
        "native build target/flavor mismatch",
    )
    names = set(COMPONENTS) if flavor == "desktop" else {"liquidd", "liquid"}
    files, units, libraries = native_inputs.files_and_units(bins, target, names)
    expected = {f["fileName"][2:]: f["checksums"][1]["checksumValue"] for f in files}
    check(
        provenance["binary_sha256"] == {n: d for n, (_, d) in units.items()},
        "native binary hash mismatch",
    )
    check(provenance["linked_libraries"] == libraries, "native imports differ")
    compiler_hashes = provenance["binary_sha256"]
    signing = provenance.get("preseal_signing")
    if signing:
        check(
            target.endswith("-apple-darwin")
            and signing["tool"] == "/usr/bin/codesign"
            and re.fullmatch(r"[0-9A-F]{40}", signing["certificate_sha1"]),
            "unexpected signing transformation",
        )
        compiler_hashes = signing["compiler_binary_sha256"]
        check(set(compiler_hashes) == names, "signing map omits a compiler output")
        requirement = 'certificate leaf = H"' + signing["certificate_sha1"] + '"'
        for name in sorted(names):
            subprocess.run(
                ["/usr/bin/codesign", "--verify", "--strict", "-R=" + requirement, bins / name],
                check=True,
            )
    report = audit_inventory(compliance, provenance, expected, schema, True, compiler_hashes)
    report.update(
        profile=build["profile"],
        source=build["commit"],
        imports=libraries,
        linker_material_sha256=provenance["linker_notices_sha256"],
    )
    return report


def audit_inventory(compliance, provenance, expectation, schema, require_build, compiler_hashes=None):
    spdx = compliance / "sbom.spdx.json"
    notices = compliance / "third-party-notices.zip"
    document = json.loads(spdx.read_text())
    check(
        provenance["notices_sha256"] == digest(notices) and provenance["sbom_sha256"] == digest(spdx),
        "provenance checksums differ",
    )
    package_ids = {p["SPDXID"] for p in document["packages"]}
    file_ids = {f["SPDXID"] for f in document["files"]}
    all_ids = package_ids | file_ids | {document["SPDXID"]}
    check(len(all_ids) == len(document["packages"]) + len(document["files"]) + 1, "duplicate SPDX ID")
    check(
        all(
            r["spdxElementId"] in all_ids and r["relatedSpdxElement"] in all_ids
            for r in document["relationships"]
        ),
        "unresolved SPDX relationship",
    )
    reported_files = {
        f["fileName"].removeprefix("./"): next(
            c["checksumValue"] for c in f["checksums"] if c["algorithm"] == "SHA256"
        )
        for f in document["files"]
    }
    check(reported_files == expectation, "SPDX does not cover the staged content")
    sha1s = sorted(
        next(c["checksumValue"] for c in f["checksums"] if c["algorithm"] == "SHA1")
        for f in document["files"]
    )
    distribution = next(p for p in document["packages"] if p["SPDXID"] == "SPDXRef-Liquid")
    check(
        hashlib.sha1("".join(sha1s).encode()).hexdigest()
        == distribution["packageVerificationCode"]["packageVerificationCodeValue"],
        "SPDX package verification code",
    )
    crates = [p for p in document["packages"] if p["SPDXID"].startswith("SPDXRef-Cargo-")]
    co_built = {
        r["relatedSpdxElement"]
        for r in document["relationships"]
        if r["spdxElementId"] == "SPDXRef-Liquid" and r["relationshipType"] == "OTHER"
    }
    with zipfile.ZipFile(notices) as z:
        check(z.testzip() is None, "corrupt notice archive")
        index = json.loads(z.read("index.json"))
        patch_comparison = {}
        if "patched/gpui-comparison.json" in z.namelist():
            patch_comparison = json.loads(z.read("patched/gpui-comparison.json"))
            for name, info in provenance["patched_cargo_sources"].items():
                if name in patch_comparison:
                    check(
                        info["verified_upstream_archive_sha256"]
                        == patch_comparison[name]["archive_sha256"],
                        "GPUI upstream differs from the recorded patch comparison",
                    )
        linker = provenance.get("linker_notices_sha256", {})
        for name, checksum in linker.items():
            check(
                hashlib.sha256(z.read("embedded/linker/" + name)).hexdigest() == checksum,
                "linker notice digest mismatch",
            )
        check(
            set(index) - {"linker/" + n for n in linker}
            == {
                p["name"] + "@" + p["versionInfo"]
                for p in document["packages"]
                if p["SPDXID"] != "SPDXRef-Liquid"
            },
            "license index coverage",
        )
        xim_comparison = {}
        if "patched/xim-comparison.json" in z.namelist():
            xim_comparison = json.loads(z.read("patched/xim-comparison.json"))
            for name, info in provenance["patched_cargo_sources"].items():
                if name in xim_comparison:
                    check(
                        info["verified_upstream_archive_sha256"]
                        == xim_comparison[name]["archive_sha256"],
                        "XIM source differs from the recorded patch comparison",
                    )
        for entry in index.values():
            check(entry["files"], "no license material")
            for item in entry["files"]:
                if isinstance(item, str):
                    check(z.read(item), "empty embedded notice")
                else:
                    text = z.read("texts/" + item["sha256"] + ".txt")
                    check(
                        text and hashlib.sha256(text).hexdigest() == item["sha256"],
                        "incorrect license text",
                    )
    if require_build:
        build_file = compliance / "build.json"
        check(
            provenance.get("build_manifest_sha256") == digest(build_file),
            "missing verified build record",
        )
        build = json.loads(build_file.read_text())
        events = provenance["build_artifacts"]
        check(
            build["cargo_lock_sha256"] == provenance["lock_sha256"]
            and build["cargo_messages_sha256"] == events["cargo_jsonl_sha256"],
            "builder inputs differ",
        )
        verified = {n: v["sha256"] for n, v in events["verified_binaries"].items()}
        check(
            verified == (compiler_hashes if compiler_hashes is not None else provenance["binary_sha256"])
            and all(build["binaries_sha256"][n] == v for n, v in verified.items()),
            "binary has no matching compiler output",
        )
    schema_hash = None
    if schema:
        import jsonschema

        schema_hash = digest(schema)
        check(schema_hash == SPDX_SCHEMA_SHA256, "expected the official SPDX 2.3.1 JSON schema")
        jsonschema.validate(document, json.loads(schema.read_text()))
    return dict(
        target=provenance["target"],
        flavor=provenance["flavor"],
        compared_gpui_archives=sorted(patch_comparison),
        compared_xim_archives=sorted(xim_comparison),
        spdx_schema_sha256=schema_hash,
        cargo_packages=len(crates),
        edition_cargo_packages=len(crates) - len(co_built),
        co_built_cargo_packages=len(co_built),
        verified_registry_archives=provenance["registry_archive_checks"]["verified"],
        lock_only_archives=provenance["registry_archive_checks"]["lock_only"],
        total_spdx_packages=len(package_ids),
        sbom_files=len(file_ids),
        license_entries=len(index),
        sbom_sha256=digest(spdx),
        notices_sha256=digest(notices),
        relationships=len(document["relationships"]),
        build_record_verified=require_build,
        executable_comparison=provenance.get("build_artifacts", {}).get("executable_source"),
        binary_sha256=provenance["binary_sha256"],
    )


def evidence(path, bundle, key, report):
    # Receipts carry the evidence and the local QA public key. The binaries and
    # private key stay off-repository. zip "x" protects previous observations.
    compliance = bundle / "payload/share/liquid/compliance"
    files = {
        "manifest.json": bundle / "manifest.json",
        "manifest.sig": bundle / "manifest.sig",
        "qa-public.pem": key,
        **{f.name: f for f in compliance.iterdir() if f.is_file()},
    }
    with zipfile.ZipFile(path, "x", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, source in sorted(files.items()):
            archive.write(source, name)
        archive.writestr("qa.json", json.dumps(report, sort_keys=True, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--signed", type=Path, help="also audit this completed directory package")
    parser.add_argument(
        "--native-inventory", type=Path, help="audit a Windows/macOS Cargo binary inventory"
    )
    parser.add_argument("--bins", type=Path)
    parser.add_argument("--target")
    parser.add_argument("--flavor", choices=["desktop", "headless"])
    parser.add_argument("--key", type=Path, help="independently chosen Ed25519 public key")
    parser.add_argument(
        "--spdx-schema",
        type=Path,
        help="optional local copy of the official SPDX 2.3 JSON schema; requires jsonschema",
    )
    parser.add_argument("--require-build", action="store_true")
    parser.add_argument(
        "--assembly-commit",
        help="with --signed, verify the installer, documents and extension output against this trusted Git SHA",
    )
    parser.add_argument(
        "--receipts",
        type=Path,
        help="create a new ZIP with signed metadata, QA public key, compliance files and checks",
    )
    args = parser.parse_args()
    if args.native_inventory:
        import native_inputs

        if (
            args.signed
            or args.assembly_commit
            or args.key
            or not args.bins
            or args.target not in native_inputs.TARGETS
            or not args.flavor
        ):
            parser.error("native inventories require --bins, --target and --flavor")
        try:
            report = inspect_native(
                args.native_inventory, args.bins, args.target, args.flavor, args.spdx_schema
            )
            if args.receipts:
                with zipfile.ZipFile(args.receipts, "x", compression=zipfile.ZIP_DEFLATED) as z:
                    for file in sorted(args.native_inventory.iterdir()):
                        z.write(file, file.name)
                    z.writestr("qa.json", json.dumps(report, indent=2, sort_keys=True) + "\n")
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
            parser.exit(1, f"native inventory QA: {error}\n")
        print(json.dumps(report, indent=2, sort_keys=True))
        return
    if (
        bool(args.signed) != bool(args.key)
        or (args.require_build or args.spdx_schema or args.receipts or args.assembly_commit)
        and not args.signed
    ):
        parser.error("use --signed together with --key to audit an actual package")
    try:
        with tempfile.TemporaryDirectory(prefix="liquid-signature-qa-") as temp:
            report = dict(
                tested_at_utc=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                python=sys.version.split()[0],
                openssl=signed.openssl(["version"], capture=True).decode().strip(),
                signature_checks=signature_tests(Path(temp)),
            )
        if args.signed:
            report["bundle"] = inspect_package(
                args.signed, args.key, args.spdx_schema, args.require_build, args.assembly_commit
            )
            if args.receipts:
                evidence(args.receipts, args.signed, args.key, report)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        parser.exit(1, f"supply QA: {error}\n")
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
