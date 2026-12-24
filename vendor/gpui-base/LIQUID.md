# gpui-base 0.8.0

The source archive comes from crates.io with SHA-256 `d5cd7de73d5b2d3d18b94a928abf343922091fa77bc472f77b7d2e7e8b1823a7`, upstream revision `1676826d9d49b90f4d7b6808b69924f58796f6f1`, directory `crates/base`. The original Apache-2.0 license is in LICENSE-APACHE.

Liquid adjusts editing cursor boundaries in `src/input/base/state.rs`. Arrow movement, selection and deletion use extended grapheme clusters as implemented by the package's existing unicode-segmentation dependency. The cursor requests neighboring Ropey chunks as needed. Platform UTF-16 range conversion retains the exact underlying text. A native X11 fixture exercises a mixed Arabic destination with combining accents. The product must still pass the X11 composition, cancellation and focus regressions when this patch is updated.

On Windows, DirectWrite can position a single logical selection in several disjoint visual ranges. The input painter consumes GPUI's cluster intervals and the inline and wrapping adapters preserve the byte mapping when they split a line. See the [DirectWrite decision and coverage](../../docs/adr/0101-texto-bidireccional-en-directwrite.md) and the [native test](../../apps/desktop/tests/windows_text.rs).

While an IME mark is active, the caret follows the supplied position inside the mark. Enter cannot submit the enclosing form and Escape cancels just that mark. On Windows, moving focus with an unfinished mark closes the editor transaction and preserves the draft. See the [IME decision](../../docs/adr/0105-composicion-ime-windows.md) and [focused editor tests](../../apps/desktop/src/headless_drop/ime.rs).
