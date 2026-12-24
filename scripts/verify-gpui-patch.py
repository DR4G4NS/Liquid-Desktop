"""Verify Liquid's patched GPUI sources against the pinned upstream archives."""
import hashlib
import json
import os
from pathlib import Path
import tarfile

ROOT = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry/cache"
PINS = {
    "gpui-base": (
        "d5cd7de73d5b2d3d18b94a928abf343922091fa77bc472f77b7d2e7e8b1823a7",
        {"src/input/base/state.rs", "src/input/base/element.rs", "src/text/inline.rs",
         "src/input/editor/display_map/inline_line.rs", "src/input/editor/display_map/text_wrapper.rs",
         "LIQUID.md"},
    ),
    "gpui-pre": (
        "34f61c1cfd36fc9c436af09308c963822ae27a45a84feb21a77ba5c9e051f1c0",
        {"src/app.rs", "src/app/test_context.rs", "src/elements/div.rs", "src/interactive.rs", "src/platform.rs", "src/platform/test/window.rs",
         "src/text_system/line.rs", "src/text_system/line_layout.rs", "src/text_system/line_layout/bidi.rs",
         "src/window.rs", "src/window/a11y.rs"},
    ),
    "gpui-pre-windows": (
        "513d4f0fc7d596d3bdef2a73a524ffb83dabc95bf484f2855a698e7f431290a9",
        {"Cargo.toml", "Cargo.toml.orig", "src/gpui_windows.rs", "src/direct_write.rs",
         "src/events.rs", "src/events/ime.rs", "src/link_drop.rs", "src/link_drop/tests.rs",
         "src/window.rs"},
    ),
    "gpui-pre-linux": (
        "e28213c3fde6f13e91ba0b74b90cbaadec9373e36a031eda98561d31059870f3",
        {"src/linux.rs", "src/linux/x11.rs", "src/linux/drop_input.rs", "src/linux/drop_limits.rs",
         "src/linux/wayland/client.rs", "src/linux/wayland/clipboard.rs",
         "src/linux/wayland/drop_io.rs", "src/linux/wayland/drop_lifetime.rs",
         "src/linux/wayland/drop_target.rs", "src/linux/wayland/drop_transfer.rs",
         "src/linux/wayland/window.rs", "src/linux/x11/client.rs", "src/linux/x11/window.rs",
         "src/linux/x11/presentation.rs", "src/linux/x11/visual.rs", "src/linux/x11/xim_handler.rs", "src/linux/x11/xdnd.rs", "src/linux/x11/xdnd_reader.rs", "src/linux/x11/xdnd_trace.rs", "src/linux/x11/xdnd_state.rs"},
    ),
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verify(name, digest, expected):
    version = "0.8.0" if name == "gpui-base" else "0.3.9"
    archive = next((p for p in CACHE.glob(f"*/{name}-{version}.crate")
                    if sha(p.read_bytes()) == digest), None)
    if not archive:
        raise SystemExit(f"{name}: archive with the locked SHA-256 missing from {CACHE}")
    with tarfile.open(archive) as t:
        stock = {m.name.split("/", 1)[1]: sha(t.extractfile(m).read())
                 for m in t if m.isfile()}
    base = ROOT / "vendor" / name
    actual = {p.relative_to(base).as_posix(): sha(p.read_bytes())
              for p in base.rglob("*") if p.is_file()}
    changed = {p for p in stock.keys() | actual.keys() if actual.get(p) != stock.get(p)}
    if changed != expected or stock.keys() - actual.keys():
        raise SystemExit(f"{name}: unexpected delta: {sorted(changed ^ expected)}, "
                         f"missing: {sorted(stock.keys() - actual.keys())}")
    return {"archive_sha256": digest, "upstream_files": len(stock), "local_files": len(actual),
            "patch": {p: {"upstream": stock.get(p), "patched": actual[p]}
                      for p in sorted(changed)}}


if __name__ == "__main__":
    print(json.dumps({k: verify(k, *spec) for k, spec in PINS.items()}, indent=2))
