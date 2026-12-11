#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod app_state;
mod chat_view;
mod icons;
mod llm_client;
mod sessions_view;
mod settings;
mod style;

use app::ZeroCodeApp;

fn main() -> eframe::Result {
    // Размер окна как в оригинале Opencode
    let default_size = egui::vec2(1768.0, 923.0);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(default_size)
            .with_min_inner_size(egui::vec2(1000.0, 700.0))
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "ZeroCode",
        options,
        Box::new(|_cc| Ok(Box::new(ZeroCodeApp::default()))),
    )
}
