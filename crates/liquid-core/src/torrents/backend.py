"""Isolated libtorrent worker. stdin carries one bounded private command and stays open
as a liveness pipe. stdout carries one terminal receipt. Payload stays in libtorrent."""
import hashlib
import ipaddress
import json
import os
import select
import sys
import time
from pathlib import Path
from urllib.parse import urlsplit

MAX_META = 2 << 20
MAX_FILES = 256
MAX_TOTAL = 8 << 30


class Refused(Exception):
    pass


def require(condition, code):
    if not condition:
        raise Refused(code)


def atomic(name, data):
    tmp = Path(name + ".pending")
    tmp.unlink(missing_ok=True)
    with tmp.open("xb") as handle:
        handle.write(data)
        handle.flush()
        os.fsync(handle.fileno())
    for attempt in range(7):
        try:
            os.replace(tmp, name)
            break
        except PermissionError as exc:
            # MoveFileEx can lose a race with the daemon's progress reader
            # on NTFS. Keep the flushed source and the previous receipt intact.
            if os.name != "nt" or exc.winerror not in (5, 32, 33) or attempt == 6:
                raise
            time.sleep(.005 * (1 << attempt))
    if os.name == "nt":
        # The file was flushed before replacement. Windows has no matching
        # directory fsync and recovery always verifies pieces again.
        return
    fd = os.open(".", os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def bounded(path, maximum):
    with open(path, "rb") as f:
        data = f.read(maximum + 1)
    require(len(data) <= maximum, "torrent_limit")
    return data


def safe_name(raw):
    value = raw.decode("utf-8")
    require(value not in ("", ".", "..") and len(raw) <= 255 and
            not any(ord(c) < 32 or c in '/\\:\x7f' for c in value), "torrent_path")
    if os.name == "nt":
        stem = value.split(".")[0].upper()
        require(not value.endswith((" ", ".")) and not any(c in '*?"<>|' for c in value)
                and stem not in ("CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$")
                and not (stem[:3] in ("COM", "LPT") and len(stem) == 4
                         and stem[3] in "0123456789¹²³"), "torrent_path")
    return value


def inspect(raw):
    require(0 < len(raw) <= MAX_META, "torrent_limit")
    data = lt.bdecode(raw)
    info = data[b"info"]
    safe_name(info[b"name"])
    for f in info.get(b"files", []):
        for part in f[b"path"]:
            safe_name(part)
        require(b"symlink path" not in f and b"l" not in f.get(b"attr", b""), "torrent_path")
    def tree(node, depth):
        require(depth <= 32 and isinstance(node, dict), "torrent_path")
        for key, sub in node.items():
            if key:
                safe_name(key)
                tree(sub, depth + 1)
            else:
                require(b"symlink path" not in sub and b"l" not in sub.get(b"attr", b""), "torrent_path")
    tree(info.get(b"file tree", {}), 0)
    ti = lt.torrent_info(raw)
    require(not ti.web_seeds() and not ti.is_i2p() and not ti.ssl_cert(), "torrent_transport")
    require(ti.num_files() <= MAX_FILES and ti.total_size() <= MAX_TOTAL and
            ti.num_pieces() <= 131072 and ti.piece_length() <= 16 << 20, "torrent_limit")
    store = ti.files()
    files, names = [], set()
    for index in range(store.num_files()):
        flags = store.file_flags(index)
        require(not flags & store.flag_symlink, "torrent_path")
        if flags & store.flag_pad_file:
            continue
        path = store.file_path(index)
        if os.name == "nt":
            path = path.replace("\\", "/")
        require(len(path.encode()) <= 1024 and len(path.split("/")) <= 33, "torrent_path")
        for part in path.split("/"):
            safe_name(part.encode())
        key = path.casefold() if os.name == "nt" else path
        require(key not in names, "torrent_path")
        names.add(key)
        files.append(dict(index=index, path=path, bytes=store.file_size(index)))
    require(files and sum(len(f["path"].encode()) for f in files) <= 32768, "torrent_limit")
    require(all(not any("/".join(p.split("/")[:i]) in names
                        for i in range(1, len(p.split("/")))) for p in names), "torrent_path")
    trackers = [t.url for t in ti.trackers()]
    validate_trackers(trackers)
    hashes = ti.info_hashes()
    return ti, dict(v1=str(hashes.v1) if hashes.has_v1() else None,
                    v2=str(hashes.v2) if hashes.has_v2() else None,
                    snapshot=hashlib.sha256(raw).hexdigest(), private=bool(ti.priv()),
                    trackers=len(trackers), files=files)


def validate_trackers(trackers):
    require(len(trackers) <= 16, "torrent_limit")
    for text in trackers:
        url = urlsplit(text)
        require(len(text) <= 2048 and url.scheme in ("http", "https", "udp") and
                url.hostname and not url.username and not url.password, "torrent_tracker")


def session(down, up, peers, *, seeding=False):
    # Supplying the settings to the constructor prevents even a transient
    # default DHT bootstrap or listener on an external interface.
    cfg = dict(enable_dht=False, enable_lsd=False, enable_upnp=False, enable_natpmp=False,
               dht_bootstrap_nodes="", listen_interfaces="127.0.0.1:0,[::1]:0",
               listen_system_port_fallback=False, enable_incoming_utp=False, enable_outgoing_utp=False,
               active_limit=1, active_downloads=1, active_seeds=1, connections_limit=peers,
               max_peerlist_size=128, max_paused_peerlist_size=16, max_metadata_size=MAX_META,
               max_concurrent_http_announces=2, tracker_maximum_response_length=32768,
               validate_https_trackers=True, stop_tracker_timeout=1, max_retry_port_bind=0,
               allow_multiple_connections_per_ip=False, ignore_limits_on_local_network=False,
               download_rate_limit=down, upload_rate_limit=up, rate_limit_ip_overhead=True,
               alert_queue_size=256, alert_mask=int(lt.alert.category_t.error_notification |
                   lt.alert.category_t.status_notification | lt.alert.category_t.storage_notification))
    if seeding:
        # Distribute bandwidth in smaller increments near the ratio threshold.
        cfg["tick_interval"] = 100
    ses = lt.session(cfg)
    # Explicitly assign the global class to both public and loopback peers.
    # libtorrent's stock LAN class bypasses the configured global byte buckets.
    filt = lt.ip_filter()
    mask = 1 << ses.global_peer_class_id
    filt.add_rule("0.0.0.0", "255.255.255.255", mask)
    filt.add_rule("::", "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", mask)
    ses.set_peer_class_filter(filt)
    return ses


def stopping():
    if os.name == "nt":
        return pipe_closed.is_set()
    rd, _, _ = select.select([sys.stdin], [], [], 0)
    return bool(rd)  # EOF or an explicit pause signal.


def params_policy(atp):
    atp.flags &= ~(lt.torrent_flags.auto_managed | lt.torrent_flags.paused |
                   lt.torrent_flags.seed_mode | lt.torrent_flags.no_verify_files |
                   lt.torrent_flags.upload_mode)
    atp.flags |= (lt.torrent_flags.disable_dht | lt.torrent_flags.disable_pex |
                  lt.torrent_flags.disable_lsd | lt.torrent_flags.override_web_seeds)
    atp.url_seeds = []
    atp.http_seeds = []
    atp.peers = []
    atp.banned_peers = []
    atp.save_path = str(Path("payload").resolve())


def safe_payload():
    def ordinary(path):
        return not path.is_symlink() and (os.name != "nt" or not path.is_junction())
    require(ordinary(Path("payload")) and Path("payload").is_dir(), "torrent_stage_changed")
    for parent, dirs, files in os.walk("payload", followlinks=False):
        for name in dirs + files:
            path = Path(parent, name)
            require(ordinary(path) and
                    (path.is_dir() or (path.is_file() and path.stat().st_nlink == 1)),
                    "torrent_stage_changed")


def resolve(job):
    if Path("source.torrent").exists():
        raw = bounded("source.torrent", MAX_META)
    else:
        atp = lt.parse_magnet_uri(job["source"])
        require(not atp.url_seeds and not atp.http_seeds and not atp.peers, "torrent_transport")
        validate_trackers(atp.trackers)
        require(atp.trackers, "torrent_tracker_required")
        params_policy(atp)
        atp.flags |= lt.torrent_flags.upload_mode | lt.torrent_flags.default_dont_download
        ses = session(job["down"], job["up"], 8)
        handle = ses.add_torrent(atp)
        deadline = time.monotonic() + 40
        while not handle.status().has_metadata:
            require(not stopping(), "torrent_paused")
            require(time.monotonic() < deadline, "torrent_metadata_timeout")
            time.sleep(.1)
        handle.pause()
        # BEP 9 gives the exact BEP 3/52 info dictionary, without v2
        # piece layers. Keep its bytes; libtorrent verifies requested v2
        # merkle proofs against the authenticated roots during transfer.
        info = bytes(handle.torrent_file().metadata())
        require(len(info) <= MAX_META, "torrent_limit")
        trusted = lt.bdecode(info)
        require(lt.bencode(trusted) == info, "torrent_metadata")
        raw = lt.bencode({b"info": trusted, b"announce-list":
                          [[url.encode()] for url in atp.trackers]})
        require(lt.torrent_info(raw).info_hashes() == handle.info_hashes(),
                "torrent_metadata_changed")
    _, meta = inspect(raw)
    atomic("meta.torrent", raw)
    return dict(metadata=meta)


def checkpoint(handle, ses):
    handle.save_resume_data(lt.save_resume_flags_t.flush_disk_cache)
    deadline = time.monotonic() + 4
    while time.monotonic() < deadline:
        for alert in ses.pop_alerts():
            if isinstance(alert, lt.save_resume_data_alert):
                encoded = bytes(lt.write_resume_data_buf(alert.params))
                require(len(encoded) <= 4 << 20, "torrent_limit")
                atomic("resume.bin", encoded)
                return alert.params.total_uploaded
            if isinstance(alert, lt.save_resume_data_failed_alert):
                raise Refused("torrent_checkpoint")
        time.sleep(.04)
    raise Refused("torrent_checkpoint")


def recheck_info(raw, ti, resume):
    # Fastresume records sparse Merkle proofs for a BEP 9 magnet. In the
    # Windows 2.1 binding, reusing its piece bitmap while forcing a recheck
    # sometimes lost verified pieces. Rebuild only the authenticated layers.
    # Never adopt names, trackers, flags or priorities from this reconstruction.
    source = lt.bdecode(raw)
    if not ti.info_hashes().has_v2() or b"piece layers" in source:
        return ti
    resume.ti = ti
    layers = lt.write_torrent_file(resume, lt.write_flags.allow_missing_piece_layer).get(
        b"piece layers", {})
    if not layers:
        return ti
    require(len(layers) <= MAX_FILES and sum(map(len, layers.values())) <= 4 << 20,
            "torrent_limit")
    source[b"piece layers"] = layers
    verified = lt.torrent_info(lt.bencode(source))
    require(verified.info_hashes() == ti.info_hashes(), "torrent_metadata_changed")
    return verified


def seed_rate(limit, remaining):
    # Slow down only for the last two seconds' worth of quota. Even then the
    # configured rate and the daemon's share are upper bounds, never floors.
    return min(limit, max(16 << 10, remaining // 2))


def transfer(job):
    raw = bounded("meta.torrent", MAX_META)
    ti, meta = inspect(raw)
    s = job["selection"]
    require(s["snapshot"] == meta["snapshot"], "torrent_metadata_changed")
    files = {f["index"]: f for f in meta["files"]}
    ids = set(s["files"])
    require(ids and ids <= files.keys(), "torrent_selection")
    require(not (meta["private"] and s["peers"]), "torrent_private_peer")
    require(not meta["private"] or meta["trackers"], "torrent_tracker_required")
    safe_payload()
    # total_payload_upload resets when libtorrent pauses. Carry the settled
    # total across workers, but compare only this session to the remaining cap.
    seed_base = job.get("seed_base", 0)
    mode = job["mode"]
    rate = job["up"]
    if mode == "seed":
        require(job["upload_left"] > 0 and seed_base >= 0, "torrent_limit")
        seconds = job["seed_until"] - time.time()
        if not 0 < seconds <= s["seed_seconds"]:
            return dict(finished=True, uploaded=0)
        stop_at = time.monotonic() + seconds
        rate = seed_rate(rate, job["upload_left"])
    atp = lt.add_torrent_params()
    if Path("resume.bin").exists():
        resume = lt.read_resume_data(bounded("resume.bin", 4 << 20))
        require(resume.info_hashes == ti.info_hashes(), "torrent_metadata_changed")
        require(not resume.renamed_files, "torrent_stage_changed")
        if os.name == "nt" and job["mode"] in ("check", "seed"):
            # The job owns the selected files. Read the bytes again from
            # scratch before seeding or accepting an offline audit.
            ti = recheck_info(raw, ti, resume)
        else:
            atp = resume
    params_policy(atp)
    atp.ti = ti
    # A resume file must never expand previously authorized tracker scope.
    atp.trackers = [t.url for t in ti.trackers()]
    atp.tracker_tiers = [t.tier for t in ti.trackers()]
    if job["mode"] == "check":
        atp.trackers = []
        atp.tracker_tiers = []
    if job["mode"] in ("check", "seed"):
        atp.flags |= lt.torrent_flags.upload_mode
    atp.flags |= lt.torrent_flags.override_trackers
    atp.file_priorities = [4 if i in ids else 0 for i in range(ti.num_files())]
    atp.max_connections = s["max_peers"]
    if mode == "seed":
        # The catalog, not a stale resume file, authorizes the remaining bytes.
        atp.total_uploaded = seed_base
        atp.upload_limit = rate
    ses = session(job["down"], job["up"], s["max_peers"], seeding=mode == "seed")
    if os.name == "nt":
        # 2.1 can announce before force_recheck disconnects the session. Queue
        # checking while paused so the first announce belongs to the new run.
        atp.flags |= lt.torrent_flags.paused
    handle = ses.add_torrent(atp)
    handle.force_recheck()
    if os.name == "nt":
        handle.resume()
    wanted = sum(files[i]["bytes"] for i in ids)
    # Offline audit must never announce/repair missing bytes using a peer.
    checked = False
    last_checkpoint = last_progress = last_connect = 0
    started = time.monotonic()
    last_advance = started
    previous = None
    while True:
        for a in ses.pop_alerts():
            if isinstance(a, lt.torrent_checked_alert):
                checked = True
            if isinstance(a, (lt.file_error_alert, lt.torrent_error_alert)):
                raise Refused("torrent_storage")
        st = handle.status()
        # total_wanted_done counts whole pieces, including bytes of an
        # unselected neighbour in v1. User progress and publication are
        # measured in the reviewed files after hash verification.
        verified = handle.file_progress(lt.file_progress_flags_t.piece_granularity)
        received = sum(verified[i] for i in ids)
        now = time.monotonic()
        settled = checked and st.state in (lt.torrent_status.downloading,
                                           lt.torrent_status.finished, lt.torrent_status.seeding)
        if settled and mode == "check":
            handle.pause()
            checkpoint(handle, ses)
            require(st.is_finished and received == wanted, "torrent_recheck_failed")
            return dict(finished=True)
        if settled and mode == "seed" and not st.is_finished:
            raise Refused("torrent_recheck_failed")
        if mode != "check" and checked and s["peers"] and now-last_connect >= 4:
            for peer in s["peers"]:
                host, port = peer.rsplit(":", 1)
                handle.connect_peer((str(ipaddress.ip_address(host.strip("[]"))), int(port)))
            last_connect = now
        ending = False
        delay = .1
        if mode == "seed":
            left = job["upload_left"] - st.total_payload_upload
            ending = now >= stop_at or time.time() >= job["seed_until"] or left <= 0
            if not ending and (left <= 2 * job["up"] or stop_at - now <= 1):
                delay = .025
                # Avoid enqueuing a rate change for every poll or small packet.
                reduced = seed_rate(job["up"], left)
                if reduced * 5 <= rate * 4:
                    handle.set_upload_limit(reduced)
                    rate = reduced
        progress = dict(received=received, wanted=wanted,
                        uploaded=seed_base + st.total_payload_upload, peers=st.num_peers,
                        files=[[i, verified[i]] for i in files],
                        download_limit_bps=job["down"], upload_limit_bps=rate,
                        pieces=st.num_pieces, stage="checking" if not checked else mode)
        if ending or stopping():
            handle.pause()
            saved_upload = checkpoint(handle, ses)
            if mode == "seed":
                # Include any payload flushed between status() and pause().
                progress["uploaded"] = max(progress["uploaded"], saved_upload)
            atomic("progress.json", json.dumps(progress).encode())
            return dict(finished=ending, stopped=not ending,
                        uploaded=progress["uploaded"] - seed_base)
        if now-last_progress >= .4:
            atomic("progress.json", json.dumps(progress).encode())
            last_progress = now
        if settled and mode == "download" and st.is_finished and received == wanted:
            handle.pause()
            checkpoint(handle, ses)
            atomic("progress.json", json.dumps(progress).encode())
            return dict(finished=True)
        if previous != received:
            previous = received
            last_advance = now
        require(now-last_advance < 180 or mode == "seed", "torrent_no_progress")
        if checked and mode == "download" and now-last_checkpoint >= 10:
            checkpoint(handle, ses)
            last_checkpoint = now
        time.sleep(delay)


def main():
    global lt, pipe_closed
    if os.name == "nt":
        import importlib.util
        import threading
        require(sys.version_info[:2] == (3, 12), "torrent_backend_version")
        binding = Path(sys.argv[1]).resolve(strict=True)
        spec = importlib.util.spec_from_file_location("libtorrent", binding)
        lt = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(lt)
        require(lt.version.split(".")[:3] == ["2", "1", "3"] and
                Path(lt.__file__).resolve(strict=True) == binding, "torrent_backend_version")
    else:
        # Only the distro binding directory is added. No user-site, .pth
        # startup or PYTHONPATH under -I -S.
        sys.path.append("/usr/lib/python3/dist-packages")
        import libtorrent as lt
        require(lt.version.split(".")[:3] == ["2", "0", "11"], "torrent_backend_version")
    line = sys.stdin.buffer.readline(32769)
    require(len(line) <= 32768 and line.endswith(b"\n"), "torrent_limit")
    job = json.loads(line)
    mode = job["mode"]
    if mode == "probe":
        binding = Path(lt.__file__).resolve(strict=True)
        if os.name != "nt":
            require(binding.parent == Path("/usr/lib/python3/dist-packages"), "torrent_backend_version")
        with binding.open("rb") as f:
            digest = hashlib.file_digest(f, "sha256").hexdigest()
        return dict(version=lt.version, binding=str(binding), binding_sha256=digest)
    if os.name == "nt":
        # Winsock select cannot poll an anonymous pipe. One bounded blocking
        # read signals EOF; do not lock Python's buffered stdin at shutdown.
        pipe_closed = threading.Event()
        def watch():
            try:
                os.read(sys.stdin.fileno(), 1)
            finally:
                pipe_closed.set()
        threading.Thread(target=watch, daemon=True).start()
    if mode == "resolve":
        return resolve(job)
    return transfer(job)


if __name__ == "__main__":
    try:
        result = main()
    except ImportError:
        result = dict(error="torrent_backend_missing")
    except Refused as err:
        result = dict(error=str(err))
    except (KeyError, ValueError, TypeError, IndexError, RuntimeError, OverflowError):
        result = dict(error="torrent_metadata")
    except OSError:
        result = dict(error="torrent_storage")
    print(json.dumps(result, separators=(",", ":")), flush=True)
