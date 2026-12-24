//! Paint the actual Downloads route; empty fields keep both clicks local.
use super::{Downloads, Language, PresentationError, bind_keys, dtext, ftext};
use gpui::{
    AppContext, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput,
    TestAppContext, WindowBounds, WindowOptions, accesskit::Role, point, px, size,
};

#[test]
fn both_add_actions_are_visible_and_clickable_at_800_by_550() {
    liquid_i18n::initialize().unwrap();
    for lang in [Language::En, Language::Es] {
        for key in ["forms-gui-add-and-start", "forms-gui-save-in-queue"] {
            check_action(lang, key);
        }
    }
}

fn check_action(lang: Language, key: &'static str) {
    // A rejected Add paints a message and can move both buttons. Give each
    // action its own window so a validation cannot invalidate the next hit.
    let mut test = TestAppContext::single();
    let (handle, downloads) = test
        .update(|cx| {
            gpui_kit::init(cx);
            crate::theme::install(cx);
            bind_keys(cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(size(px(800.), px(550.)), cx)),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    cx.new(|cx| Downloads::new("invalid/layout-test".into(), lang, window, cx))
                },
            )
        })
        .unwrap();
    test.activate_accessibility(handle);
    test.run_until_parked();
    test.simulate_keystrokes(handle, "ctrl-n");
    test.run_until_parked();
    test.update_window(handle, |_, window, cx| {
        // Only enable these controls; never use a valid profile or provide download input.
        downloads.update(cx, |d, cx| {
            d.view.connected = true;
            d.view.snapshot_error = None;
            d.view.error = None;
            d.view.snapshot.catalog.recovering = false;
            d.local_error = None;
            cx.notify();
        });
        window.draw(cx).clear(cx);
    })
    .unwrap();
    let tree = test
        .take_accessibility_update(handle)
        .expect("painted Downloads");
    let bounds = |role, label: &str| {
        tree.nodes
            .iter()
            .find(|(_, node)| node.role() == role && node.label() == Some(label))
            .and_then(|(_, node)| node.bounds())
            .unwrap_or_else(|| panic!("missing {label}"))
    };
    let list = bounds(Role::ListBox, &dtext(lang, "downloads-gui-your-downloads"));
    let browse = bounds(
        Role::Button,
        &ftext(lang, "forms-gui-choose-destination-file"),
    );
    let button = bounds(Role::Button, &ftext(lang, key));
    test.update_window(handle, |_, window, cx| {
                let scale = f64::from(window.scale_factor());
                let x = px(((button.x0 + button.x1) / (2. * scale)) as f32);
                let position = point(x, px((button.y1 / scale - 2.) as f32));
                let center = point(x, px(((button.y0 + button.y1) / (2. * scale)) as f32));
                let hit = window.test_hitbox_at(position);
                eprintln!(
                    "{lang:?} {key}: button={button:?} browse={browse:?} list={list:?} scale={scale} center_hit={:?} edge_hit={hit:?}",
                    window.test_hitbox_at(center)
                );
                assert!(downloads.read(cx).controls_ready(), "controls must be enabled before the click");
                assert!(
                    button.y1 <= list.y0,
                    "{key}: bottom {}, list starts at {}",
                    button.y1,
                    list.y0
                );
                assert!(browse.height() > 0. && (button.height() - browse.height()).abs() <= scale,
                    "{key} must be as tall as the complete Browse button");
                assert!(
                    list.height() >= 90. * scale,
                    "list must remain visible: {list:?}"
                );
                assert!(hit.is_some(), "no painted hitbox at bottom of {key}");
                assert!(downloads.read(cx).local_error.is_none());
                window.simulate_mouse_move(position, cx);
                window.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Left,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position,
                        button: MouseButton::Left,
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
                assert!(
                    matches!(
                        downloads.read(cx).local_error,
                        Some(PresentationError::Message(
                            "forms-gui-enter-a-url-and-the-full-destination-file-path"
                        ))
                    ),
                    "bottom of {key} must reach its button"
                );
            })
            .unwrap();
}
