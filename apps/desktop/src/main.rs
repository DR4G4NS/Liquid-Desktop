//! Liquid desktop — native GPUI client of the profile daemon.
//!
//! Operate: add and control the same durable jobs as the terminal client.
//! The visual authority is design/UX.md and design/tokens.json: neutral dark
//! surfaces, cyan actions/focus, quiet data rows, contextual inspector.
//! The first viewport opens the catalog. Ctrl+N reveals the editor. Narrow
//! windows replace the inspector column with a dedicated view and Back.
//! No future-phase navigation, simulated jobs or independent transfer logic.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod artwork;
mod automations;
mod automations_model;
mod configuration;
mod field_options;
mod imports;
mod library;
mod links;
mod locale;
mod navigation;
mod options;
mod path_field;
mod profile_control;
mod queues;
#[cfg(target_os = "linux")]
mod reduced_motion;
mod resources;
mod theme;

use clap::Parser;
use gpui_kit::{AppContext, WindowBounds, WindowOptions, px, size};
use locale::Language;

#[derive(Parser)]
#[command(
    name = "liquid-desktop",
    version,
    about = "Liquid native download client"
)]
struct Args {
    #[arg(long, default_value = "default")]
    profile: String,
    #[arg(long, value_enum, default_value = "es")]
    lang: Language,
    /// Initial window width in logical pixels.
    #[arg(long, default_value_t = 1180, value_parser = clap::value_parser!(u32).range(560..=16384))]
    width: u32,
    /// Initial window height in logical pixels.
    #[arg(long, default_value_t = 780, value_parser = clap::value_parser!(u32).range(480..=16384))]
    height: u32,
}

fn main() {
    let args = Args::parse();
    if let Err(error) = liquid_i18n::initialize() {
        eprintln!("{error}");
        return;
    }
    gpui_kit::application()
        .with_assets(artwork::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            #[cfg(target_os = "linux")]
            reduced_motion::install(cx);
            theme::install(cx);
            app::bind_keys(cx);
            // Closing a client never sends Shutdown to the daemon.
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(
                    size(px(args.width as f32), px(args.height as f32)),
                    cx,
                )),
                window_min_size: Some(size(px(560.), px(480.))),
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("Liquid".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            if let Err(error) = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| app::Downloads::new(args.profile, args.lang, window, cx))
            }) {
                eprintln!("Liquid: unable to open the native window: {error}");
                cx.quit();
            }
            cx.activate(true);
        });
}
