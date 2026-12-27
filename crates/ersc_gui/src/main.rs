#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bridge_ctl;
mod config;
mod installer;
mod launcher;
mod prefs;
mod saves;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Seamless Co-op")
            .with_decorations(false)
            .with_transparent(false)
            .with_inner_size([940.0, 680.0])
            .with_min_inner_size([720.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Seamless Co-op",
        options,
        Box::new(|cc| Ok(Box::new(app::ErscApp::new(cc)))),
    )
}
