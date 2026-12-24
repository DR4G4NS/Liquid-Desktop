"""One read-only loopback source for a private tui-smoke.mjs run."""
import hashlib
import json
import logging
import os
from pathlib import Path
import runpy
import secrets
import sys
import threading


def serve(endpoint, payload):
    # A closed parent pipe stops the source too. No orphaned test services.
    stopped = threading.Event()

    def stop_on_input():
        try:
            os.read(0, 1)
        finally:
            stopped.set()

    threading.Thread(target=stop_on_input, daemon=True).start()
    print(json.dumps({"endpoint": endpoint, "bytes": len(payload),
                      "sha256": hashlib.sha256(payload).hexdigest()}), flush=True)
    if not stopped.wait(90):
        raise TimeoutError("TUI protocol fixture deadline exceeded")


def main(protocol):
    logging.disable(logging.INFO)
    root = Path(os.environ["LIQUID_DATA_DIR"]).resolve(strict=True) / "origin"
    root.mkdir()
    if protocol == "ftp":
        ftp = runpy.run_path(str(Path(__file__).with_name("qa-f9-file-transfers.py")))["ftp"]
        payload = hashlib.shake_256(b"Liquid F9A.4 deterministic fixture").digest(4 << 20)
        (root / "payload").write_bytes(payload)
        events = []
        with ftp(root, secrets.token_urlsafe(32), events, "", {}) as url:
            serve(url.removeprefix("ftp://"), payload)
        if ("login", "anonymous") not in events or ("retr", False) not in events:
            raise ValueError("No anonymous FTP retrieval")
    elif protocol == "torrent":
        swarm = runpy.run_path(str(Path(__file__).with_name("qa-torrents.py")))["Swarm"](
            root, "hybrid", False, 4, None)
        host, port = swarm.peer
        if host != "127.0.0.1" or list(swarm.ti.trackers()):
            raise ValueError("Expected only a manual loopback peer")
        serve(f"{host}:{port}", (swarm.seed_root / "collection" / "keep.bin").read_bytes())
        if swarm.upload() <= 0:
            raise ValueError("No payload uploaded by reference swarm")
    else:
        raise ValueError("Expected ftp or torrent")


if __name__ == "__main__":
    main(sys.argv[1])
