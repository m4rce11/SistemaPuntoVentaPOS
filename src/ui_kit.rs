use crate::models::ColoresTema;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};

pub fn panel_caja(ui: &mut egui::Ui, tema: ColoresTema, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tema.card)
        .stroke(Stroke::new(1.0_f32, tema.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

pub fn caja_sub(ui: &mut egui::Ui, tema: ColoresTema, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tema.card_alt)
        .stroke(Stroke::new(1.0_f32, tema.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

pub fn caja_escaner(ui: &mut egui::Ui, tema: ColoresTema, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tema.scanner_bg)
        .stroke(Stroke::new(1.5_f32, tema.accent))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
}

#[allow(dead_code)]
pub fn tabla_frame(ui: &mut egui::Ui, tema: ColoresTema, add_contents: impl FnOnce(&mut egui::Ui)) {
    tabla_frame_h(ui, tema, 0.0, add_contents);
}

pub fn tabla_frame_h(ui: &mut egui::Ui, tema: ColoresTema, min_h: f32, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tema.card)
        .stroke(Stroke::new(1.0_f32, tema.border))
        .corner_radius(CornerRadius::same(4))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if min_h > 0.0 {
                ui.set_min_height(min_h);
            }
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            add_contents(ui);
        });
}

pub fn tarjeta_kpi(ui: &mut egui::Ui, tema: ColoresTema, titulo: &str, valor: &str, color_valor: Color32) {
    egui::Frame::new()
        .fill(tema.card)
        .stroke(Stroke::new(1.0_f32, tema.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(titulo).size(11.0).strong().color(tema.muted));
                ui.add_space(3.0);
                ui.label(RichText::new(valor).size(20.0).strong().color(color_valor));
            });
        });
}

pub fn boton_primario(ui: &mut egui::Ui, tema: ColoresTema, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(texto).strong().color(Color32::WHITE))
            .fill(tema.accent)
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn boton_exito(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(texto).strong().color(Color32::WHITE))
            .fill(Color32::from_rgb(0x16, 0xa3, 0x4a))
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn boton_peligro(ui: &mut egui::Ui, texto: &str, enabled: bool) -> egui::Response {
    let fill = if enabled {
        Color32::from_rgb(0xdc, 0x26, 0x26)
    } else {
        Color32::from_rgb(0x99, 0x1b, 0x1b)
    };
    let fg = if enabled {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xf1, 0xf5, 0xf9)
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(texto).strong().color(fg))
            .fill(fill)
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn boton_secundario(ui: &mut egui::Ui, tema: ColoresTema, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(texto).strong().color(tema.text))
            .fill(tema.card_alt)
            .stroke(Stroke::new(1.0_f32, tema.border))
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn boton_atajo(ui: &mut egui::Ui, tema: ColoresTema, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(texto).strong().size(12.0).color(tema.accent))
            .fill(tema.card)
            .stroke(Stroke::new(1.0_f32, tema.accent))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn boton_billete(ui: &mut egui::Ui, texto: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(
            RichText::new(texto)
                .strong()
                .size(12.0)
                .color(Color32::from_rgb(0x16, 0x65, 0x34)),
        )
        .fill(Color32::from_rgb(0xf0, 0xfd, 0xf4))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x86, 0xef, 0xac)))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(56.0, 28.0)),
    )
}

pub fn boton_cobrar_eleventa(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    ui.add_sized(
        [ui.available_width(), 42.0],
        egui::Button::new(RichText::new(texto).strong().size(15.0).color(Color32::WHITE))
            .fill(Color32::from_rgb(0x16, 0xa3, 0x4a))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x16, 0x65, 0x34)))
            .corner_radius(CornerRadius::same(6)),
    )
}

pub fn header_tabla_frame(ui: &mut egui::Ui, tema: ColoresTema) {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, tema.table_header);
    ui.painter().line_segment(
        [rect.right_top(), rect.right_bottom()],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
    );
}

pub fn header_celda(ui: &mut egui::Ui, texto: &str) {
    ui.horizontal_centered(|ui| {
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(texto).strong().size(12.0).color(Color32::WHITE)).truncate());
    });
}

pub fn celda_tabla(ui: &mut egui::Ui, texto: &str, fg: Color32, size: f32) {
    ui.horizontal_centered(|ui| {
        ui.add_space(5.0);
        ui.add(egui::Label::new(RichText::new(texto).color(fg).size(size)).truncate());
    });
}

#[allow(dead_code)]
pub fn celda_tabla_strong(ui: &mut egui::Ui, texto: &str, fg: Color32, size: f32) {
    ui.horizontal_centered(|ui| {
        ui.add_space(5.0);
        ui.add(egui::Label::new(RichText::new(texto).strong().color(fg).size(size)).truncate());
    });
}

pub fn celda_tabla_click(ui: &mut egui::Ui, texto: &str, fg: Color32, size: f32) -> egui::Response {
    ui.horizontal_centered(|ui| {
        ui.add_space(5.0);
        ui.add(
            egui::Label::new(RichText::new(texto).color(fg).size(size))
                .truncate()
                .sense(egui::Sense::click()),
        )
    })
    .inner
}

pub fn fila_tabla_bg(ui: &mut egui::Ui, tema: ColoresTema, idx: usize, selected: bool) -> Color32 {
    let bg = if selected {
        tema.accent
    } else if idx % 2 == 1 {
        tema.row_odd
    } else {
        tema.card
    };
    ui.painter().rect_filled(ui.max_rect(), 0.0, bg);
    if selected {
        Color32::WHITE
    } else {
        tema.text
    }
}
