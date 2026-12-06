#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod action;
mod fs;
mod i18n;
mod state;
mod ui;

use eframe::egui;
use i18n::{I18n, Language};
use ui::ExplorerApp;

fn main() -> eframe::Result<()> {
    let title = I18n::new(Language::default()).app_title();
    let options = eframe::NativeOptions {
        persist_window: true,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1150.0, 680.0])
            .with_title(title),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(ExplorerApp::new(cc)))
        }),
    )
}
