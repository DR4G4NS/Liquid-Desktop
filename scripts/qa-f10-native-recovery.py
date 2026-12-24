#!/usr/bin/env python3
"""Exercise a native CLI/daemon pair with a private loopback origin and disposable profile."""

import argparse
import hashlib
import json
import os
import platform
import re
import subprocess
import tempfile
import threading
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

BLOCK = bytes(range(256)) * 256
LENGTH = len(BLOCK) * 64 + 13
ETAG = '"native-fixture-v1"'
SHA256 = hashlib.sha256(BLOCK * 64 + BLOCK[:13]).hexdigest()


class Asset(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        if self.path != "/asset":
            self.send_error(404)
            return
        offset = 0
        interval = self.headers.get("Range")
        if interval:
            match = re.fullmatch(r"bytes=(\d+)-", interval)
            if (
                not match
                or int(match[1]) >= LENGTH
                or self.headers.get("If-Range") != ETAG
            ):
                self.send_error(416)
                return
            offset = int(match[1])
        # Hold only the first full response. A slower CLI, for example under
        # emulation, must still be able to request pause before EOF.
        hold_for_pause = not interval and not self.server.requests
        self.server.requests.append((offset, self.headers.get("If-Range")))
        self.send_response(206 if interval else 200)
        self.send_header("ETag", ETAG)
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(LENGTH - offset))
        if interval:
            self.send_header("Content-Range", f"bytes {offset}-{LENGTH - 1}/{LENGTH}")
        self.end_headers()
        try:
            while offset < LENGTH:
                size = min(len(BLOCK) - offset % len(BLOCK), LENGTH - offset)
                self.wfile.write(BLOCK[offset % len(BLOCK) :][:size])
                offset += size
                if hold_for_pause and offset == 16 * len(BLOCK):
                    if not self.server.paused.wait(timeout=45):
                        return
                time.sleep(0.035)
        except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError):
            pass


def digest(path):
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def exercise(cli, root, server, *, after_shutdown=None, state_timeout=20):
    """Keep native deadlines by default. Report a larger budget on emulated CPUs."""
    daemon = cli.with_name("liquidd" + cli.suffix)
    profile = "native-" + uuid.uuid4().hex[:12]
    env = dict(
        os.environ,
        LIQUID_DATA_DIR=str(root / "data"),
        NO_PROXY="127.0.0.1",
        no_proxy="127.0.0.1",
    )
    common = [str(cli), "--profile", profile, "--json"]
    target = root / "Téléchargement-日本語.bin"
    url = f"http://127.0.0.1:{server.server_port}/asset"

    def call(*args, success=0):
        # Wine may retain the parent's Unix pipe when the CLI starts a daemon.
        # Wait for the client process itself and read its completed JSON reply.
        with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
            result = subprocess.run(
                [*common, *args], env=env, stdout=stdout, stderr=stderr, timeout=state_timeout + 10
            )
            stdout.seek(0)
            if result.returncode != success:
                stderr.seek(0)
                detail = stderr.read(500) or stdout.read(500)
                raise ValueError(f"{args[0]} exited {result.returncode}: {detail!r}")
            return json.load(stdout)

    def state_until(job, accepted):
        deadline = time.monotonic() + state_timeout
        while time.monotonic() < deadline:
            record = call("inspect", job)["reply"]["data"]
            if accepted(record):
                return record
            if record["state"] in ("failed", "cancelled", "completed"):
                raise ValueError(f"unexpected terminal state {record['state']}")
            time.sleep(0.06)
        raise TimeoutError(f"profile did not reach the expected state for {job}")

    hashes = {path.name: digest(path) for path in (cli, daemon)}
    original = subprocess.Popen(
        [str(daemon), "--profile", profile],
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    try:
        # The profile database is created only after this daemon owns its exclusive lock.
        database = Path(env["LIQUID_DATA_DIR"]) / "profiles" / profile / "state.sqlite"
        # Cold migrations can take longer than the CLI's autostart grace
        # period on an emulated CPU. Wait for the supervised Unix listener.
        socket = database.with_name("control.sock")
        deadline = time.monotonic() + max(15, state_timeout)
        while not database.is_file() or (os.name == "posix" and not socket.is_socket()):
            if original.poll() is not None or time.monotonic() >= deadline:
                raise RuntimeError(
                    "the original daemon did not initialize its private profile"
                )
            time.sleep(0.05)
        args = [
            "add",
            url,
            "--output",
            str(target),
            "--sha256",
            SHA256,
            "--mode",
            "sequential",
        ]
        receipt = call(*args, "--hold")
        job = receipt["reply"]["data"]["id"]
        call("start", job)
        state_until(job, lambda row: row["received"] >= len(BLOCK))
        call("pause", job)
        paused = state_until(job, lambda row: row["state"] == "paused")
        prefix = paused["durable_bytes"]
        if target.exists() or not 0 < prefix < LENGTH:
            raise ValueError(
                f"unexpected pause: published={target.exists()}, durable={prefix}, total={LENGTH}"
            )
        server.paused.set()
        call("daemon-stop")
        if original.wait(timeout=15) != 0:
            raise RuntimeError("the supervised daemon did not exit cleanly")
        if after_shutdown is not None:
            after_shutdown(profile)
        reopened = call("inspect", job)
        restored = reopened["reply"]["data"]
        if (
            restored["id"] != job
            or restored["state"] != "paused"
            or restored["durable_bytes"] != prefix
        ):
            raise ValueError("restart lost a paused checkpoint")
        call("resume", job)
        complete = state_until(job, lambda row: row["state"] == "completed")
        if (
            target.stat().st_size != LENGTH
            or digest(target) != SHA256
            or complete["verification"] != "matched"
            or (prefix, ETAG) not in server.requests
        ):
            raise ValueError(
                "final reference, output length or conditional resume did not match"
            )
        invalid = root / "wrong-reference.bin"
        rejected = call(
            "add",
            url,
            "--output",
            str(invalid),
            "--mode",
            "sequential",
            "--sha256",
            "0" * 64,
            "--wait",
            "--timeout",
            str(state_timeout),
            success=1,
        )
        failure = rejected["reply"]["data"]
        reason = (failure.get("problem") or {}).get("code")
        if invalid.exists() or failure["state"] != "failed" or reason != "checksum_mismatch":
            raise ValueError(f"expected checksum rejection without publication, got {reason}")
        return {
            "system": platform.platform(),
            "machine": platform.machine(),
            "binaries_sha256": hashes,
            "schema_version": receipt["schema_version"],
            "restored_schema_version": reopened["schema_version"],
            "original_daemon_exit": original.returncode,
            "checkpoint": prefix,
            "bytes": LENGTH,
            "sha256": SHA256,
            "verification": complete["verification"],
            "requests": server.requests,
            "rejected_bad_reference": True,
            "failure_code": reason,
            "state_timeout_seconds": state_timeout,
        }
    finally:
        server.paused.set()
        try:
            subprocess.run(
                [*common, "daemon-stop"], env=env, capture_output=True, timeout=20
            )
        finally:
            if original.poll() is None:
                original.terminate()
                original.wait(timeout=10)
            original.stderr.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument(
        "--state-timeout", type=int, default=20,
        help="Seconds per state or wait (20 by default, up to 240 for CPU emulation)",
    )
    args = parser.parse_args()
    if not 1 <= args.state_timeout <= 240:
        parser.error("--state-timeout must be between 1 and 240 seconds")
    with tempfile.TemporaryDirectory(prefix="lqnat-") as temp:
        with ThreadingHTTPServer(("127.0.0.1", 0), Asset) as origin:
            origin.requests = []
            origin.paused = threading.Event()
            runner = threading.Thread(target=origin.serve_forever)
            runner.start()
            try:
                outcome = exercise(
                    args.cli.resolve(strict=True), Path(temp), origin,
                    state_timeout=args.state_timeout,
                )
            finally:
                origin.shutdown()
                runner.join()
    args.report.write_text(json.dumps(outcome, indent=2) + "\n", encoding="utf-8")
