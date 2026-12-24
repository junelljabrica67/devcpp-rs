//! DevCpp-RS: a Linux IDE written in Rust, inspired by Dev-C++ 5.11 (layout and icons follow it).

mod app;
mod compiler;
mod completion;
mod config;
mod debugger;
mod editops;
mod highlight;
mod memory;
mod model;
mod project;
mod settings;
mod symbols;
mod ui;
mod widgets;

use app::App;
use settings::Settings;

/// Parses command-line arguments into verbose-mode state and files to open.
fn parse_arguments() -> (bool, Vec<std::path::PathBuf>) {
    let mut verbose = false;
    let mut files = Vec::new();
    for arg in std::env::args_os().skip(1) {
        if arg == "--verbose" {
            verbose = true;
        } else {
            files.push(std::path::PathBuf::from(arg));
        }
    }
    (verbose, files)
}

/// Starts the application window with optional files to open.
fn main() -> eframe::Result {
    memory::tune_allocator();
    let (verbose, files) = parse_arguments();
    app::verbose::set_verbose(verbose);
    let saved = Settings::load();
    let size = if saved.window_rect[2] >= 640.0 && saved.window_rect[3] >= 480.0 {
        [saved.window_rect[2], saved.window_rect[3]]
    } else {
        [1200.0, 750.0]
    };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([640.0, 480.0])
        .with_app_id("devcpp");
    if saved.window_rect[2] >= 640.0 && saved.window_rect[3] >= 480.0 {
        viewport = viewport.with_position([saved.window_rect[0], saved.window_rect[1]]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "DevCpp-RS",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx, files)))),
    )
}
