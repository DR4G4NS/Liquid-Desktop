//! Native fixture for spikes/linux-motion-portal/gtk.py.
#[cfg(all(target_os = "linux", not(test)))]
#[path = "../src/reduced_motion.rs"]
mod reduced_motion;

#[cfg(all(target_os = "linux", not(test)))]
fn main() {
    use gpui_kit::component::{Sizable, spinner::Spinner};
    use gpui_kit::*;

    struct Indicator;
    impl Render for Indicator {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .justify_center()
                .items_center()
                .bg(rgb(0x1a1a2e))
                .child(
                    Spinner::new()
                        .with_size(px(48.))
                        .color(rgb(0x00f0ff).into()),
                )
        }
    }

    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            reduced_motion::install(cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(size(px(320.), px(240.)), cx)),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Indicator))
                .expect("open native motion fixture");
        });
}

#[cfg(any(not(target_os = "linux"), test))]
fn main() {}
