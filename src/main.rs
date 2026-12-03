#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod db;
mod models;
mod panels;
mod services;

use app::PosApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Punto de Venta POS (Rust)")
            .with_inner_size([1280.0, 780.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Navarro POS Rust",
        options,
        Box::new(|_cc| Ok(Box::new(PosApp::new()))),
    )
}
