use crate::app::{Panel, PosApp};
use crate::db;
use crate::models::{
    Categoria, ColoresTema, DetalleDevolucion, DetalleVenta, Devolucion, MovimientoInventario,
    PaletaColores, Producto, Subcategoria, UsuarioPOS, Venta,
};
use crate::services;
use crate::ui_kit;
use chrono::Local;
use eframe::egui::{self, Color32, CornerRadius, Key, RichText, ScrollArea, Stroke, Vec2};
use egui_extras::{Column, TableBuilder};

// =========================================================================
// 2. PANEL DE PRODUCTOS + CATEGORÍAS Y SUBCATEGORÍAS (F2)
// =========================================================================

pub fn render_productos(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.horizontal(|ui| {
        for (idx, lbl) in [
            (0, "📦 Registro y Administración de Productos (Lector de Código de Barras)"),
            (1, "🗂 Administración de Categorías (20) y Subcategorías (40)"),
        ] {
            let act = app.prod_tab == idx;
            let bg = if act { tema.accent } else { tema.card };
            let fg = if act { Color32::WHITE } else { tema.text };
            if ui.add(egui::Button::new(RichText::new(lbl).strong().color(fg)).fill(bg).stroke(Stroke::new(1.0_f32, tema.border))).clicked() {
                app.prod_tab = idx;
            }
        }
    });
    ui.add_space(6.0);

    if app.prod_tab == 0 {
        render_productos_tab_catalogo(app, ui, tema);
    } else {
        render_productos_tab_categorias(app, ui, tema);
    }
}

fn render_productos_tab_catalogo(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    let total_w = ui.available_width();
    let left_w = (total_w * 0.32).clamp(365.0, 410.0);
    let right_w = (total_w - left_w - 12.0).max(400.0);
    let avail_h = ui.available_height();

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(left_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.set_min_height(avail_h - 16.0);
                ui_kit::caja_escaner(ui, tema, |ui| {
                    ui.label(RichText::new("▸ Lector de Código de Barras (USB / Manual + Enter):").strong().color(tema.accent));
                    ui.horizontal(|ui| {
                        let r = ui.add(egui::TextEdit::singleline(&mut app.prod_barras).hint_text("Escanee código de barras aquí...").desired_width(235.0));
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        if ui_kit::boton_primario(ui, tema, "Leer").clicked() || enter {
                            let sug = services::consultar_codigo_barras_externo(&app.prod_barras);
                            if sug.encontrado_externo {
                                app.prod_nombre = sug.nombre_sugerido;
                                app.prod_desc = sug.descripcion_sugerida;
                                app.prod_unidad = sug.unidad_sugerida;
                                app.prod_mensaje_escaner = "✅ Producto encontrado en catálogo externo OpenFoodFacts.".to_string();
                            } else {
                                app.prod_mensaje_escaner = "ℹ No encontrado en catálogo externo; captura manual.".to_string();
                            }
                        }
                    });
                    ui.label(RichText::new(&app.prod_mensaje_escaner).size(11.0).color(tema.accent));
                });

                ui.add_space(6.0);
                egui::Grid::new("grid_form_prod").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label("Código Interno:");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_codigo).hint_text("Auto (ej. PROD-0001)").desired_width(220.0));
                    ui.end_row();
                    ui.label("Nombre:");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_nombre).hint_text("Nombre comercial del producto").desired_width(220.0));
                    ui.end_row();
                    ui.label("Descripción:");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_desc).hint_text("Presentación / marca / detalle").desired_width(220.0));
                    ui.end_row();
                    ui.label("Categoría:");
                    let cat_nom = app.categorias.get(app.prod_cat_idx).map(|c| c.nombre_categoria.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("combo_cat_prod2").width(215.0).selected_text(cat_nom).show_ui(ui, |ui| {
                        for (i, c) in app.categorias.iter().enumerate() {
                            if ui.selectable_value(&mut app.prod_cat_idx, i, &c.nombre_categoria).clicked() {
                                app.prod_sub_idx = 0;
                            }
                        }
                    });
                    ui.end_row();

                    let cat_id = app.categorias.get(app.prod_cat_idx).map(|c| c.id_categoria.clone()).unwrap_or_default();
                    let subs: Vec<String> = app.subcategorias.iter().filter(|s| s.id_categoria == cat_id).map(|s| s.nombre_subcategoria.clone()).collect();
                    ui.label("Subcategoría:");
                    let sub_nom = subs.get(app.prod_sub_idx).cloned().unwrap_or_else(|| "General".to_string());
                    egui::ComboBox::from_id_salt("combo_sub_prod2").width(215.0).selected_text(sub_nom).show_ui(ui, |ui| {
                        for (i, nom) in subs.iter().enumerate() {
                            ui.selectable_value(&mut app.prod_sub_idx, i, nom);
                        }
                    });
                    ui.end_row();

                    ui.label("Unidad:");
                    egui::ComboBox::from_id_salt("combo_unidad2").width(215.0).selected_text(&app.prod_unidad).show_ui(ui, |ui| {
                        for u in ["Pieza", "Kilogramo", "Litro", "Paquete", "Caja", "Botella"] {
                            ui.selectable_value(&mut app.prod_unidad, u.to_string(), u);
                        }
                    });
                    ui.end_row();
                });

                ui.add_space(4.0);
                egui::Grid::new("grid_precios_prod").num_columns(4).spacing([6.0, 6.0]).show(ui, |ui| {
                    ui.label("P. Compra ($):");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_precio_compra).hint_text("0.00").desired_width(62.0));
                    ui.label("P. Venta ($):");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_precio_venta).hint_text("0.00").desired_width(62.0));
                    ui.end_row();
                    ui.label("Stock Inicial:");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_stock).desired_width(62.0));
                    ui.label("Stock Mín.:");
                    ui.add(egui::TextEdit::singleline(&mut app.prod_stock_min).desired_width(62.0));
                    ui.end_row();
                });

                ui.add_space(8.0);
                let puede_baja = app.usuario_actual.as_ref().map(|u| u.puede_baja_productos()).unwrap_or(false);
                let bw = ((ui.available_width() - 6.0) * 0.5).max(80.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Guardar Nuevo").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0x16, 0xa3, 0x4a))).clicked() {
                        guardar_producto(app, false);
                    }
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Modificar").strong().color(Color32::WHITE)).fill(tema.accent)).clicked() {
                        guardar_producto(app, true);
                    }
                });
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(puede_baja, |ui| {
                        ui.add_sized(
                            [bw, 30.0],
                            egui::Button::new(RichText::new("Baja Lógica / Reactivar").strong().color(Color32::WHITE))
                                .fill(Color32::from_rgb(0xdc, 0x26, 0x26)),
                        )
                    }).inner.clicked() {
                        if let Some(cod) = app.prod_seleccionado.clone() {
                            if let Some(mut p) = app.productos.iter().find(|x| x.codigo_producto == cod).cloned() {
                                p.estado = if p.esta_activo() { "Inactivo".to_string() } else { "Activo".to_string() };
                                let _ = db::actualizar_producto(&p);
                                app.recargar_datos_bd();
                            }
                        }
                    }
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Nuevo Escaneo").strong().color(tema.text)).fill(tema.card_alt).stroke(Stroke::new(1.0_f32, tema.border))).clicked() {
                        app.prod_seleccionado = None;
                        app.prod_codigo = app.generar_siguiente_codigo_producto();
                        app.prod_barras.clear();
                        app.prod_nombre.clear();
                        app.prod_desc.clear();
                        app.prod_precio_compra.clear();
                        app.prod_precio_venta.clear();
                        app.prod_stock = "10".to_string();
                        app.prod_stock_min = "5".to_string();
                    }
                });
            });
        });

        ui.allocate_ui_with_layout(Vec2::new(right_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Categoría:");
                        let cat_txt = if app.prod_filtro_cat_idx == 0 {
                            "Todas".to_string()
                        } else {
                            app.categorias.get(app.prod_filtro_cat_idx - 1).map(|c| c.nombre_categoria.clone()).unwrap_or_else(|| "Todas".to_string())
                        };
                        egui::ComboBox::from_id_salt("combo_flt_cat_prod").width(150.0).selected_text(cat_txt).show_ui(ui, |ui| {
                            ui.selectable_value(&mut app.prod_filtro_cat_idx, 0, "Todas");
                            for (i, c) in app.categorias.iter().enumerate() {
                                ui.selectable_value(&mut app.prod_filtro_cat_idx, i + 1, &c.nombre_categoria);
                            }
                        });
                        ui.label("Estado:");
                        egui::ComboBox::from_id_salt("combo_flt_est_prod").width(100.0).selected_text(&app.prod_filtro_estado).show_ui(ui, |ui| {
                            for e in ["Todos", "Activo", "Inactivo"] {
                                ui.selectable_value(&mut app.prod_filtro_estado, e.to_string(), e);
                            }
                        });
                        ui.add(egui::TextEdit::singleline(&mut app.prod_filtro).hint_text("Buscar por código, EAN-13 o nombre...").desired_width(ui.available_width()));
                    });
                });

                ui.add_space(6.0);
                let f = app.prod_filtro.trim().to_lowercase();
                let cat_f = if app.prod_filtro_cat_idx == 0 { None } else { app.categorias.get(app.prod_filtro_cat_idx - 1).map(|c| c.id_categoria.as_str()) };
                let lista: Vec<Producto> = app.productos.iter().filter(|p| {
                    cat_f.map(|c| p.id_categoria == c).unwrap_or(true)
                        && (app.prod_filtro_estado == "Todos" || p.estado.eq_ignore_ascii_case(&app.prod_filtro_estado))
                        && (f.is_empty() || p.nombre.to_lowercase().contains(&f) || p.codigo_barras.to_lowercase().contains(&f) || p.codigo_producto.to_lowercase().contains(&f))
                }).cloned().collect();

                let tbl_h = (avail_h - 90.0).max(200.0);
                ui_kit::tabla_frame_h(ui, tema, tbl_h + 26.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_prods_full")
                        .max_scroll_height(tbl_h)
                        .min_scrolled_height(tbl_h)
                        .column(Column::initial(78.0))
                        .column(Column::initial(100.0))
                        .column(Column::remainder().at_least(150.0))
                        .column(Column::initial(65.0))
                        .column(Column::initial(65.0))
                        .column(Column::initial(68.0))
                        .column(Column::initial(68.0))
                        .column(Column::initial(50.0))
                        .column(Column::initial(45.0))
                        .column(Column::initial(65.0))
                        .header(26.0, |mut h| {
                            for t in ["Código", "EAN-13", "Nombre del Producto", "Categoría", "Subcat.", "Costo ($)", "Venta ($)", "Stock", "Mín.", "Estado"] {
                                h.col(|ui| {
                                    ui_kit::header_tabla_frame(ui, tema);
                                    ui_kit::header_celda(ui, t);
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(24.0, lista.len(), |mut row| {
                                let idx = row.index();
                                let p = &lista[idx];
                                let sel = app.prod_seleccionado.as_deref() == Some(&p.codigo_producto);
                                let vals = [
                                    p.codigo_producto.clone(),
                                    p.codigo_barras.clone(),
                                    p.nombre.clone(),
                                    p.id_categoria.clone(),
                                    p.id_subcategoria.clone(),
                                    format!("{:.2}", p.precio_compra),
                                    format!("{:.2}", p.precio_venta),
                                    p.stock_actual.to_string(),
                                    p.stock_minimo.to_string(),
                                    p.estado.clone(),
                                ];
                                for txt in vals {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(txt).color(fg).size(12.0)).sense(egui::Sense::click())).clicked() {
                                            app.prod_seleccionado = Some(p.codigo_producto.clone());
                                            app.prod_codigo = p.codigo_producto.clone();
                                            app.prod_barras = p.codigo_barras.clone();
                                            app.prod_nombre = p.nombre.clone();
                                            app.prod_desc = p.descripcion.clone();
                                            app.prod_unidad = p.unidad_medida.clone();
                                            app.prod_precio_compra = format!("{:.2}", p.precio_compra);
                                            app.prod_precio_venta = format!("{:.2}", p.precio_venta);
                                            app.prod_stock = p.stock_actual.to_string();
                                            app.prod_stock_min = p.stock_minimo.to_string();
                                        }
                                    });
                                }
                            });
                        });
                });
            });
        });
    });
}

fn render_productos_tab_categorias(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    let avail_h = ui.available_height();
    ui.columns(2, |cols| {
        // Izquierda: Categorías
        cols[0].vertical(|ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.label(RichText::new("Categorías Comerciales").size(15.0).strong());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("ID:");
                    ui.add(egui::TextEdit::singleline(&mut app.cat_id).hint_text("Ej. CAT-21").desired_width(105.0));
                    ui.add_space(8.0);
                    ui.label("Pasillo:");
                    ui.add(egui::TextEdit::singleline(&mut app.cat_pasillo).hint_text("Ej. Pasillo 13").desired_width(150.0));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Nombre:");
                    ui.add(egui::TextEdit::singleline(&mut app.cat_nombre).desired_width(175.0));
                    ui.add_space(8.0);
                    ui.label("Descripción:");
                    ui.add(egui::TextEdit::singleline(&mut app.cat_desc).desired_width(ui.available_width()));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui_kit::boton_exito(ui, "Registrar").clicked() {
                        let c = Categoria { id_categoria: app.cat_id.trim().to_string(), nombre_categoria: app.cat_nombre.trim().to_string(), descripcion: app.cat_desc.trim().to_string(), pasillo: app.cat_pasillo.trim().to_string(), estado: "Activo".into() };
                        if !c.id_categoria.is_empty() && !c.nombre_categoria.is_empty() {
                            let _ = db::insertar_categoria(&c);
                            app.recargar_datos_bd();
                        }
                    }
                    if ui_kit::boton_primario(ui, tema, "Modificar").clicked() {
                        let c = Categoria { id_categoria: app.cat_id.trim().to_string(), nombre_categoria: app.cat_nombre.trim().to_string(), descripcion: app.cat_desc.trim().to_string(), pasillo: app.cat_pasillo.trim().to_string(), estado: "Activo".into() };
                        let _ = db::actualizar_categoria(&c);
                        app.recargar_datos_bd();
                    }
                    if ui_kit::boton_secundario(ui, tema, "Limpiar").clicked() {
                        app.cat_sel_id = None; app.cat_id.clear(); app.cat_nombre.clear(); app.cat_desc.clear(); app.cat_pasillo.clear();
                    }
                });
                ui.add_space(6.0);
                let h = (avail_h - 190.0).max(160.0);
                ui_kit::tabla_frame_h(ui, tema, h + 24.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_cats")
                        .max_scroll_height(h).min_scrolled_height(h)
                        .column(Column::initial(70.0)).column(Column::remainder()).column(Column::initial(95.0)).column(Column::initial(70.0))
                        .header(24.0, |mut hdr| {
                            for t in ["ID", "Categoría", "Pasillo", "Estado"] {
                                hdr.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(22.0, app.categorias.len(), |mut row| {
                                let idx = row.index();
                                let c = &app.categorias[idx];
                                let sel = app.cat_sel_id.as_deref() == Some(&c.id_categoria);
                                for t in [&c.id_categoria, &c.nombre_categoria, &c.pasillo, &c.estado] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(t).color(fg).size(12.0)).sense(egui::Sense::click())).clicked() {
                                            app.cat_sel_id = Some(c.id_categoria.clone());
                                            app.cat_id = c.id_categoria.clone();
                                            app.cat_nombre = c.nombre_categoria.clone();
                                            app.cat_desc = c.descripcion.clone();
                                            app.cat_pasillo = c.pasillo.clone();
                                        }
                                    });
                                }
                            });
                        });
                });
            });
        });

        // Derecha: Subcategorías
        cols[1].vertical(|ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.label(RichText::new("Subcategorías (Mínimo 2 por Categoría)").size(15.0).strong());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("ID Sub:");
                    ui.add(egui::TextEdit::singleline(&mut app.sub_id).hint_text("Ej. SUB-41").desired_width(105.0));
                    ui.add_space(8.0);
                    ui.label("Categoría:");
                    let c_txt = app.categorias.get(app.sub_cat_idx).map(|c| c.nombre_categoria.clone()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("combo_sub_padre").width(180.0).selected_text(c_txt).show_ui(ui, |ui| {
                        for (i, c) in app.categorias.iter().enumerate() {
                            ui.selectable_value(&mut app.sub_cat_idx, i, &c.nombre_categoria);
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Nombre:");
                    ui.add(egui::TextEdit::singleline(&mut app.sub_nombre).desired_width(175.0));
                    ui.add_space(8.0);
                    ui.label("Descripción:");
                    ui.add(egui::TextEdit::singleline(&mut app.sub_desc).desired_width(ui.available_width()));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui_kit::boton_exito(ui, "Registrar").clicked() {
                        let cid = app.categorias.get(app.sub_cat_idx).map(|c| c.id_categoria.clone()).unwrap_or_else(|| "CAT-01".into());
                        let s = Subcategoria { id_subcategoria: app.sub_id.trim().to_string(), id_categoria: cid, nombre_subcategoria: app.sub_nombre.trim().to_string(), descripcion: app.sub_desc.trim().to_string(), estado: "Activo".into() };
                        if !s.id_subcategoria.is_empty() && !s.nombre_subcategoria.is_empty() {
                            let _ = db::insertar_subcategoria(&s);
                            app.recargar_datos_bd();
                        }
                    }
                    if ui_kit::boton_primario(ui, tema, "Modificar").clicked() {
                        let cid = app.categorias.get(app.sub_cat_idx).map(|c| c.id_categoria.clone()).unwrap_or_else(|| "CAT-01".into());
                        let s = Subcategoria { id_subcategoria: app.sub_id.trim().to_string(), id_categoria: cid, nombre_subcategoria: app.sub_nombre.trim().to_string(), descripcion: app.sub_desc.trim().to_string(), estado: "Activo".into() };
                        let _ = db::actualizar_subcategoria(&s);
                        app.recargar_datos_bd();
                    }
                    if ui_kit::boton_secundario(ui, tema, "Limpiar").clicked() {
                        app.sub_sel_id = None; app.sub_id.clear(); app.sub_nombre.clear(); app.sub_desc.clear();
                    }
                });
                ui.add_space(6.0);
                let h = (avail_h - 190.0).max(160.0);
                ui_kit::tabla_frame_h(ui, tema, h + 24.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_subs")
                        .max_scroll_height(h).min_scrolled_height(h)
                        .column(Column::initial(70.0)).column(Column::initial(70.0)).column(Column::remainder()).column(Column::initial(70.0))
                        .header(24.0, |mut hdr| {
                            for t in ["ID Sub.", "ID Cat.", "Nombre Subcategoría", "Estado"] {
                                hdr.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(22.0, app.subcategorias.len(), |mut row| {
                                let idx = row.index();
                                let s = &app.subcategorias[idx];
                                let sel = app.sub_sel_id.as_deref() == Some(&s.id_subcategoria);
                                for t in [&s.id_subcategoria, &s.id_categoria, &s.nombre_subcategoria, &s.estado] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(t).color(fg).size(12.0)).sense(egui::Sense::click())).clicked() {
                                            app.sub_sel_id = Some(s.id_subcategoria.clone());
                                            app.sub_id = s.id_subcategoria.clone();
                                            app.sub_nombre = s.nombre_subcategoria.clone();
                                            app.sub_desc = s.descripcion.clone();
                                        }
                                    });
                                }
                            });
                        });
                });
            });
        });
    });
}

fn guardar_producto(app: &mut PosApp, es_edicion: bool) {
    let cod = app.prod_codigo.trim().to_string();
    let barras = if app.prod_barras.trim().is_empty() { cod.clone() } else { app.prod_barras.trim().to_string() };
    let nom = app.prod_nombre.trim().to_string();
    if cod.is_empty() || nom.is_empty() {
        app.mostrar_alerta("Campos requeridos", "Ingrese Código y Nombre del producto.");
        return;
    }
    let p_compra = app.prod_precio_compra.trim().parse::<f64>().unwrap_or(0.0);
    let p_venta = match app.prod_precio_venta.trim().parse::<f64>() {
        Ok(v) if v > 0.0 => v,
        _ => { app.mostrar_alerta("Precio inválido", "Ingrese un Precio de Venta válido > 0."); return; }
    };
    let stock = app.prod_stock.trim().parse::<i32>().unwrap_or(0).max(0);
    let stock_min = app.prod_stock_min.trim().parse::<i32>().unwrap_or(5).max(0);
    let cat_id = app.categorias.get(app.prod_cat_idx).map(|c| c.id_categoria.clone()).unwrap_or_else(|| "CAT-01".to_string());
    let subs: Vec<&Subcategoria> = app.subcategorias.iter().filter(|s| s.id_categoria == cat_id).collect();
    let sub_id = subs.get(app.prod_sub_idx).map(|s| s.id_subcategoria.clone()).unwrap_or_else(|| "SUB-01".to_string());

    let p = Producto {
        codigo_producto: cod.clone(),
        codigo_barras: barras,
        nombre: nom,
        descripcion: app.prod_desc.trim().to_string(),
        id_categoria: cat_id,
        id_subcategoria: sub_id,
        unidad_medida: app.prod_unidad.clone(),
        precio_compra: p_compra,
        precio_venta: p_venta,
        tasa_impuesto: 0.0,
        stock_actual: stock,
        stock_minimo: stock_min,
        ruta_imagen: String::new(),
        estado: "Activo".to_string(),
    };

    if es_edicion {
        if let Err(e) = db::actualizar_producto(&p) {
            app.mostrar_alerta("Error al actualizar", &e);
            return;
        }
    } else {
        let mov = if stock > 0 {
            Some(MovimientoInventario {
                id_movimiento: app.generar_folio("MOV"),
                codigo_producto: cod,
                tipo_movimiento: "Entrada".to_string(),
                cantidad: stock,
                stock_anterior: 0,
                stock_nuevo: stock,
                motivo: "Alta inicial de producto".to_string(),
                fecha: Local::now().format("%Y-%m-%d").to_string(),
                hora: Local::now().format("%H:%M:%S").to_string(),
                responsable: app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_default(),
            })
        } else { None };
        if let Err(e) = db::insertar_producto(&p, mov.as_ref()) {
            app.mostrar_alerta("Error al guardar", &e);
            return;
        }
    }
    app.recargar_datos_bd();
    app.prod_codigo = app.generar_siguiente_codigo_producto();
    app.mostrar_alerta("Producto Guardado", "Catálogo actualizado correctamente en Access.");
}

// =========================================================================
// 3. PANEL DE INVENTARIO Y ALERTAS DE STOCK (F3)
// =========================================================================

pub fn render_inventario(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("▸ Código / EAN-13:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.inv_cod_producto).hint_text("Escanee o seleccione").desired_width(155.0));
            if ui_kit::boton_secundario(ui, tema, "Localizar").clicked() {
                let c = app.inv_cod_producto.trim();
                if let Some(p) = app.productos.iter().find(|p| p.codigo_producto.eq_ignore_ascii_case(c) || p.codigo_barras.eq_ignore_ascii_case(c)) {
                    app.inv_info_prod = format!("{} | Stock: {} (Mín: {})", p.nombre, p.stock_actual, p.stock_minimo);
                    app.inv_stock_min_edit = p.stock_minimo.to_string();
                } else {
                    app.inv_info_prod = "Producto no encontrado.".to_string();
                }
            }
            ui.label(RichText::new(&app.inv_info_prod).strong().color(tema.accent));
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Tipo Movimiento:").strong());
            egui::ComboBox::from_id_salt("combo_tipo_mov2").width(125.0).selected_text(&app.inv_tipo_mov).show_ui(ui, |ui| {
                ui.selectable_value(&mut app.inv_tipo_mov, "Entrada".to_string(), "Entrada");
                ui.selectable_value(&mut app.inv_tipo_mov, "Salida".to_string(), "Salida");
                ui.selectable_value(&mut app.inv_tipo_mov, "Ajuste".to_string(), "Ajuste");
            });
            ui.label(RichText::new("Cantidad:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.inv_cantidad).desired_width(65.0));
            ui.label(RichText::new("Motivo:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.inv_motivo).hint_text("Ej. Compra a proveedor / Merma / Conteo físico").desired_width(240.0));
            if ui_kit::boton_exito(ui, "Registrar Movimiento").clicked() {
                let cod = app.inv_cod_producto.trim().to_string();
                let cant = app.inv_cantidad.trim().parse::<i32>().unwrap_or(0);
                if let Some(prod) = app.productos.iter().find(|p| p.codigo_producto.eq_ignore_ascii_case(&cod) || p.codigo_barras.eq_ignore_ascii_case(&cod)).cloned() {
                    let nuevo = match app.inv_tipo_mov.as_str() {
                        "Entrada" => prod.stock_actual + cant.max(0),
                        "Salida" => (prod.stock_actual - cant.max(0)).max(0),
                        _ => cant.max(0),
                    };
                    let mov = MovimientoInventario {
                        id_movimiento: app.generar_folio("MOV"),
                        codigo_producto: prod.codigo_producto.clone(),
                        tipo_movimiento: app.inv_tipo_mov.clone(),
                        cantidad: cant,
                        stock_anterior: prod.stock_actual,
                        stock_nuevo: nuevo,
                        motivo: if app.inv_motivo.trim().is_empty() { "Movimiento manual".into() } else { app.inv_motivo.trim().to_string() },
                        fecha: Local::now().format("%Y-%m-%d").to_string(),
                        hora: Local::now().format("%H:%M:%S").to_string(),
                        responsable: app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_default(),
                    };
                    let _ = db::registrar_movimiento_stock(&prod.codigo_producto, nuevo, &mov);
                    app.recargar_datos_bd();
                } else {
                    app.mostrar_alerta("Producto no encontrado", "Seleccione o escriba un código válido.");
                }
            }
            ui.separator();
            ui.label("Stock Mín.:");
            ui.add(egui::TextEdit::singleline(&mut app.inv_stock_min_edit).desired_width(55.0));
            if ui_kit::boton_primario(ui, tema, "Actualizar Mín.").clicked() {
                let cod = app.inv_cod_producto.trim().to_string();
                if let Some(mut prod) = app.productos.iter().find(|p| p.codigo_producto.eq_ignore_ascii_case(&cod)).cloned() {
                    if let Ok(m) = app.inv_stock_min_edit.trim().parse::<i32>() {
                        prod.stock_minimo = m.max(0);
                        let _ = db::actualizar_producto(&prod);
                        app.recargar_datos_bd();
                    }
                }
            }
        });
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Existencias Actuales y Monitoreo de Stock Mínimo:").strong());
        egui::ComboBox::from_id_salt("combo_flt_ex").width(210.0).selected_text(&app.inv_filtro_estado).show_ui(ui, |ui| {
            for e in ["Todos", "Solo Stock Bajo / Crítico", "Solo Stock Óptimo"] {
                ui.selectable_value(&mut app.inv_filtro_estado, e.to_string(), e);
            }
        });
    });

    let avail_h = ui.available_height();
    let half_h = ((avail_h - 85.0) * 0.5).max(120.0);

    let filtrados: Vec<Producto> = app.productos.iter().filter(|p| {
        match app.inv_filtro_estado.as_str() {
            "Solo Stock Bajo / Crítico" => p.tiene_bajo_stock(),
            "Solo Stock Óptimo" => p.esta_activo() && !p.tiene_bajo_stock(),
            _ => true,
        }
    }).cloned().collect();

    ui_kit::tabla_frame_h(ui, tema, half_h + 24.0, |ui| {
        TableBuilder::new(ui)
            .id_salt("tbl_existencias")
            .max_scroll_height(half_h).min_scrolled_height(half_h)
            .column(Column::initial(90.0)).column(Column::initial(125.0)).column(Column::remainder().at_least(220.0))
            .column(Column::initial(110.0)).column(Column::initial(100.0)).column(Column::initial(140.0))
            .header(24.0, |mut h| {
                for t in ["Código", "Código de Barras", "Producto", "Existencia Actual", "Stock Mínimo", "Semáforo Inventario"] {
                    h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                }
            })
            .body(|body| {
                body.rows(22.0, filtrados.len(), |mut row| {
                    let idx = row.index();
                    let p = &filtrados[idx];
                    let sel = app.inv_cod_producto.eq_ignore_ascii_case(&p.codigo_producto);
                    let bajo = p.tiene_bajo_stock();
                    let sem = if bajo { "▲ BAJO STOCK" } else { "● ÓPTIMO" };
                    for (col_i, t) in [p.codigo_producto.clone(), p.codigo_barras.clone(), p.nombre.clone(), p.stock_actual.to_string(), p.stock_minimo.to_string(), sem.to_string()].into_iter().enumerate() {
                        row.col(|ui| {
                            let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                            let txt_col = if col_i == 5 && !sel {
                                if bajo { Color32::from_rgb(0xdc, 0x26, 0x26) } else { Color32::from_rgb(0x16, 0xa3, 0x4a) }
                            } else {
                                fg
                            };
                            let mut rt = RichText::new(t).color(txt_col).size(12.0);
                            if col_i == 5 { rt = rt.strong(); }
                            if ui.add(egui::Label::new(rt).sense(egui::Sense::click())).clicked() {
                                app.inv_cod_producto = p.codigo_producto.clone();
                                app.inv_info_prod = format!("{} | Stock: {} (Mín: {})", p.nombre, p.stock_actual, p.stock_minimo);
                                app.inv_stock_min_edit = p.stock_minimo.to_string();
                            }
                        });
                    }
                });
            });
    });

    ui.add_space(6.0);
    ui.label(RichText::new("Bitácora Histórica de Entradas, Salidas y Ajustes en Base de Datos:").strong());
    ui_kit::tabla_frame_h(ui, tema, half_h + 24.0, |ui| {
        TableBuilder::new(ui)
            .id_salt("tbl_movs_inv")
            .max_scroll_height(half_h).min_scrolled_height(half_h)
            .column(Column::initial(110.0)).column(Column::initial(85.0)).column(Column::initial(70.0))
            .column(Column::initial(90.0)).column(Column::initial(80.0)).column(Column::initial(55.0))
            .column(Column::initial(75.0)).column(Column::initial(80.0)).column(Column::remainder())
            .header(24.0, |mut h| {
                for t in ["ID Mov.", "Fecha", "Hora", "Producto", "Tipo", "Cant.", "Stock Ant.", "Stock Nuevo", "Motivo / Referencia"] {
                    h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                }
            })
            .body(|body| {
                body.rows(22.0, app.movimientos.len().min(200), |mut row| {
                    let idx = row.index();
                    let m = &app.movimientos[idx];
                    for t in [m.id_movimiento.clone(), m.fecha.clone(), m.hora.clone(), m.codigo_producto.clone(), m.tipo_movimiento.clone(), m.cantidad.to_string(), m.stock_anterior.to_string(), m.stock_nuevo.to_string(), m.motivo.clone()] {
                        row.col(|ui| {
                            let fg = ui_kit::fila_tabla_bg(ui, tema, idx, false);
                            ui.label(RichText::new(t).color(fg).size(11.5));
                        });
                    }
                });
            });
    });
}

// =========================================================================
// 4. PANEL DE DEVOLUCIONES (F4)
// =========================================================================

pub fn render_devoluciones(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Folio Venta:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.dev_folio_buscar).hint_text("Ej. VTA-...").desired_width(135.0));
            if ui_kit::boton_secundario(ui, tema, "Consultar").clicked() {
                let f = app.dev_folio_buscar.trim();
                if let Some(v) = app.ventas.iter().find(|v| v.folio_venta.eq_ignore_ascii_case(f)) {
                    app.dev_venta_sel_folio = Some(v.folio_venta.clone());
                }
            }
            ui.separator();
            ui.label(RichText::new("Cant. Parcial:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.dev_cant_parcial).desired_width(50.0));
            ui.label(RichText::new("Motivo:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.dev_motivo).hint_text("Motivo de la devolución...").desired_width(220.0));
            if ui_kit::boton_primario(ui, tema, "Devolución Parcial (Artículo)").clicked() {
                procesar_devolucion_modo(app, false);
            }
            if ui_kit::boton_peligro(ui, "Devolución Total (Ticket)", app.dev_venta_sel_folio.is_some()).clicked() {
                procesar_devolucion_modo(app, true);
            }
        });
    });

    ui.add_space(8.0);
    let total_w = ui.available_width();
    let left_w = (total_w - 470.0).max(460.0);
    let right_w = (total_w - left_w - 12.0).max(420.0);
    let avail_h = ui.available_height();
    let half_h = ((avail_h - 95.0) * 0.5).max(120.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(left_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("1. Seleccione la Venta Registrada:").strong());
                ui_kit::tabla_frame_h(ui, tema, half_h + 24.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_ventas_dev")
                        .max_scroll_height(half_h).min_scrolled_height(half_h)
                        .column(Column::initial(115.0)).column(Column::initial(85.0)).column(Column::remainder()).column(Column::initial(80.0)).column(Column::initial(105.0))
                        .header(24.0, |mut h| {
                            for t in ["Folio Venta", "Fecha", "Cliente", "Total ($)", "Estado"] {
                                h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(22.0, app.ventas.len(), |mut row| {
                                let idx = row.index();
                                let v = &app.ventas[idx];
                                let sel = app.dev_venta_sel_folio.as_deref() == Some(&v.folio_venta);
                                for t in [v.folio_venta.clone(), v.fecha.clone(), v.cliente.clone(), format!("${:.2}", v.total), v.estado.clone()] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(t).color(fg).size(11.5)).sense(egui::Sense::click())).clicked() {
                                            app.dev_venta_sel_folio = Some(v.folio_venta.clone());
                                            app.dev_folio_buscar = v.folio_venta.clone();
                                            app.dev_detalle_sel_idx = None;
                                        }
                                    });
                                }
                            });
                        });
                });

                ui.add_space(6.0);
                ui.label(RichText::new("2. Renglones del Ticket (Seleccione renglón para devolución parcial):").strong());
                let dets: Vec<DetalleVenta> = app.dev_venta_sel_folio.as_ref().map(|f| {
                    app.detalles_venta.iter().filter(|d| d.folio_venta == *f).cloned().collect()
                }).unwrap_or_default();

                ui_kit::tabla_frame_h(ui, tema, half_h + 24.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_det_dev")
                        .max_scroll_height(half_h).min_scrolled_height(half_h)
                        .column(Column::initial(80.0)).column(Column::remainder()).column(Column::initial(70.0))
                        .column(Column::initial(68.0)).column(Column::initial(72.0)).column(Column::initial(80.0))
                        .header(24.0, |mut h| {
                            for t in ["Código", "Producto", "Comprado", "Devuelto", "Disponible", "Importe ($)"] {
                                h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(22.0, dets.len(), |mut row| {
                                let idx = row.index();
                                let d = &dets[idx];
                                let sel = app.dev_detalle_sel_idx == Some(idx);
                                let disp = (d.cantidad - d.cantidad_devuelta).max(0);
                                for t in [d.codigo_producto.clone(), d.nombre_producto.clone(), d.cantidad.to_string(), d.cantidad_devuelta.to_string(), disp.to_string(), format!("${:.2}", d.importe_linea)] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(t).color(fg).size(11.5)).sense(egui::Sense::click())).clicked() {
                                            app.dev_detalle_sel_idx = Some(idx);
                                        }
                                    });
                                }
                            });
                        });
                });
            });
        });

        ui.allocate_ui_with_layout(Vec2::new(right_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Historial de Devoluciones Aplicadas:").strong());
                ui_kit::tabla_frame_h(ui, tema, half_h + 24.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_hist_devs")
                        .max_scroll_height(half_h).min_scrolled_height(half_h)
                        .column(Column::initial(85.0)).column(Column::initial(85.0)).column(Column::initial(75.0))
                        .column(Column::initial(60.0)).column(Column::initial(70.0)).column(Column::remainder())
                        .header(24.0, |mut h| {
                            for t in ["Folio Dev.", "Venta", "Fecha", "Tipo", "Reembolso", "Motivo"] {
                                h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(22.0, app.devoluciones.len(), |mut row| {
                                let idx = row.index();
                                let d = &app.devoluciones[idx];
                                for t in [d.folio_devolucion.clone(), d.folio_venta.clone(), d.fecha.clone(), d.tipo_devolucion.clone(), format!("${:.2}", d.total_reembolsado), d.motivo.clone()] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, false);
                                        ui.label(RichText::new(t).color(fg).size(11.5));
                                    });
                                }
                            });
                        });
                });

                ui.add_space(6.0);
                ui.label(RichText::new("Comprobante Oficial de Devolución:").strong());
                ui_kit::panel_caja(ui, tema, |ui| {
                    ScrollArea::vertical().id_salt("scroll_comp_dev").max_height(half_h - 15.0).show(ui, |ui| {
                        ui.set_min_height(half_h - 20.0);
                        ui.label(RichText::new(&app.dev_comprobante).monospace().size(12.0));
                    });
                });
            });
        });
    });
}

fn procesar_devolucion_modo(app: &mut PosApp, total_ticket: bool) {
    let Some(folio_venta) = app.dev_venta_sel_folio.clone() else {
        app.mostrar_alerta("Seleccione una venta", "Seleccione una venta registrada para procesar la devolución.");
        return;
    };
    let dets: Vec<DetalleVenta> = app.detalles_venta.iter().filter(|d| d.folio_venta == folio_venta).cloned().collect();
    if dets.is_empty() { return; }

    let fecha = Local::now().format("%Y-%m-%d").to_string();
    let hora = Local::now().format("%H:%M:%S").to_string();
    let folio_dev = app.generar_folio("DEV");
    let resp = app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_else(|| "Admin".into());
    let mut detalles_dev = Vec::new();
    let mut movs = Vec::new();
    let mut total_reemb = 0.0;

    if total_ticket {
        for d in &dets {
            let disp = (d.cantidad - d.cantidad_devuelta).max(0);
            if disp > 0 {
                let monto = (disp as f64) * d.precio_unitario;
                total_reemb += monto;
                detalles_dev.push(DetalleDevolucion {
                    id_detalle_devolucion: format!("{}-{:02}", folio_dev, detalles_dev.len() + 1),
                    folio_devolucion: folio_dev.clone(),
                    codigo_producto: d.codigo_producto.clone(),
                    nombre_producto: d.nombre_producto.clone(),
                    cantidad_devuelta: disp,
                    precio_unitario: d.precio_unitario,
                    monto_reembolsado: monto,
                });
                let ant = app.productos.iter().find(|p| p.codigo_producto == d.codigo_producto).map(|p| p.stock_actual).unwrap_or(0);
                movs.push(MovimientoInventario {
                    id_movimiento: app.generar_folio("MOV"),
                    codigo_producto: d.codigo_producto.clone(),
                    tipo_movimiento: "Entrada".into(),
                    cantidad: disp,
                    stock_anterior: ant,
                    stock_nuevo: ant + disp,
                    motivo: format!("Devolución total {}", folio_dev),
                    fecha: fecha.clone(), hora: hora.clone(), responsable: resp.clone(),
                });
            }
        }
    } else {
        let Some(sel_idx) = app.dev_detalle_sel_idx else {
            app.mostrar_alerta("Seleccione renglón", "Seleccione un artículo del ticket en la tabla inferior.");
            return;
        };
        let Some(d) = dets.get(sel_idx) else { return; };
        let disp = (d.cantidad - d.cantidad_devuelta).max(0);
        let cant = app.dev_cant_parcial.trim().parse::<i32>().unwrap_or(0);
        if cant <= 0 || cant > disp {
            app.mostrar_alerta("Cantidad inválida", &format!("Disponible para devolver: {} unidad(es).", disp));
            return;
        }
        let monto = (cant as f64) * d.precio_unitario;
        total_reemb += monto;
        detalles_dev.push(DetalleDevolucion {
            id_detalle_devolucion: format!("{}-01", folio_dev),
            folio_devolucion: folio_dev.clone(),
            codigo_producto: d.codigo_producto.clone(),
            nombre_producto: d.nombre_producto.clone(),
            cantidad_devuelta: cant,
            precio_unitario: d.precio_unitario,
            monto_reembolsado: monto,
        });
        let ant = app.productos.iter().find(|p| p.codigo_producto == d.codigo_producto).map(|p| p.stock_actual).unwrap_or(0);
        movs.push(MovimientoInventario {
            id_movimiento: app.generar_folio("MOV"),
            codigo_producto: d.codigo_producto.clone(),
            tipo_movimiento: "Entrada".into(),
            cantidad: cant,
            stock_anterior: ant,
            stock_nuevo: ant + cant,
            motivo: format!("Devolución parcial {}", folio_dev),
            fecha: fecha.clone(), hora: hora.clone(), responsable: resp.clone(),
        });
    }

    if detalles_dev.is_empty() {
        app.mostrar_alerta("Sin artículos disponibles", "Todos los artículos de esta venta ya fueron devueltos.");
        return;
    }

    let tipo = if total_ticket { "Total" } else { "Parcial" };
    let motivo = if app.dev_motivo.trim().is_empty() { "Devolución en mostrador".into() } else { app.dev_motivo.trim().to_string() };
    let dev = Devolucion {
        folio_devolucion: folio_dev.clone(),
        folio_venta: folio_venta.clone(),
        fecha: fecha.clone(), hora: hora.clone(),
        tipo_devolucion: tipo.into(),
        motivo: motivo.clone(),
        total_reembolsado: total_reemb,
        autorizado_por: resp.clone(),
        estado: "Aplicada".into(),
    };
    let estado_vta = if total_ticket { "Devuelta Total" } else { "Devolución Parcial" };
    if let Err(e) = db::registrar_devolucion_completa(&dev, &detalles_dev, &movs, estado_vta) {
        app.mostrar_alerta("Error", &e);
        return;
    }
    app.dev_comprobante = format!(
        "==========================================\n       COMPROBANTE DE DEVOLUCIÓN\n==========================================\nFolio Dev. : {}\nVenta Ref. : {}\nFecha      : {} {}\nTipo       : {}\nAutorizó   : {}\nMotivo     : {}\n------------------------------------------\nREEMBOLSADO: ${:.2} MXN\n==========================================",
        folio_dev, folio_venta, fecha, hora, tipo, resp, motivo, total_reemb
    );
    app.recargar_datos_bd();
}

// =========================================================================
// 5. PANEL DE REPORTES (F5)
// =========================================================================

pub fn render_reportes(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Reporte Oficial POS:").strong());
            egui::ComboBox::from_id_salt("combo_rep_tipo").width(260.0).selected_text(&app.rep_tipo).show_ui(ui, |ui| {
                for t in ["Ventas", "Inventario", "Devoluciones", "Resumen Ejecutivo"] {
                    ui.selectable_value(&mut app.rep_tipo, t.to_string(), t);
                }
            });
            if ui_kit::boton_primario(ui, tema, "📊 Generar Vista Previa").clicked() {
                app.rep_contenido = services::generar_reporte_texto(&app.rep_tipo, &app.nombre_tienda, &app.productos, &app.ventas, &app.devoluciones, &app.categorias);
            }
            if ui_kit::boton_exito(ui, "📄 Exportar HTML Imprimible...").clicked() {
                match services::exportar_reporte_archivo(&app.rep_tipo, &app.rep_contenido) {
                    Ok(p) => app.mostrar_alerta("Reporte Exportado", &format!("Guardado en:\n{}", p.display())),
                    Err(e) => app.mostrar_alerta("Error", &e.to_string()),
                }
            }
        });
    });

    ui.add_space(6.0);
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Vista previa: {} | Tamaño texto: {:.0}px", app.rep_tipo, app.rep_font_size)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui_kit::boton_secundario(ui, tema, "🔍 +").clicked() {
                    app.rep_font_size = (app.rep_font_size + 1.5).min(20.0);
                }
                if ui_kit::boton_secundario(ui, tema, "🔍 -").clicked() {
                    app.rep_font_size = (app.rep_font_size - 1.5).max(10.0);
                }
            });
        });
    });

    ui.add_space(6.0);
    egui::Frame::new()
        .fill(if tema.es_oscuro { tema.card_alt } else { Color32::from_rgb(0xcb, 0xd5, 0xe1) })
        .inner_margin(16.0)
        .show(ui, |ui| {
            ScrollArea::vertical().id_salt("scroll_rep_paper").show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    egui::Frame::new()
                        .fill(tema.card)
                        .stroke(Stroke::new(1.0_f32, tema.border))
                        .inner_margin(20.0)
                        .show(ui, |ui| {
                            ui.set_min_width(760.0);
                            ui.label(RichText::new(&app.rep_contenido).monospace().size(app.rep_font_size));
                        });
                });
            });
        });
}

// =========================================================================
// 6. PANEL DE INTELIGENCIA ARTIFICIAL (F6)
// =========================================================================

pub fn render_ia(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Funciones Inteligentes:").strong());
            if ui_kit::boton_primario(ui, tema, "📦 Reabastecimiento Sugerido").clicked() {
                app.ia_salida = services::generar_plan_reabastecimiento_ia(&app.productos, &app.detalles_venta);
            }
            if ui_kit::boton_primario(ui, tema, "📈 Análisis y Demanda").clicked() {
                app.ia_salida = services::generar_analisis_ventas_ia(&app.productos, &app.ventas, &app.detalles_venta);
            }
            if ui_kit::boton_exito(ui, "📋 Resumen Ejecutivo Automático").clicked() {
                app.ia_salida = services::generar_resumen_ejecutivo_ia(&app.productos, &app.ventas, &app.devoluciones, &app.categorias);
            }
            if ui_kit::boton_secundario(ui, tema, "🛒 Recomendación de Compra").clicked() {
                app.ia_salida = services::recomendar_para_carrito(&app.productos, &app.venta_carrito);
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("API Key Google Gemini (Opcional):");
            ui.add(egui::TextEdit::singleline(&mut app.ia_api_key).password(true).hint_text("Opcional: si se deja vacío opera 100% con el Motor IA Local.").desired_width(f32::INFINITY));
        });
    });

    ui.add_space(6.0);
    ui.label(RichText::new("Consola de Diagnóstico y Asesoría Empresarial Inteligente:").strong());
    let out_h = (ui.available_height() - 62.0).max(160.0);
    ui_kit::panel_caja(ui, tema, |ui| {
        ScrollArea::vertical().id_salt("scroll_ia_console").max_height(out_h).show(ui, |ui| {
            ui.set_min_height(out_h - 6.0);
            ui.set_width(ui.available_width());
            ui.label(RichText::new(&app.ia_salida).monospace().size(12.5));
        });
    });

    ui.add_space(6.0);
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("✦ Chat Empresarial:").strong());
            let r = ui.add(egui::TextEdit::singleline(&mut app.ia_pregunta).hint_text("Escriba su consulta (ej. ¿Qué productos tienen stock bajo?, ¿Cuánto llevamos vendido hoy?)...").desired_width(ui.available_width() - 155.0));
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if ui_kit::boton_exito(ui, "Enviar Consulta ➔").clicked() || enter {
                app.ia_salida = services::responder_consulta_ia(&app.ia_pregunta, &app.productos, &app.ventas, &app.detalles_venta, &app.devoluciones, &app.categorias);
            }
        });
    });
}

// =========================================================================
// 7. PANEL REORGANIZADO: CORTE DE CAJA Y TABLERO OPERATIVO (F7)
// =========================================================================

pub fn render_corte(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    let hoy = Local::now().format("%Y-%m-%d").to_string();
    let ventas_hoy: Vec<Venta> = app.ventas.iter().filter(|v| v.fecha == hoy).cloned().collect();
    let z = services::sin_cero_neg;
    let total_hoy = z(ventas_hoy.iter().map(|v| v.total).sum());
    let efectivo_hoy = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Efectivo")).map(|v| v.total).sum());
    let tarjeta_hoy = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Tarjeta")).map(|v| v.total).sum());
    let transf_hoy = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Transferencia")).map(|v| v.total).sum());
    let dev_hoy = z(app.devoluciones.iter().filter(|d| d.fecha == hoy).map(|d| d.total_reembolsado).sum());
    let esperado_caja = z(app.fondo_caja_inicial + efectivo_hoy - dev_hoy);
    let ingresos_netos = z(app.ventas.iter().map(|v| v.total).sum::<f64>() - app.devoluciones.iter().map(|d| d.total_reembolsado).sum::<f64>());
    let prod_activos = app.productos.iter().filter(|p| p.esta_activo()).count();
    let alertas_stock = app.productos.iter().filter(|p| p.tiene_bajo_stock()).count();
    let puede_fondo = app.usuario_actual.as_ref().map(|u| u.puede_editar_fondo_caja()).unwrap_or(false);

    // Encabezado del Corte
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Corte de Caja y Tablero Operativo").size(19.0).strong().color(tema.text));
                let cajero_nom = app.usuario_actual.as_ref().map(|u| u.nombre_completo.as_str()).unwrap_or("—");
                ui.label(RichText::new(format!("Cajero en turno: {}", cajero_nom)).size(13.0).color(tema.muted));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui_kit::boton_primario(ui, tema, "📄 Generar Corte del Día").clicked() {
                    app.regenerar_resumen_corte();
                    app.mostrar_alerta("Corte del Día", "Resumen de corte actualizado correctamente.");
                }
                if ui_kit::boton_secundario(ui, tema, "🔄 Actualizar").clicked() {
                    app.recargar_datos_bd();
                }
                if ui.add_enabled(puede_fondo, egui::Button::new("Guardar Fondo")).clicked() {
                    if let Ok(v) = app.corte_fondo_input.trim().parse::<f64>() {
                        if v >= 0.0 {
                            app.fondo_caja_inicial = v;
                            let fmt = format!("{:.2}", v);
                            app.corte_fondo_input = fmt.clone();
                            let _ = db::guardar_configuracion("FONDO_CAJA_INICIAL", &fmt);
                            app.regenerar_resumen_corte();
                        }
                    }
                }
                ui.add_enabled(puede_fondo, egui::TextEdit::singleline(&mut app.corte_fondo_input).desired_width(85.0));
                ui.label(RichText::new("Fondo Inicial ($):").strong());
            });
        });
    });

    ui.add_space(10.0);
    // 4 KPIs Principales
    ui.columns(4, |c| {
        ui_kit::tarjeta_kpi(&mut c[0], tema, "CATÁLOGO ACTIVO", &format!("{} Activos", prod_activos), tema.accent);
        ui_kit::tarjeta_kpi(&mut c[1], tema, "ALERTAS BAJO STOCK", &format!("{} Críticos", alertas_stock), Color32::from_rgb(0xdc, 0x26, 0x26));
        ui_kit::tarjeta_kpi(&mut c[2], tema, "VENTAS DE HOY", &format!("${:.2} MXN", total_hoy), Color32::from_rgb(0x16, 0xa3, 0x4a));
        ui_kit::tarjeta_kpi(&mut c[3], tema, "INGRESOS NETOS ACUMULADOS", &format!("${:.2} MXN", ingresos_netos), tema.text);
    });

    ui.add_space(10.0);
    let total_w = ui.available_width();
    let right_w = 415.0_f32.min(total_w * 0.36);
    let left_w = (total_w - right_w - 12.0).max(460.0);
    let avail_h = ui.available_height();

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(left_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.label(RichText::new("Balance de Caja (Jornada de Hoy)").size(14.0).strong().color(tema.accent));
                    ui.add_space(4.0);
                    ui.columns(4, |c| {
                        mini_card(&mut c[0], tema, "Tickets Hoy", &ventas_hoy.len().to_string(), tema.text);
                        mini_card(&mut c[1], tema, "Fondo Inicial", &format!("${:.2}", app.fondo_caja_inicial), tema.text);
                        mini_card(&mut c[2], tema, "Ventas Efectivo", &format!("${:.2}", efectivo_hoy), Color32::from_rgb(0x16, 0xa3, 0x4a));
                        mini_card(&mut c[3], tema, "Ventas Tarjeta", &format!("${:.2}", tarjeta_hoy), Color32::from_rgb(0x25, 0x63, 0xeb));
                    });
                    ui.add_space(6.0);
                    ui.columns(4, |c| {
                        mini_card(&mut c[0], tema, "Transferencias", &format!("${:.2}", transf_hoy), tema.text);
                        mini_card(&mut c[1], tema, "Devoluciones Hoy", &format!("-${:.2}", dev_hoy), Color32::from_rgb(0xdc, 0x26, 0x26));
                        mini_card(&mut c[2], tema, "Efectivo Esperado Caja", &format!("${:.2}", esperado_caja), Color32::from_rgb(0x0e, 0xa5, 0xe9));
                        egui::Frame::new().fill(tema.lcd_bg).corner_radius(CornerRadius::same(6)).inner_margin(8.0).show(&mut c[3], |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("Neto del Día").size(11.0).strong().color(Color32::from_rgb(0x94, 0xa3, 0xb8)));
                                ui.label(RichText::new(format!("${:.2}", z(total_hoy - dev_hoy))).size(17.0).strong().color(Color32::from_rgb(0x4a, 0xde, 0x80)));
                            });
                        });
                    });
                });

                ui.add_space(8.0);
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.label(RichText::new("Tickets Cobrados en la Jornada de Hoy").size(13.5).strong().color(tema.accent));
                    let th = (avail_h - 255.0).max(110.0);
                    ui_kit::tabla_frame_h(ui, tema, th + 24.0, |ui| {
                        TableBuilder::new(ui)
                            .id_salt("tbl_ventas_corte")
                            .max_scroll_height(th).min_scrolled_height(th)
                            .column(Column::initial(105.0)).column(Column::initial(65.0)).column(Column::initial(105.0))
                            .column(Column::remainder()).column(Column::initial(80.0)).column(Column::initial(75.0)).column(Column::initial(85.0))
                            .header(24.0, |mut h| {
                                for t in ["Folio", "Hora", "Cajero", "Cliente", "Pago", "Total ($)", "Estado"] {
                                    h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                                }
                            })
                            .body(|body| {
                                body.rows(22.0, ventas_hoy.len(), |mut row| {
                                    let idx = row.index();
                                    let v = &ventas_hoy[idx];
                                    for t in [v.folio_venta.clone(), v.hora.clone(), v.cajero.clone(), v.cliente.clone(), v.metodo_pago.clone(), format!("${:.2}", v.total), v.estado.clone()] {
                                        row.col(|ui| {
                                            let fg = ui_kit::fila_tabla_bg(ui, tema, idx, false);
                                            ui.label(RichText::new(t).color(fg).size(11.5));
                                        });
                                    }
                                });
                            });
                    });
                });
            });
        });

        ui.allocate_ui_with_layout(Vec2::new(right_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.label(RichText::new("Resumen Imprimible de Corte de Caja").size(13.5).strong().color(tema.accent));
                    let rh = (avail_h - 235.0).max(130.0);
                    ScrollArea::vertical().id_salt("scroll_corte_res").max_height(rh).show(ui, |ui| {
                        ui.set_min_height(rh - 6.0);
                        ui.label(RichText::new(&app.corte_resumen).monospace().size(11.5));
                    });
                });
                ui.add_space(8.0);
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.label(RichText::new("Accesos Directos del Sistema").size(13.5).strong().color(tema.accent));
                    ui.add_space(4.0);
                    let u = app.usuario_actual.clone();
                    let puede = |f: fn(&UsuarioPOS) -> bool| u.as_ref().map(f).unwrap_or(false);
                    ui.columns(2, |c| {
                        if c[0].add_enabled(puede(|x| x.puede_ventas()), egui::Button::new(RichText::new("F1 · Caja POS").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0x16, 0xa3, 0x4a)).min_size(Vec2::new(c[0].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Ventas;
                        }
                        if c[1].add_enabled(puede(|x| x.puede_productos()), egui::Button::new(RichText::new("F2 · Productos").strong().color(Color32::WHITE)).fill(tema.accent).min_size(Vec2::new(c[1].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Productos;
                        }
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |c| {
                        if c[0].add_enabled(puede(|x| x.puede_inventario()), egui::Button::new(RichText::new("F3 · Inventario").strong().color(Color32::WHITE)).fill(tema.accent).min_size(Vec2::new(c[0].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Inventario;
                        }
                        if c[1].add_enabled(puede(|x| x.puede_devoluciones()), egui::Button::new(RichText::new("F4 · Devoluciones").strong().color(tema.text)).fill(tema.card_alt).min_size(Vec2::new(c[1].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Devoluciones;
                        }
                    });
                    ui.add_space(4.0);
                    ui.columns(2, |c| {
                        if c[0].add_enabled(puede(|x| x.puede_reportes()), egui::Button::new(RichText::new("F5 · Reportes").strong().color(Color32::WHITE)).fill(tema.accent).min_size(Vec2::new(c[0].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Reportes;
                        }
                        if c[1].add_enabled(puede(|x| x.puede_ia()), egui::Button::new(RichText::new("F6 · Asistente IA").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0x16, 0xa3, 0x4a)).min_size(Vec2::new(c[1].available_width(), 28.0))).clicked() {
                            app.panel = Panel::Ia;
                        }
                    });
                    ui.add_space(4.0);
                    if ui.add_enabled(puede(|x| x.puede_admin()), egui::Button::new(RichText::new("F8 · Cajeros y Paleta de Colores").strong().color(tema.accent)).fill(tema.card).stroke(Stroke::new(1.0_f32, tema.accent)).min_size(Vec2::new(ui.available_width(), 28.0))).clicked() {
                        app.panel = Panel::Admin;
                    }
                });
            });
        });
    });
}

fn mini_card(ui: &mut egui::Ui, tema: ColoresTema, titulo: &str, valor: &str, color_val: Color32) {
    ui_kit::caja_sub(ui, tema, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(titulo).size(11.0).color(tema.muted));
        ui.label(RichText::new(valor).size(16.5).strong().color(color_val));
    });
}

// =========================================================================
// 8. PANEL DE ADMINISTRACIÓN: CAJEROS, PERMISOS Y PALETA DE COLORES (F8)
// =========================================================================

pub fn render_admin(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.horizontal(|ui| {
        for (idx, lbl) in [
            (0, "👥 Cajeros, Administrador y Permisos (estilo eleventa)"),
            (1, "🎨 Paleta de Colores y Datos del Negocio"),
        ] {
            let act = app.admin_tab == idx;
            let bg = if act { tema.accent } else { tema.card };
            let fg = if act { Color32::WHITE } else { tema.text };
            if ui.add(egui::Button::new(RichText::new(lbl).strong().color(fg)).fill(bg).stroke(Stroke::new(1.0_f32, tema.border))).clicked() {
                app.admin_tab = idx;
            }
        }
    });
    ui.add_space(8.0);

    if app.admin_tab == 0 {
        render_admin_tab_usuarios(app, ui, tema);
    } else {
        render_admin_tab_paletas(app, ui, tema);
    }
}

fn render_admin_tab_usuarios(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    let total_w = ui.available_width();
    let left_w = 430.0_f32.min(total_w * 0.40);
    let right_w = (total_w - left_w - 12.0).max(400.0);
    let avail_h = ui.available_height();

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(left_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.label(RichText::new("Alta y Permisos de Usuario").size(15.0).strong().color(tema.accent));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("ID:");
                    ui.add(egui::TextEdit::singleline(&mut app.usr_id).desired_width(95.0));
                    ui.add_space(10.0);
                    ui.label("Rol:");
                    egui::ComboBox::from_id_salt("combo_rol_usr2").width(140.0).selected_text(&app.usr_rol).show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.usr_rol, "Cajero".to_string(), "Cajero");
                        ui.selectable_value(&mut app.usr_rol, "Administrador".to_string(), "Administrador");
                    });
                });
                ui.add_space(4.0);
                egui::Grid::new("grid_usr_admin2").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label("Nombre:");
                    ui.add(egui::TextEdit::singleline(&mut app.usr_nombre).hint_text("Nombre completo del cajero").desired_width(290.0));
                    ui.end_row();
                    ui.label("Usuario:");
                    ui.add(egui::TextEdit::singleline(&mut app.usr_usuario).hint_text("Nombre de acceso (sin espacios)").desired_width(290.0));
                    ui.end_row();
                    ui.label("Clave/PIN:");
                    ui.add(egui::TextEdit::singleline(&mut app.usr_clave).password(true).hint_text("Vacío al modificar = conservar").desired_width(290.0));
                    ui.end_row();
                });

                ui.add_space(6.0);
                ui_kit::caja_sub(ui, tema, |ui| {
                    ui.label(RichText::new("Permisos Asignados al Cajero:").strong());
                    egui::Grid::new("grid_perms").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                        ui.checkbox(&mut app.usr_perm_ventas, "F1 · Ventas y Cobro en Caja");
                        ui.checkbox(&mut app.usr_perm_descuento, "F9 · Aplicar Descuentos");
                        ui.end_row();
                        ui.checkbox(&mut app.usr_perm_productos, "F2 · Catálogo / Productos");
                        ui.checkbox(&mut app.usr_perm_inventario, "F3 · Inventario y Ajustes");
                        ui.end_row();
                        ui.checkbox(&mut app.usr_perm_devoluciones, "F4 · Devoluciones");
                        ui.checkbox(&mut app.usr_perm_reportes, "F5 · Reportes");
                        ui.end_row();
                        ui.checkbox(&mut app.usr_perm_ia, "F6 · Asistente IA");
                        ui.checkbox(&mut app.usr_perm_corte, "F7 · Corte y Tablero");
                        ui.end_row();
                        ui.checkbox(&mut app.usr_perm_baja_productos, "Dar de baja productos");
                        ui.checkbox(&mut app.usr_perm_editar_fondo_caja, "Alterar fondo de caja");
                        ui.end_row();
                    });
                    ui.checkbox(&mut app.usr_perm_admin, "F8 · Administrar Cajeros y Sistema");
                });

                ui.add_space(8.0);
                let bw = ((ui.available_width() - 6.0) * 0.5).max(80.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Crear Usuario").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0x16, 0xa3, 0x4a))).clicked() {
                        guardar_usuario(app, false);
                    }
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Guardar Cambios").strong().color(Color32::WHITE)).fill(tema.accent)).clicked() {
                        guardar_usuario(app, true);
                    }
                });
                ui.add_space(5.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Activar / Desactivar").strong().color(Color32::WHITE)).fill(Color32::from_rgb(0xdc, 0x26, 0x26))).clicked() {
                        if let Some(id) = app.usr_sel_id.clone() {
                            if let Some(mut u) = app.usuarios.iter().find(|x| x.id_usuario == id).cloned() {
                                u.estado = if u.esta_activo() { "Inactivo".into() } else { "Activo".into() };
                                let _ = db::actualizar_usuario(&u);
                                app.recargar_datos_bd();
                            }
                        }
                    }
                    if ui.add_sized([bw, 30.0], egui::Button::new(RichText::new("Nuevo / Limpiar").strong().color(tema.text)).fill(tema.card_alt).stroke(Stroke::new(1.0_f32, tema.border))).clicked() {
                        app.usr_sel_id = None;
                        app.usr_id = format!("USR-{:02}", app.usuarios.len() + 1);
                        app.usr_usuario.clear(); app.usr_nombre.clear(); app.usr_clave.clear();
                    }
                });
            });
        });

        ui.allocate_ui_with_layout(Vec2::new(right_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.label(RichText::new("Cajeros y Administradores Registrados").size(15.0).strong().color(tema.accent));
                let th = (avail_h - 60.0).max(200.0);
                ui_kit::tabla_frame_h(ui, tema, th + 26.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_usuarios_admin")
                        .max_scroll_height(th).min_scrolled_height(th)
                        .column(Column::initial(65.0)).column(Column::initial(90.0)).column(Column::initial(155.0))
                        .column(Column::initial(95.0)).column(Column::remainder()).column(Column::initial(70.0))
                        .header(26.0, |mut h| {
                            for t in ["ID", "Usuario", "Nombre Completo", "Rol", "Permisos Activos", "Estado"] {
                                h.col(|ui| { ui_kit::header_tabla_frame(ui, tema); ui_kit::header_celda(ui, t); });
                            }
                        })
                        .body(|body| {
                            body.rows(24.0, app.usuarios.len(), |mut row| {
                                let idx = row.index();
                                let u = app.usuarios[idx].clone();
                                let sel = app.usr_sel_id.as_deref() == Some(&u.id_usuario);
                                let perms = u.permisos_resumen();
                                for t in [&u.id_usuario, &u.usuario, &u.nombre_completo, &u.rol, &perms, &u.estado] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui.add(egui::Label::new(RichText::new(t).color(fg).size(11.5)).sense(egui::Sense::click())).clicked() {
                                            app.usr_sel_id = Some(u.id_usuario.clone());
                                            app.usr_id = u.id_usuario.clone();
                                            app.usr_usuario = u.usuario.clone();
                                            app.usr_nombre = u.nombre_completo.clone();
                                            app.usr_clave.clear();
                                            app.usr_rol = u.rol.clone();
                                            app.usr_perm_ventas = u.perm_ventas;
                                            app.usr_perm_descuento = u.perm_descuento;
                                            app.usr_perm_productos = u.perm_productos;
                                            app.usr_perm_inventario = u.perm_inventario;
                                            app.usr_perm_devoluciones = u.perm_devoluciones;
                                            app.usr_perm_reportes = u.perm_reportes;
                                            app.usr_perm_ia = u.perm_ia;
                                            app.usr_perm_corte = u.perm_corte;
                                            app.usr_perm_admin = u.perm_admin;
                                            app.usr_perm_baja_productos = u.perm_baja_productos;
                                            app.usr_perm_editar_fondo_caja = u.perm_editar_fondo_caja;
                                        }
                                    });
                                }
                            });
                        });
                });
            });
        });
    });
}

fn render_admin_tab_paletas(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Nombre del Minisúper / Tienda:").strong());
            ui.add(egui::TextEdit::singleline(&mut app.admin_nombre_tienda_input).desired_width(300.0));
            if ui_kit::boton_exito(ui, "Guardar Nombre").clicked() {
                let n = app.admin_nombre_tienda_input.trim().to_string();
                if !n.is_empty() {
                    app.nombre_tienda = n.clone();
                    let _ = db::guardar_configuracion("NOMBRE_NEGOCIO", &n);
                    app.regenerar_resumen_corte();
                    app.mostrar_alerta("Nombre Guardado", &n);
                }
            }
            ui.separator();
            ui.label(RichText::new("Comisión Tarjeta (%):").strong());
            ui.add(egui::TextEdit::singleline(&mut app.admin_comision_tarjeta_input).hint_text("0 = nada").desired_width(75.0));
            if ui_kit::boton_primario(ui, tema, "Guardar Comisión").clicked() {
                let raw = app.admin_comision_tarjeta_input.trim();
                let val = if raw.is_empty() { Ok(0.0) } else { raw.parse::<f64>() };
                match val {
                    Ok(v) if v >= 0.0 && v.is_finite() => {
                        app.comision_tarjeta_pct = v;
                        let fmt = format!("{:.2}", v);
                        app.admin_comision_tarjeta_input = fmt.clone();
                        let _ = db::guardar_configuracion("COMISION_TARJETA_PCT", &fmt);
                        app.mostrar_alerta("Comisión Guardada", &format!("Comisión por pago con tarjeta: {}% (0 = sin comisión).", fmt));
                    }
                    _ => app.mostrar_alerta("Valor inválido", "Ingrese un porcentaje >= 0."),
                }
            }
        });
    });

    ui.add_space(10.0);
    ui_kit::panel_caja(ui, tema, |ui| {
        ui.label(RichText::new("Personalización Visual del Punto de Venta").size(19.0).strong().color(tema.text));
        ui.label(RichText::new(format!("Paleta activa: {}", app.paleta.nombre_amigable())).strong().color(tema.accent));
        ui.label(RichText::new("Elija una paleta para cambiar los colores de todo el sistema al instante. La preferencia se guarda automáticamente.").size(13.0).color(tema.muted));
    });

    ui.add_space(10.0);
    let specs = [
        (PaletaColores::EleventaAzul, Color32::from_rgb(0x1b, 0x6c, 0xa8), "eleventa Clásico", "Azul corporativo y fondo claro de alto contraste.", "Aplicar Azul"),
        (PaletaColores::EsmeraldaTienda, Color32::from_rgb(0x05, 0x96, 0x69), "Verde Esmeralda", "Tonos verdes frescos ideales para minisúper y abarrotes.", "Aplicar Esmeralda"),
        (PaletaColores::GrafitoOscuro, Color32::from_rgb(0x02, 0x84, 0xc7), "Modo Oscuro Pro", "Tema nocturno grafito y cian para descansar la vista.", "Aplicar Oscuro"),
        (PaletaColores::TerracotaCalido, Color32::from_rgb(0xea, 0x58, 0x0c), "Retail Cálido", "Terracota y naranja cálido de alta energía comercial.", "Aplicar Naranja"),
        (PaletaColores::IndigoEjecutivo, Color32::from_rgb(0x4f, 0x46, 0xe5), "Índigo Ejecutivo", "Morado índigo moderno y limpio para administración.", "Aplicar Índigo"),
    ];
    ui.columns(5, |cols| {
        for (i, (pal, swatch, titulo, desc, btn_txt)) in specs.into_iter().enumerate() {
            ui_kit::panel_caja(&mut cols[i], tema, |ui| {
                egui::Frame::new().fill(swatch).corner_radius(CornerRadius::same(6)).inner_margin(16.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label("");
                });
                ui.add_space(6.0);
                ui.label(RichText::new(titulo).size(14.0).strong());
                ui.label(RichText::new(desc).size(12.0).color(tema.muted));
                ui.add_space(8.0);
                if ui.add_sized([ui.available_width(), 30.0], egui::Button::new(RichText::new(btn_txt).strong().color(Color32::WHITE)).fill(swatch)).clicked() {
                    app.paleta = pal;
                    let _ = db::guardar_configuracion("PALETA_COLORES", pal.clave());
                }
            });
        }
    });
}

fn guardar_usuario(app: &mut PosApp, es_edicion: bool) {
    let usr = app.usr_usuario.trim().replace(' ', "");
    let nom = app.usr_nombre.trim().to_string();
    if usr.is_empty() || nom.is_empty() {
        app.mostrar_alerta("Campos requeridos", "Ingrese Usuario y Nombre Completo.");
        return;
    }
    let es_admin = app.usr_rol.eq_ignore_ascii_case("Administrador");
    if es_edicion {
        let Some(id) = app.usr_sel_id.clone() else {
            app.mostrar_alerta("Seleccione usuario", "Seleccione un usuario de la tabla para actualizar.");
            return;
        };
        let hash_actual = app.usuarios.iter().find(|u| u.id_usuario == id).map(|u| u.clave_hash.clone()).unwrap_or_default();
        let clave_hash = if app.usr_clave.is_empty() { hash_actual } else { UsuarioPOS::hash_clave(&app.usr_clave) };
        let u = UsuarioPOS {
            id_usuario: id,
            usuario: usr,
            nombre_completo: nom,
            clave_hash,
            rol: app.usr_rol.clone(),
            perm_ventas: es_admin || app.usr_perm_ventas,
            perm_descuento: es_admin || app.usr_perm_descuento,
            perm_productos: es_admin || app.usr_perm_productos,
            perm_inventario: es_admin || app.usr_perm_inventario,
            perm_devoluciones: es_admin || app.usr_perm_devoluciones,
            perm_reportes: es_admin || app.usr_perm_reportes,
            perm_ia: es_admin || app.usr_perm_ia,
            perm_corte: es_admin || app.usr_perm_corte,
            perm_admin: es_admin || app.usr_perm_admin,
            perm_baja_productos: es_admin || app.usr_perm_baja_productos,
            perm_editar_fondo_caja: es_admin || app.usr_perm_editar_fondo_caja,
            estado: "Activo".to_string(),
        };
        let _ = db::actualizar_usuario(&u);
    } else {
        if app.usr_clave.is_empty() {
            app.mostrar_alerta("Contraseña requerida", "Ingrese una contraseña/PIN para el nuevo usuario.");
            return;
        }
        let id = if app.usr_id.trim().is_empty() { format!("USR-{:02}", app.usuarios.len() + 1) } else { app.usr_id.trim().to_string() };
        let u = UsuarioPOS {
            id_usuario: id,
            usuario: usr,
            nombre_completo: nom,
            clave_hash: UsuarioPOS::hash_clave(&app.usr_clave),
            rol: app.usr_rol.clone(),
            perm_ventas: es_admin || app.usr_perm_ventas,
            perm_descuento: es_admin || app.usr_perm_descuento,
            perm_productos: es_admin || app.usr_perm_productos,
            perm_inventario: es_admin || app.usr_perm_inventario,
            perm_devoluciones: es_admin || app.usr_perm_devoluciones,
            perm_reportes: es_admin || app.usr_perm_reportes,
            perm_ia: es_admin || app.usr_perm_ia,
            perm_corte: es_admin || app.usr_perm_corte,
            perm_admin: es_admin || app.usr_perm_admin,
            perm_baja_productos: es_admin || app.usr_perm_baja_productos,
            perm_editar_fondo_caja: es_admin || app.usr_perm_editar_fondo_caja,
            estado: "Activo".to_string(),
        };
        if let Err(e) = db::insertar_usuario(&u) {
            app.mostrar_alerta("Error", &e);
            return;
        }
    }
    app.usr_clave.clear();
    app.recargar_datos_bd();
    app.mostrar_alerta("Usuario Guardado", "Permisos y usuario guardados en Access.");
}
