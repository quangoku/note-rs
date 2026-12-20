// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod commands;
mod date_label;
mod layout;
mod model;
mod storage;
mod theme;
mod ui;

use app::FridgeNoteApp;

fn main() -> eframe::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let options = eframe::NativeOptions {
        viewport: app::root_viewport(),
        ..Default::default()
    };
    eframe::run_native(
        "Fridge Note",
        options,
        Box::new(|cc| Ok(Box::new(FridgeNoteApp::new(cc)))),
    )
}
