#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(super) struct Visual {
    pub(super) id: u32,
    pub(super) colormap: u32,
    pub(super) depth: u8,
}

pub(super) fn compositor_selection_name(screen_index: usize) -> String {
    format!("_NET_WM_CM_S{screen_index}")
}

/// The visual is fixed when the XID is created. A compositor starting or
/// stopping later affects new windows; it cannot change an existing visual.
pub(super) fn select_visual(
    opaque: bool,
    compositor_owned: Option<bool>,
    root: Visual,
    transparent: Option<Visual>,
) -> Visual {
    if opaque && compositor_owned == Some(false) {
        // Keep the server's actual root ID, depth and colormap, including its
        // RGB layout. CopyFromParent (0) is not a visual ID for the Vulkan WSI.
        root
    } else {
        // Preserve the usual ARGB preference for transparency, composited
        // screens and unknown ownership; do not guess from window-manager hints.
        transparent.unwrap_or(root)
    }
}
