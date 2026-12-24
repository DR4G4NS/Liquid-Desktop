"""Review and remove one explicitly reserved Linux profile database. Destinations are never traversed."""

from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import sqlite3
import stat
import subprocess
import tempfile

CLAIM = ".liquid-package-db-v1.json"
XATTR = "user.org.liquid.package-db-v1"


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def syncdir(path):
    fd = os.open(path, os.O_DIRECTORY | os.O_RDONLY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def profile_path(base, name):
    if not base.is_absolute() or not re.fullmatch("[a-zA-Z0-9_-]{1,40}", name):
        raise ValueError("use an absolute data root and a valid Liquid profile name")
    return base / "profiles" / name


def sqlite_record(db):
    # Ignore unrelated schema variants and never modify database or journal files.
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro&immutable=1", uri=True)) as conn:
        conn.setlimit(sqlite3.SQLITE_LIMIT_LENGTH, 64 * 1024)
        rows = conn.execute(
            "SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name LIMIT 513"
        ).fetchall()
        if len(rows) > 512 or not {"jobs", "requests", "events"} <= {r[1] for r in rows}:
            raise ValueError("unrecognized Liquid metadata database")
        return [conn.execute("PRAGMA user_version").fetchone()[0], sha(canonical(rows))]


def fingerprint(path):
    fd = os.open(path, os.O_NOFOLLOW | os.O_NONBLOCK | os.O_RDONLY)
    with os.fdopen(fd, "rb") as f:
        old = os.fstat(fd)
        if not stat.S_ISREG(old.st_mode) or old.st_nlink != 1 or old.st_uid != os.getuid():
            raise ValueError("database is linked or has a different owner")
        token = os.getxattr(fd, XATTR)
        result = dict(device=old.st_dev, inode=old.st_ino, marker=sha(token))
        digest = hashlib.file_digest(f, "sha256").hexdigest()
        new = os.fstat(fd)
        if (old.st_mtime_ns, old.st_ctime_ns) != (new.st_mtime_ns, new.st_ctime_ns):
            raise ValueError("database changed while computing its fingerprint")
        return result, digest, old.st_size


def lock_identity(profile):
    lock = (profile / "daemon.lock").lstat()
    if not stat.S_ISREG(lock.st_mode) or lock.st_uid != os.getuid() or lock.st_nlink != 1:
        raise ValueError("untrusted daemon lock")
    return [lock.st_dev, lock.st_ino]


def reserve(profile, cli, env, offline):
    # This requires a wholly new directory. Existing names, files and links cannot be enrolled.
    with tempfile.TemporaryFile(dir=profile.parent) as test_file:
        os.setxattr(test_file.fileno(), XATTR, b"capability-check", flags=os.XATTR_CREATE)
    profile.mkdir(mode=0o700)
    db = profile / "state.sqlite"
    fd = os.open(db, os.O_RDWR | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
    try:
        token = secrets.token_bytes(32)
        os.setxattr(fd, XATTR, token, flags=os.XATTR_CREATE)
        created = os.fstat(fd)
        expected = dict(device=created.st_dev, inode=created.st_ino, marker=sha(token))
        os.fsync(fd)
    except OSError as error:
        raise ValueError(
            f"cannot reserve database ownership on this filesystem; inspect {profile}: {error}"
        ) from error
    finally:
        os.close(fd)
    syncdir(profile)
    command = [cli, "--profile", profile.name, "--json"]
    try:
        subprocess.run(
            [*command, "list"], env=env, check=True, stdout=subprocess.DEVNULL, timeout=60
        )
    finally:
        if (profile / "daemon.lock").is_file():
            subprocess.run(
                [*command, "daemon-stop"],
                env=env,
                check=True,
                stdout=subprocess.DEVNULL,
                timeout=60,
            )
    # SQLite may still flush the WAL after daemon-stop replies. The daemon
    # closes its store before giving up its profile lock.
    with offline:
        identity, _, _ = fingerprint(db)
        if identity != expected:
            raise ValueError("the database changed since reservation; no ownership claim was made")
        claim = dict(
            format=1,
            product="liquid",
            name=profile.name,
            identity=identity,
            lock=lock_identity(profile),
            schema=sqlite_record(db),
        )
        with (profile / CLAIM).open("xb") as f:
            f.write(canonical(claim))
            os.fchmod(f.fileno(), 0o600)
            f.flush()
            os.fsync(f.fileno())
        syncdir(profile)
        syncdir(profile.parent)
    return {"profile": profile.name, "state": "prepared", "metadata": str(db)}


def plan(profile):
    db = profile / "state.sqlite"
    output = dict(
        profile=profile.name,
        directory=str(profile),
        metadata=str(db),
        remove=[],
        preserve="all other entries, including downloads, partials, backups and auxiliary databases",
    )
    try:
        if any(profile.glob(".liquid-delete-*")):
            raise ValueError("inspect the retained quarantine from an interrupted removal")
        for suffix in ("-wal", "-shm", "-journal"):
            if os.path.lexists(str(db) + suffix):
                raise ValueError("SQLite journal is present; open and close the daemon cleanly")
        file = profile / CLAIM
        fd = os.open(file, os.O_NOFOLLOW | os.O_RDONLY | os.O_NONBLOCK)
        with os.fdopen(fd, "rb") as stream:
            info = os.fstat(fd)
            if (
                not stat.S_ISREG(info.st_mode)
                or info.st_uid != os.getuid()
                or info.st_nlink != 1
                or info.st_mode & 0o077
                or info.st_size > 4096
            ):
                raise ValueError("untrusted ownership receipt")
            encoded = stream.read(4097)
            if len(encoded) > 4096:
                raise ValueError("ownership receipt changed during review")
            claim = json.loads(encoded)
        identity, digest, size = fingerprint(db)
        if claim != dict(
            format=1,
            product="liquid",
            name=profile.name,
            identity=identity,
            lock=lock_identity(profile),
            schema=sqlite_record(db),
        ):
            raise ValueError("database identity or schema has changed")
        output.update(
            remove=[{"path": str(db), "sha256": digest, "bytes": size}], ownership=identity
        )
    except (OSError, ValueError, sqlite3.Error) as error:
        output["reason"] = "No matching, current ownership proof. " + str(error)
    output["plan_id"] = sha(canonical(output))
    return output


def remove(profile, expected):
    if not expected["remove"]:
        raise ValueError("this profile has no metadata eligible for automatic removal")
    source = profile / "state.sqlite"
    quarantine = Path(tempfile.mkdtemp(dir=profile, prefix=".liquid-delete-"))
    hold = quarantine / "state.sqlite"
    try:
        os.rename(source, hold)
        syncdir(quarantine)
        syncdir(profile)
        try:
            identity, digest, _ = fingerprint(hold)
            if identity != expected["ownership"] or digest != expected["remove"][0]["sha256"]:
                raise ValueError("reviewed metadata was replaced")
        except (OSError, ValueError) as error:
            # Link back only if the original name is free. A conflicting entry
            # stays untouched and the moved file remains available for recovery.
            try:
                os.link(hold, source, follow_symlinks=False)
                hold.unlink()
            except OSError as restore:
                raise ValueError(
                    f"inspect preserved file {hold}; the original name changed"
                ) from restore
            raise ValueError(
                "database changed since review; restored the observed entry"
            ) from error
        hold.unlink()
    finally:
        if not os.path.lexists(hold):
            quarantine.rmdir()
        syncdir(profile)
    return str(source)
