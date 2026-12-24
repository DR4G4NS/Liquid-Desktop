"""Compare the two vendored XIM crates with their pinned crates.io archives."""

import hashlib
from pathlib import Path
import tarfile

# Original published artifacts, referenced in each vendor/<crate>/LIQUID.md.
ARCHIVES = {
    "xim-ctext": ("0.3.0", "2ac61a7062c40f3c37b6e82eeeef835d5cc7824b632a72784a89b3963c33284c"),
    "zed-xim": ("0.4.0-zed", "0c0b46ed118eba34d9ba53d94ddc0b665e0e06a2cf874cfa2dd5dec278148642"),
}


def compare(root, cargo_home):
    results = {}
    cache = cargo_home / "registry/cache"
    for name, (version, pin) in ARCHIVES.items():
        basename = f"{name}-{version}"
        archive = next(
            (
                f
                for f in cache.glob(f"*/{basename}.crate")
                if hashlib.sha256(f.read_bytes()).hexdigest() == pin
            ),
            None,
        )
        if archive is None:
            raise ValueError(f"missing pinned archive {basename}.crate in {cache}")
        with tarfile.open(archive) as tar:
            original = {
                entry.name.removeprefix(basename + "/"): hashlib.sha256(
                    tar.extractfile(entry).read()
                ).hexdigest()
                for entry in tar
                if entry.isfile()
            }
        directory = Path(root) / "vendor" / name
        patched = {
            f.relative_to(directory).as_posix(): hashlib.sha256(f.read_bytes()).hexdigest()
            for f in directory.rglob("*")
            if f.is_file()
        }
        # Some distribution-only files were omitted when these crates were
        # vendored. Preserve removals with a null patched digest.
        changes = {
            path: dict(upstream=original.get(path), patched=patched.get(path))
            for path in sorted(original.keys() | patched.keys())
            if original.get(path) != patched.get(path)
        }
        results[name] = dict(
            version=version,
            archive_sha256=pin,
            upstream_files=len(original),
            local_files=len(patched),
            patch=changes,
        )
    return results
