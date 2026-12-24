#!/usr/bin/env python3
"""Check the ten presentation catalogs against a single unchanged daemon record."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
CATALOGS = ROOT / "crates/liquid-i18n/locales"
LANGUAGES = ["es", "en", "pt-BR", "fr", "de", "it", "ja", "ko", "zh-Hans", "ar"]
LONG_OPTION = re.compile(r"(?<![a-z0-9-])--[a-z][a-z0-9]*(?:-[a-z0-9]+)*")


def messages(directory, domain=None):
    catalog = {}
    for ftl in sorted(directory.glob("*.ftl")):
        if domain is not None and ftl.stem != domain:
            continue
        # Fluent's parser, selector and variable contracts are tested in liquid-i18n.
        for match in re.finditer(
            r"^([\w-]+) = ?(.*(?:\n(?:[ \t]+[^\n]+|\}[^\n]*))*)",
            ftl.read_text(),
            re.MULTILINE,
        ):
            key, pattern = match.groups()
            if key in catalog:
                raise ValueError(f"duplicate {key} in {directory.name}")
            catalog[key] = pattern.strip()
    return catalog


def canonical_domains():
    return sorted(path.stem for path in (CATALOGS / "en").glob("*.ftl"))


def coverage():
    catalogs = {tag: messages(CATALOGS / tag) for tag in LANGUAGES}
    domains = {}
    for domain in canonical_domains():
        keys = messages(CATALOGS / "en", domain).keys()
        domains[domain] = {
            "canonical_ids": len(keys),
            "direct_ids": {
                tag: len(keys & catalog.keys()) for tag, catalog in catalogs.items()
            },
        }
    return domains


def selectors(pattern):
    # The data is trusted, parse-checked Fluent from the embedded canonical catalog.
    # Balance nested placeables, so a number or variable within a variant cannot
    # end the outer selector. Keep the full FTL as the authoritative work item.
    result = []
    for match in re.finditer(r"\{\s*\$([\w-]+)\s*->", pattern):
        start = match.end()
        depth = 1
        for offset, char in enumerate(pattern[start:], start):
            if char == "{":
                depth += 1
            elif char == "}":
                depth -= 1
            if not depth:
                break
        else:
            raise ValueError("unclosed select expression")
        branches = re.findall(
            r"^\s*(\*?)\[([-\w.]+)\]", pattern[start:offset], re.MULTILINE
        )
        if not branches or sum(bool(star) for star, _ in branches) != 1:
            raise ValueError("invalid canonical variants")
        result.append(
            {
                "variable": match.group(1),
                "variants": [label for _, label in branches],
                "default_variant": next(label for star, label in branches if star),
            }
        )
    return result


def review_rows(tag, domain=None, include_direct=False):
    direct = messages(CATALOGS / tag)
    spanish = messages(CATALOGS / "es")
    for name in [domain] if domain else canonical_domains():
        for key, pattern in messages(CATALOGS / "en", name).items():
            if include_direct or key not in direct:
                yield {
                    "locale": tag,
                    "domain": name,
                    "key": key,
                    "variables": sorted(set(re.findall(r"\$([\w-]+)", pattern))),
                    "command_options": sorted(set(LONG_OPTION.findall(pattern))),
                    "selectors": selectors(pattern),
                    "english_ftl": pattern,
                    "spanish_ftl": spanish[key],
                    "direct_ftl": direct.get(key),
                    "direct_selectors": selectors(direct[key]) if key in direct else [],
                }


def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def check(binaries):
    canonical = messages(CATALOGS / "en")
    report = {"canonical_messages": len(canonical), "languages": {}}
    suffix = ".exe" if os.name == "nt" else ""
    cli = binaries / ("liquid" + suffix)
    service = binaries / ("liquidd" + suffix)
    report["binary_sha256"] = {path.name: sha(path) for path in (cli, service)}
    with tempfile.TemporaryDirectory(prefix="liquid-f10-locales-") as tmp:
        # Use the final directory name for both clients. Windows often passes a
        # short TEMP alias, which the daemon expands when saving a job.
        private = Path(tmp).resolve(strict=True)
        runtime = private / "run"
        runtime.mkdir(mode=0o700)
        env = dict(
            os.environ,
            LIQUID_DATA_DIR=str(private / "data"),
            HOME=str(private),
            XDG_RUNTIME_DIR=str(runtime),
            NO_COLOR="1",
        )
        profile = ["--profile", "locale-qa"]

        def run(*args, lang="en"):
            return subprocess.check_output(
                [cli, *profile, "--lang", lang, *args], env=env, timeout=8
            )

        def invalid_form(tag, machine=False):
            args = ["--json"] if machine else []
            result = subprocess.run(
                [
                    cli,
                    *profile,
                    "--lang",
                    tag,
                    *args,
                    "providers",
                    "unlock-vault",
                    "--passphrase-stdin",
                ],
                env=env,
                input=b"fixture",
                capture_output=True,
                timeout=8,
            )
            assert result.returncode == 2
            assert b"fixture" not in result.stdout + result.stderr
            return result.stdout if machine else result.stderr

        daemon = subprocess.Popen(
            [service, *profile],
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            deadline = time.monotonic() + 10
            # Named pipes on Windows do not create a Unix socket. The service
            # acquires the profile lock before opening its private database.
            probe = "state.sqlite" if os.name == "nt" else "control.sock"
            while not (private / "data/profiles/locale-qa" / probe).exists():
                if daemon.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError("test daemon did not start")
                time.sleep(0.05)
            destination = private / "日本-한글-العربية-e\u0301-𠮷.bin"
            digest = hashlib.sha256(b"locale-fixture").hexdigest()
            origin = "http://127.0.0.1:1/%E6%97%A5%E6%9C%AC"
            added = json.loads(
                run(
                    "--json",
                    "add",
                    origin,
                    "--hold",
                    "--output",
                    str(destination),
                    "--sha256",
                    digest,
                )
            )["reply"]
            assert added["kind"] == "job", added["kind"]
            job = added["data"]
            uid = job["id"]
            baseline = run("--json", "inspect", uid)
            reply = json.loads(baseline)["reply"]
            assert reply["kind"] == "job"
            record = reply["data"]
            assert record["id"] == uid
            stored = Path(record["destination"])
            # Resolve the existing directory only. The held job must preserve
            # every code point of the requested filename and publish no file.
            assert stored.parent.samefile(private)
            assert stored.name == destination.name, (stored.name, destination.name)
            assert (
                record["expected_sha256"] == digest
                and record["source"] == "http://127.0.0.1:1"
            )
            invalid_receipt = invalid_form("en", machine=True)
            assert json.loads(invalid_receipt)["error"] == "invalid_input"
            for lang in LANGUAGES:
                direct = messages(CATALOGS / lang)
                if direct.keys() - canonical.keys():
                    raise ValueError(f"unexpected keys in {lang}")
                for key, pattern in direct.items():
                    assert set(LONG_OPTION.findall(canonical[key])) == set(
                        LONG_OPTION.findall(pattern)
                    ), (lang, key)
                help_text = run("add", "--help", lang=lang).decode()
                output = run("inspect", uid, lang=lang).decode()
                assert direct["cli-shell-usage"] in help_text, lang
                assert direct["downloads-state-held"] in output, lang
                assert (
                    uid in output and digest in output
                    and (str(destination) in output or str(stored) in output)
                ), lang
                assert run("--json", "inspect", uid, lang=lang) == baseline, lang
                assert (
                    direct["tools-input-passphrase"] in invalid_form(lang).decode()
                ), lang
                assert invalid_form(lang, machine=True) == invalid_receipt, lang
                report["languages"][lang] = {
                    "direct_catalog_ids": len(direct),
                    "direct_patterns_identical_to_english": sum(
                        value == canonical[key] for key, value in direct.items()
                    ),
                    "fallback_english_ids": len(canonical.keys() - direct.keys()),
                    "localized_help_and_state": True,
                    "unchanged_json_inspect_bytes": True,
                    "unchanged_uuid_path_sha256": True,
                    "localized_form_error_preserves_machine_receipt": True,
                    "canonical_long_options_match": True,
                }
            assert not destination.exists()
        finally:
            try:
                if daemon.poll() is None:
                    run("daemon-stop")
                    daemon.wait(timeout=8)
            finally:
                if daemon.poll() is None:
                    daemon.kill()
                    daemon.wait(timeout=5)
    return report


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin-dir", type=Path, default=ROOT / "target/debug")
    p.add_argument("--report", type=Path)
    p.add_argument("--missing", choices=LANGUAGES, help="list exact IDs using fallback")
    p.add_argument(
        "--coverage",
        action="store_true",
        help="compute direct ID counts by domain and language",
    )
    p.add_argument(
        "--review",
        choices=LANGUAGES,
        help="export missing messages as reviewable JSONL",
    )
    p.add_argument(
        "--domain",
        choices=canonical_domains(),
        help="restrict the review to one domain",
    )
    p.add_argument(
        "--include-direct",
        action="store_true",
        help="include the existing translation and its selectors in the review",
    )
    args = p.parse_args()
    if (args.domain or args.include_direct) and not args.review:
        p.error("--domain and --include-direct require --review")
    if sum((args.coverage, bool(args.review), bool(args.missing))) > 1:
        p.error("choose one reporting mode")
    if args.review:
        for row in review_rows(args.review, args.domain, args.include_direct):
            print(json.dumps(row, ensure_ascii=False))
        return
    if args.missing:
        for key in sorted(
            messages(CATALOGS / "en").keys() - messages(CATALOGS / args.missing).keys()
        ):
            print(key)
        return
    report = (
        json.dumps(
            coverage() if args.coverage else check(args.bin_dir.resolve()),
            ensure_ascii=False,
            indent=2,
        )
        + "\n"
    )
    if args.report:
        with args.report.open("x", encoding="utf-8", newline="\n") as out:
            out.write(report)
    else:
        print(report, end="")


if __name__ == "__main__":
    main()
