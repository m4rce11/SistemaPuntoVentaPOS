#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod db;
mod models;
mod panels;
mod panels_extra;
mod services;
#[cfg(feature = "ui-tour")]
mod tour;
mod ui_kit;

use app::PosApp;
use eframe::egui;

fn configurar_fuentes(ctx: &egui::Context) {
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "segoe_symbol".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            fam.push("segoe_symbol".to_owned());
        }
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            fam.push("segoe_symbol".to_owned());
        }
        ctx.set_fonts(fonts);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Punto de Venta POS")
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Punto de Venta POS",
        options,
        Box::new(|cc| {
            configurar_fuentes(&cc.egui_ctx);
            #[cfg(feature = "ui-tour")]
            if let Ok(dir) = std::env::var("NAVARRO_TOUR_DIR") {
                return Ok(Box::new(tour::TourApp::new(std::path::PathBuf::from(dir))));
            }
            Ok(Box::new(PosApp::new()))
        }),
    )
}
