//! Exact supplied palette and approved proposed foregrounds from tokens.json.
use gpui_kit::component::{
    Sizable, Theme, ThemeMode,
    button::{Button, ButtonVariants},
    input::{Input, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputState},
};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Hsla, px, rgb};

pub const BACKGROUND: u32 = 0x121620;
pub const SIDEBAR: u32 = 0x10141d;
pub const DIVIDER: u32 = 0x252e3e;
pub const FOCUS_EDGE: u32 = 0x30626e;
pub const PANEL: u32 = 0x1c222d;
pub const RAISED: u32 = 0x252d3a;
pub const BORDER: u32 = 0x344054;
pub const PRIMARY: u32 = 0x00f0ff;
pub const PRIMARY_HOVER: u32 = 0x66f6ff;
pub const PRIMARY_PRESSED: u32 = 0x06cdda;
pub const SECONDARY: u32 = 0x8b5cf6;
pub const SUCCESS: u32 = 0x10b981;
pub const TEXT: u32 = 0xeef1fa;
pub const MUTED: u32 = 0x91a0b5;
pub const TEXT_SECONDARY: u32 = 0xb8c6d4;
pub const SUCCESS_TEXT: u32 = 0x78e8c3;
pub const WARNING_TEXT: u32 = 0xf5c26b;
pub const ERROR_TEXT: u32 = 0xff7b91;
pub const SELECTION: u32 = 0x133941;

pub fn color(value: u32) -> Hsla {
    rgb(value).into()
}

/// Single-line fields share a recessed surface and preserve Kit's native
/// focus, IME, selection and disabled-state handling. Use the group variant
/// when a trailing action needs its own accessible node.
pub fn field_input(state: &Entity<InputState>) -> Input {
    Input::new(state)
        .large()
        .min_w_0()
        .rounded(px(10.))
        .bg(color(BACKGROUND))
        .text_size(px(15.))
}

pub fn field_frame(state: &Entity<InputState>, input: Input) -> InputGroup {
    InputGroup::new(("input-group", state.entity_id()))
        .input(input)
        .large()
        .h(px(46.))
        .bg(color(BACKGROUND))
        .rounded(px(11.))
}

pub fn trailing_action(id: &'static str, rtl: bool) -> InputGroupAddon {
    InputGroupAddon::new(id)
        .align(if rtl {
            InputGroupAddonAlignment::InlineStart
        } else {
            InputGroupAddonAlignment::InlineEnd
        })
        .py_0()
        .px_1()
}

/// Highlight an active choice even when the pointer is elsewhere.
pub fn choice(button: Button, selected: bool) -> Button {
    button
        .ghost()
        .cursor_pointer()
        .toggled(selected)
        .when(selected, |b| {
            b.bg(color(SELECTION)).text_color(color(PRIMARY))
        })
        .when(!selected, |b| b.text_color(color(TEXT_SECONDARY)))
}

pub fn install(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let installed = cx.text_system().all_font_names();
    let has_inter = installed.iter().any(|name| name == "Inter");
    let has_mono = installed.iter().any(|name| name == "JetBrains Mono");
    Theme::update(cx, |theme| {
        if has_inter {
            theme.font_family = "Inter".into();
        }
        if has_mono {
            theme.mono_font_family = "JetBrains Mono".into();
        }
        theme.font_size = px(15.);
        theme.mono_font_size = px(12.);
        theme.radius = px(9.);
        theme.radius_lg = px(14.);
        theme.background = color(BACKGROUND);
        theme.foreground = color(TEXT);
        theme.border = color(BORDER);
        theme.input = color(BORDER);
        theme.muted = color(RAISED);
        theme.muted_foreground = color(MUTED);
        theme.primary = color(PRIMARY);
        theme.primary_foreground = color(BACKGROUND);
        theme.primary_hover = color(PRIMARY_HOVER);
        theme.primary_active = color(PRIMARY_PRESSED);
        theme.button_primary = color(PRIMARY);
        theme.button_primary_foreground = color(BACKGROUND);
        theme.button_primary_hover = color(PRIMARY_HOVER);
        theme.button_primary_active = color(PRIMARY_PRESSED);
        theme.button = color(RAISED);
        theme.button_foreground = color(TEXT);
        theme.button_hover = color(SELECTION);
        theme.button_active = color(SELECTION);
        theme.secondary = color(RAISED);
        theme.secondary_foreground = color(TEXT_SECONDARY);
        theme.accent = color(SELECTION);
        theme.accent_foreground = color(TEXT);
        theme.selection = color(SELECTION);
        theme.ring = color(PRIMARY).opacity(0.72);
        theme.caret = color(PRIMARY);
        theme.popover = color(PANEL);
        theme.popover_foreground = color(TEXT);
        theme.success = color(SUCCESS);
        theme.success_foreground = color(BACKGROUND);
        theme.danger = color(ERROR_TEXT);
        theme.danger_foreground = color(BACKGROUND);
        theme.button_danger = color(ERROR_TEXT);
        theme.button_danger_foreground = color(BACKGROUND);
        theme.button_danger_hover = color(ERROR_TEXT);
        theme.button_danger_active = color(ERROR_TEXT);
        theme.progress_bar = color(PRIMARY);
        theme.colors.list = color(BACKGROUND);
        theme.list_hover = color(PANEL);
        theme.list_active = color(SELECTION);
        theme.list_active_border = color(PRIMARY);
        theme.title_bar = color(PANEL);
        theme.title_bar_border = color(BORDER);
        theme.sidebar = color(SIDEBAR);
        theme.sidebar_foreground = color(TEXT_SECONDARY);
        theme.sidebar_accent = color(SELECTION);
        theme.sidebar_accent_foreground = color(PRIMARY);
    });
}
