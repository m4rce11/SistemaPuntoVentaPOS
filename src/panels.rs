use crate::app::{Panel, PosApp};
use crate::db;
use crate::models::{ColoresTema, DetalleVenta, MovimientoInventario, Producto, UsuarioPOS, Venta};
use crate::services;
use crate::ui_kit;
use chrono::Local;
use eframe::egui::{self, Color32, CornerRadius, Key, RichText, ScrollArea, Stroke, Vec2};
use egui_extras::{Column, TableBuilder};

pub fn render_setup(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            egui::Frame::new()
                .fill(tema.card)
                .stroke(Stroke::new(1.5_f32, tema.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(30, 26))
                .show(ui, |ui| {
                    ui.set_max_width(940.0);
                    ui.label(RichText::new("ASISTENTE DE CONFIGURACIÓN INICIAL — PUNTO DE VENTA").size(19.0).strong().color(tema.text));
                    ui.label(RichText::new("Configure por única vez el nombre de su negocio, el Administrador y sus Cajeros. Estos datos quedarán guardados permanentemente.").size(13.0).color(tema.muted));
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    ui.columns(2, |cols| {
                        // Izquierda: Negocio + Administrador
                        cols[0].vertical(|ui| {
                            ui_kit::caja_sub(ui, tema, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("1. Datos de tu Minisúper o Tienda").size(14.0).strong().color(tema.accent));
                                ui.add_space(4.0);
                                ui.label(RichText::new("Nombre comercial del negocio:").strong());
                                ui.add(egui::TextEdit::singleline(&mut app.setup_tienda).hint_text("Ej. Minisúper Navarro / Abarrotes La Esquina").desired_width(f32::INFINITY));
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Fondo inicial ($):").strong());
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_fondo).desired_width(85.0));
                                    ui.label(RichText::new("Comisión tarjeta (%):").strong());
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_comision_tarjeta).hint_text("0").desired_width(60.0));
                                });
                                ui.label(RichText::new("Comisión tarjeta opcional: 0 = sin comisión (solo aplica al pagar con Tarjeta).").size(11.0).color(tema.muted));
                            });

                            ui.add_space(10.0);
                            ui_kit::caja_sub(ui, tema, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("2. Cuenta del Administrador (Acceso Total)").size(14.0).strong().color(tema.accent));
                                ui.add_space(4.0);
                                egui::Grid::new("grid_setup_admin").num_columns(2).spacing([8.0, 7.0]).show(ui, |ui| {
                                    ui.label("Nombre completo:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_admin_nombre).hint_text("Ej. Juan Navarro").desired_width(230.0));
                                    ui.end_row();
                                    ui.label("Usuario de acceso:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_admin_usuario).hint_text("Ej. admin").desired_width(230.0));
                                    ui.end_row();
                                    ui.label("Contraseña / PIN:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_admin_clave).password(true).hint_text("Cree una contraseña o PIN").desired_width(230.0));
                                    ui.end_row();
                                    ui.label("Confirmar clave:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_admin_confirmar).password(true).hint_text("Repita la contraseña").desired_width(230.0));
                                    ui.end_row();
                                });
                            });
                        });

                        // Derecha: Cajeros iniciales
                        cols[1].vertical(|ui| {
                            ui_kit::caja_sub(ui, tema, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new("3. Cajeros del Punto de Venta (Opcional agregar varios)").size(14.0).strong().color(tema.accent));
                                ui.add_space(4.0);
                                egui::Grid::new("grid_setup_caj").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                                    ui.label("Nombre del cajero:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_caj_nombre).hint_text("Ej. María López").desired_width(240.0));
                                    ui.end_row();
                                    ui.label("Usuario:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_caj_usuario).hint_text("Ej. cajero1 o maria").desired_width(240.0));
                                    ui.end_row();
                                    ui.label("Contraseña / PIN:");
                                    ui.add(egui::TextEdit::singleline(&mut app.setup_caj_clave).password(true).hint_text("Contraseña o PIN del cajero").desired_width(240.0));
                                    ui.end_row();
                                });

                                ui.add_space(4.0);
                                ui.label(RichText::new("Incluye: Ventas, Productos/Precios, Inventario, Devoluciones, Corte, Reportes e IA.").size(11.5).strong());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("Restringidos (opcional):").size(11.5));
                                    ui.checkbox(&mut app.setup_caj_baja_prod, "Dar de baja productos");
                                    ui.checkbox(&mut app.setup_caj_fondo_caja, "Alterar fondo de caja");
                                });

                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    if ui_kit::boton_primario(ui, tema, "➕ Agregar Cajero a la Lista").clicked() {
                                        agregar_cajero_setup(app);
                                    }
                                    if ui_kit::boton_peligro(ui, "Quitar Seleccionado", app.setup_cajero_sel.is_some()).clicked() {
                                        if let Some(idx) = app.setup_cajero_sel.take() {
                                            if idx < app.setup_cajeros_borrador.len() {
                                                app.setup_cajeros_borrador.remove(idx);
                                            }
                                        }
                                    }
                                });

                                ui.add_space(6.0);
                                ui_kit::tabla_frame_h(ui, tema, 179.0, |ui| {
                                    TableBuilder::new(ui)
                                        .id_salt("tbl_setup_caj")
                                        .max_scroll_height(155.0)
                                        .column(Column::initial(95.0).resizable(true))
                                        .column(Column::initial(145.0).resizable(true))
                                        .column(Column::remainder())
                                        .header(24.0, |mut h| {
                                            for title in ["Usuario", "Nombre del Cajero", "Permisos"] {
                                                h.col(|ui| {
                                                    ui_kit::header_tabla_frame(ui, tema);
                                                    ui_kit::header_celda(ui, title);
                                                });
                                            }
                                        })
                                        .body(|body| {
                                            body.rows(22.0, app.setup_cajeros_borrador.len(), |mut row| {
                                                let idx = row.index();
                                                let c = &app.setup_cajeros_borrador[idx];
                                                let sel = app.setup_cajero_sel == Some(idx);
                                                let perms = c.permisos_resumen();
                                                for text in [c.usuario.as_str(), c.nombre_completo.as_str(), perms.as_str()] {
                                                    row.col(|ui| {
                                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                                        if ui_kit::celda_tabla_click(ui, text, fg, 12.0).clicked() {
                                                            app.setup_cajero_sel = Some(idx);
                                                        }
                                                    });
                                                }
                                            });
                                        });
                                });
                            });
                        });
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new(&app.setup_mensaje).strong().color(tema.accent));
                    ui.add_space(6.0);
                    if ui_kit::boton_cobrar_eleventa(ui, "✔ GUARDAR CONFIGURACIÓN INICIAL Y ABRIR POS").clicked() {
                        finalizar_setup(app);
                    }
                });
        });
    });
}

fn agregar_cajero_setup(app: &mut PosApp) -> bool {
    let nom = app.setup_caj_nombre.trim().to_string();
    let usr = app.setup_caj_usuario.trim().replace(' ', "");
    let clv = app.setup_caj_clave.clone();
    let adm = app.setup_admin_usuario.trim().replace(' ', "");

    if nom.is_empty() || usr.is_empty() || clv.is_empty() {
        app.setup_mensaje = "⚠ Para agregar un cajero ingrese Nombre, Usuario y Contraseña/PIN.".to_string();
        return false;
    }
    if !adm.is_empty() && usr.eq_ignore_ascii_case(&adm) {
        app.setup_mensaje = "⚠ El usuario del cajero no puede ser igual al usuario del Administrador.".to_string();
        return false;
    }
    if app.setup_cajeros_borrador.iter().any(|u| u.usuario.eq_ignore_ascii_case(&usr)) {
        app.setup_mensaje = format!("⚠ Ya agregaste un cajero con el usuario '{}'.", usr);
        return false;
    }

    let id = format!("USR-{:02}", app.setup_cajeros_borrador.len() + 2);
    app.setup_cajeros_borrador.push(UsuarioPOS {
        id_usuario: id,
        usuario: usr,
        nombre_completo: nom.clone(),
        clave_hash: UsuarioPOS::hash_clave(&clv),
        rol: "Cajero".to_string(),
        perm_ventas: true,
        perm_descuento: true,
        perm_productos: true,
        perm_inventario: true,
        perm_devoluciones: true,
        perm_reportes: true,
        perm_ia: true,
        perm_corte: true,
        perm_admin: false,
        perm_baja_productos: app.setup_caj_baja_prod,
        perm_editar_fondo_caja: app.setup_caj_fondo_caja,
        estado: "Activo".to_string(),
    });
    app.setup_caj_nombre.clear();
    app.setup_caj_usuario.clear();
    app.setup_caj_clave.clear();
    app.setup_caj_baja_prod = false;
    app.setup_caj_fondo_caja = false;
    app.setup_mensaje = format!("✅ Cajero '{}' agregado ({} en lista). Puedes agregar otro o finalizar.", nom, app.setup_cajeros_borrador.len());
    true
}

fn finalizar_setup(app: &mut PosApp) {
    let tienda = app.setup_tienda.trim().to_string();
    if tienda.is_empty() {
        app.setup_mensaje = "⚠ Ingrese el nombre de su minisúper o tienda.".to_string();
        return;
    }
    let Ok(fondo) = app.setup_fondo.trim().parse::<f64>() else {
        app.setup_mensaje = "⚠ Ingrese un fondo inicial válido (>= 0).".to_string();
        return;
    };
    if fondo < 0.0 || !fondo.is_finite() {
        app.setup_mensaje = "⚠ El fondo inicial debe ser >= 0.".to_string();
        return;
    }

    let raw_com = app.setup_comision_tarjeta.trim();
    let comision = if raw_com.is_empty() {
        0.0
    } else {
        match raw_com.parse::<f64>() {
            Ok(v) if v >= 0.0 && v.is_finite() => v,
            _ => {
                app.setup_mensaje = "⚠ Ingrese una comisión por tarjeta válida (>= 0, 0 = sin comisión).".to_string();
                return;
            }
        }
    };

    let admin_nom = if app.setup_admin_nombre.trim().is_empty() {
        "Administrador Principal".to_string()
    } else {
        app.setup_admin_nombre.trim().to_string()
    };
    let admin_usr = app.setup_admin_usuario.trim().replace(' ', "");
    if admin_usr.is_empty() || app.setup_admin_clave.is_empty() {
        app.setup_mensaje = "⚠ El Administrador debe tener usuario y contraseña.".to_string();
        return;
    }
    if app.setup_admin_clave != app.setup_admin_confirmar {
        app.setup_mensaje = "⚠ La contraseña del Administrador y su confirmación no coinciden.".to_string();
        return;
    }

    if !app.setup_caj_nombre.trim().is_empty()
        || !app.setup_caj_usuario.trim().is_empty()
        || !app.setup_caj_clave.is_empty()
    {
        if !agregar_cajero_setup(app) {
            return;
        }
    }

    let mut lista = vec![UsuarioPOS {
        id_usuario: "USR-01".to_string(),
        usuario: admin_usr.clone(),
        nombre_completo: admin_nom,
        clave_hash: UsuarioPOS::hash_clave(&app.setup_admin_clave),
        rol: "Administrador".to_string(),
        perm_ventas: true,
        perm_descuento: true,
        perm_productos: true,
        perm_inventario: true,
        perm_devoluciones: true,
        perm_reportes: true,
        perm_ia: true,
        perm_corte: true,
        perm_admin: true,
        perm_baja_productos: true,
        perm_editar_fondo_caja: true,
        estado: "Activo".to_string(),
    }];
    for (i, mut c) in app.setup_cajeros_borrador.clone().into_iter().enumerate() {
        c.id_usuario = format!("USR-{:02}", i + 2);
        lista.push(c);
    }

    if let Err(e) = db::guardar_setup_inicial(&lista) {
        app.setup_mensaje = format!("❌ Error al guardar usuarios: {}", e);
        return;
    }

    let fondo_str = format!("{:.2}", fondo);
    let com_str = format!("{:.2}", comision);
    let _ = db::guardar_configuracion("NOMBRE_NEGOCIO", &tienda);
    let _ = db::guardar_configuracion("FONDO_CAJA_INICIAL", &fondo_str);
    let _ = db::guardar_configuracion("COMISION_TARJETA_PCT", &com_str);
    let _ = db::guardar_configuracion("CONFIGURACION_INICIAL_COMPLETADA", "1");

    app.nombre_tienda = tienda.clone();
    app.admin_nombre_tienda_input = tienda.clone();
    app.fondo_caja_inicial = fondo;
    app.corte_fondo_input = fondo_str;
    app.comision_tarjeta_pct = comision;
    app.admin_comision_tarjeta_input = com_str;
    app.usuarios = db::cargar_usuarios();
    app.login_usuario_manual = admin_usr.clone();
    app.panel = Panel::Login;
    app.regenerar_resumen_corte();
    app.mostrar_alerta(
        "Configuración Inicial Completada",
        &format!("Se guardó '{}', el Administrador ({}) y {} cajero(s).\nYa puedes iniciar sesión en tu Punto de Venta.", tienda, admin_usr, lista.len() - 1),
    );
}

pub fn render_login(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.vertical_centered(|ui| {
        ui.add_space(45.0);
        egui::Frame::new()
            .fill(tema.card)
            .stroke(Stroke::new(1.5_f32, tema.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(30, 26))
            .show(ui, |ui| {
                ui.set_max_width(470.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.label(RichText::new("INICIO DE TURNO POS").size(19.0).strong().color(tema.text));
                    ui.label(RichText::new(&app.nombre_tienda).size(13.0).color(tema.muted));
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    let activos: Vec<UsuarioPOS> = app.usuarios.iter().filter(|u| u.esta_activo()).cloned().collect();
                    if !activos.is_empty() {
                        if app.login_idx_usuario >= activos.len() {
                            app.login_idx_usuario = 0;
                        }
                        ui.label(RichText::new("Seleccionar Cajero / Administrador:").strong());
                        let sel_text = format!("{} ({})", activos[app.login_idx_usuario].nombre_completo, activos[app.login_idx_usuario].rol);
                        egui::ComboBox::from_id_salt("combo_login_usr")
                            .width(405.0)
                            .selected_text(sel_text)
                            .show_ui(ui, |ui| {
                                for (i, u) in activos.iter().enumerate() {
                                    if ui.selectable_value(
                                        &mut app.login_idx_usuario,
                                        i,
                                        format!("{} — {} (@{})", u.nombre_completo, u.rol, u.usuario),
                                    ).clicked() {
                                        app.login_usuario_manual = u.usuario.clone();
                                    }
                                }
                            });
                        if app.login_usuario_manual.is_empty() {
                            app.login_usuario_manual = activos[app.login_idx_usuario].usuario.clone();
                        }
                    }

                    ui.add_space(6.0);
                    ui.label(RichText::new("Usuario:").strong());
                    ui.add(egui::TextEdit::singleline(&mut app.login_usuario_manual).hint_text("Ingrese su usuario").desired_width(405.0));

                    ui.add_space(6.0);
                    ui.label(RichText::new("Contraseña / PIN de acceso:").strong());
                    let resp = ui.add(egui::TextEdit::singleline(&mut app.login_clave).password(true).hint_text("Ingrese su contraseña o PIN y presione Enter...").desired_width(405.0));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));

                    ui.add_space(6.0);
                    ui.label(RichText::new(&app.login_mensaje).strong().color(tema.accent));
                    ui.add_space(8.0);

                    if ui_kit::boton_cobrar_eleventa(ui, "✔ ENTRAR AL SISTEMA POS (ENTER)").clicked() || enter {
                        let usr_txt = app.login_usuario_manual.trim().to_string();
                        let usuario_match = app.usuarios
                            .iter()
                            .find(|u| u.esta_activo() && u.usuario.eq_ignore_ascii_case(&usr_txt))
                            .cloned()
                            .or_else(|| activos.get(app.login_idx_usuario).cloned());
                        match usuario_match {
                            Some(u) if u.verificar_clave(&app.login_clave) => {
                                app.usuario_actual = Some(u.clone());
                                app.login_clave.clear();
                                app.regenerar_resumen_corte();
                                app.panel = if u.puede_ventas() {
                                    Panel::Ventas
                                } else if u.puede_corte() {
                                    Panel::Corte
                                } else {
                                    Panel::Admin
                                };
                            }
                            Some(_) => {
                                app.login_mensaje = "❌ Contraseña o PIN incorrecto.".to_string();
                            }
                            None => {
                                app.login_mensaje = "⚠ Usuario no encontrado o dado de baja.".to_string();
                            }
                        }
                    }

                    ui.add_space(8.0);
                    ui_kit::caja_sub(ui, tema, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("El Administrador puede agregar más cajeros o ajustar permisos desde F8 · Cajeros / Tema.").size(11.5).color(tema.muted));
                    });
                });
            });
    });
}

// =========================================================================
// 1. PANEL DE PUNTO DE VENTA (CAJA POS ESTILO ELEVENTA)
// =========================================================================

pub fn render_ventas(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    // Barra superior de captura rápida estilo eleventa
    ui_kit::caja_escaner(ui, tema, |ui| {
        let esc_w = (ui.available_width() * 0.21).clamp(150.0, 235.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Código del Producto:").size(13.0).strong().color(tema.accent));
            let esc_resp = ui.add(
                egui::TextEdit::singleline(&mut app.venta_escaner)
                    .hint_text("Escanee código o escriba y Enter...")
                    .desired_width(esc_w),
            );
            if app.focus_venta_escaner {
                esc_resp.request_focus();
                app.focus_venta_escaner = false;
            }
            let enter = esc_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));

            ui.label(RichText::new("Cant:").strong().color(tema.accent));
            ui.add(egui::TextEdit::singleline(&mut app.venta_cantidad).desired_width(52.0));

            if ui_kit::boton_primario(ui, tema, "ENTER · Agregar").clicked() || enter {
                let cod = app.venta_escaner.trim().to_string();
                let cant = app.venta_cantidad.trim().parse::<i32>().unwrap_or(1).max(1);
                if let Some(prod) = app.productos.iter().find(|p| p.esta_activo() && (p.codigo_barras.eq_ignore_ascii_case(&cod) || p.codigo_producto.eq_ignore_ascii_case(&cod) || p.nombre.to_lowercase().contains(&cod.to_lowercase()))).cloned() {
                    agregar_al_carrito_cant(app, &prod, cant);
                    app.venta_escaner.clear();
                    app.venta_cantidad = "1".to_string();
                    app.focus_venta_escaner = true;
                } else if !cod.is_empty() {
                    app.mostrar_alerta("Producto no encontrado", &format!("No existe ningún artículo activo con código '{}'.", cod));
                }
            }

            ui.separator();
            if ui_kit::boton_atajo(ui, tema, "F10 · Buscar Artículo").clicked() {
                app.venta_tab_derecha = 0;
                app.focus_venta_buscar = true;
            }
            if ui_kit::boton_atajo(ui, tema, "F9 · Descuento %").clicked() {
                app.focus_venta_desc = true;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let total_u: i32 = app.venta_carrito.iter().map(|d| d.cantidad).sum();
                egui::Frame::new()
                    .fill(tema.scanner_bg)
                    .stroke(Stroke::new(1.0_f32, tema.accent))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(10, 3))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("{} artículo(s) · {} u.", app.venta_carrito.len(), total_u)).size(12.0).strong().color(tema.text));
                    });
            });
        });
    });

    ui.add_space(10.0);

    let total_w = ui.available_width();
    let right_w = if total_w < 1100.0 { 445.0 } else { 490.0 };
    let left_w = (total_w - right_w - 12.0).max(430.0);
    let avail_h = ui.available_height();

    ui.horizontal_top(|ui| {
        // IZQUIERDA: TICKET DE VENTA EN CURSO
        ui.allocate_ui_with_layout(Vec2::new(left_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui_kit::panel_caja(ui, tema, |ui| {
                ui.set_min_height(avail_h - 20.0);
                ui.horizontal(|ui| {
                    let titulo_ticket = if left_w < 560.0 { "TICKET EN CURSO" } else { "TICKET DE VENTA EN CURSO" };
                    ui.label(RichText::new(titulo_ticket).size(13.5).strong().color(tema.accent));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui_kit::boton_secundario(ui, tema, "Cancelar Ticket").clicked() {
                            app.venta_carrito.clear();
                            app.venta_carrito_sel = None;
                            app.venta_descuento_pct = "0".to_string();
                            app.venta_pago_recibido.clear();
                        }
                        if ui_kit::boton_peligro(ui, "DEL · Quitar", app.venta_carrito_sel.is_some()).clicked() {
                            if let Some(idx) = app.venta_carrito_sel.take() {
                                if idx < app.venta_carrito.len() {
                                    app.venta_carrito.remove(idx);
                                }
                            }
                        }
                        if ui_kit::boton_secundario(ui, tema, "-1 Cant.").clicked() {
                            ajustar_cant_sel(app, -1);
                        }
                        if ui_kit::boton_secundario(ui, tema, "+1 Cant.").clicked() {
                            ajustar_cant_sel(app, 1);
                        }
                    });
                });

                ui.add_space(6.0);
                let tabla_h = (avail_h - 158.0).max(175.0);
                let _ = app.resumen_carrito();
                ui_kit::tabla_frame_h(ui, tema, tabla_h + 26.0, |ui| {
                    TableBuilder::new(ui)
                        .id_salt("tbl_carrito_venta")
                        .max_scroll_height(tabla_h)
                        .min_scrolled_height(tabla_h)
                        .column(Column::initial(84.0).resizable(true))
                        .column(Column::remainder().at_least(150.0))
                        .column(Column::initial(50.0))
                        .column(Column::initial(92.0))
                        .column(Column::initial(92.0))
                        .header(26.0, |mut h| {
                            for t in ["Código", "Descripción del Artículo", "Cant.", "P. Unitario ($)", "Importe ($)"] {
                                h.col(|ui| {
                                    ui_kit::header_tabla_frame(ui, tema);
                                    ui_kit::header_celda(ui, t);
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(25.0, app.venta_carrito.len(), |mut row| {
                                let idx = row.index();
                                let item = &app.venta_carrito[idx];
                                let sel = app.venta_carrito_sel == Some(idx);
                                let c1 = item.codigo_producto.clone();
                                let c2 = item.nombre_producto.clone();
                                let c3 = item.cantidad.to_string();
                                let c4 = format!("${:.2}", item.precio_unitario);
                                let c5 = format!("${:.2}", item.importe_linea);
                                for txt in [c1, c2, c3, c4, c5] {
                                    row.col(|ui| {
                                        let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                        if ui_kit::celda_tabla_click(ui, &txt, fg, 12.5).clicked() {
                                            app.venta_carrito_sel = Some(idx);
                                        }
                                    });
                                }
                            });
                        });
                });

                ui.add_space(6.0);
                ui_kit::caja_sub(ui, tema, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&app.venta_detalle_prod).strong());
                    ui.add_space(4.0);
                    let ia_bg = if tema.es_oscuro { Color32::from_rgb(0x06, 0x4e, 0x3b) } else { Color32::from_rgb(0xec, 0xfd, 0xf5) };
                    let ia_fg = if tema.es_oscuro { Color32::from_rgb(0xa7, 0xf3, 0xd0) } else { Color32::from_rgb(0x06, 0x5f, 0x46) };
                    egui::Frame::new()
                        .fill(ia_bg)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x10, 0xb9, 0x81)))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&app.venta_sugerencia_ia).size(12.0).strong().color(ia_fg));
                        });
                });
            });
        });

        // DERECHA: CATÁLOGO RÁPIDO / ÚLTIMO TICKET + PANEL DE COBRO ELEVENTA
        ui.allocate_ui_with_layout(Vec2::new(right_w, avail_h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                // Superior: TabPane Catálogo Rápido / Último Ticket
                ui_kit::panel_caja(ui, tema, |ui| {
                    ui.horizontal(|ui| {
                        for (idx, lbl) in [(0, "🔍 Catálogo Rápido (F10)"), (1, "📄 Último Ticket Emitido")] {
                            let act = app.venta_tab_derecha == idx;
                            let bg = if act { tema.accent } else { tema.card_alt };
                            let fg = if act { Color32::WHITE } else { tema.text };
                            if ui.add(egui::Button::new(RichText::new(lbl).strong().color(fg)).fill(bg)).clicked() {
                                app.venta_tab_derecha = idx;
                            }
                        }
                    });
                    ui.separator();

                    let cat_h = (avail_h - 380.0).max(115.0);
                    if app.venta_tab_derecha == 0 {
                        ui.horizontal(|ui| {
                            let cat_txt = if app.venta_cat_filtro_idx == 0 {
                                "Todas".to_string()
                            } else {
                                app.categorias.get(app.venta_cat_filtro_idx - 1).map(|c| c.nombre_categoria.clone()).unwrap_or_else(|| "Todas".to_string())
                            };
                            egui::ComboBox::from_id_salt("combo_cat_vta")
                                .width(115.0)
                                .selected_text(cat_txt)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut app.venta_cat_filtro_idx, 0, "Todas");
                                    for (i, c) in app.categorias.iter().enumerate() {
                                        ui.selectable_value(&mut app.venta_cat_filtro_idx, i + 1, &c.nombre_categoria);
                                    }
                                });
                            let b_resp = ui.add(egui::TextEdit::singleline(&mut app.venta_busqueda).hint_text("Buscar nombre, código o EAN...").desired_width((right_w - 235.0).max(120.0)));
                            if app.focus_venta_buscar {
                                b_resp.request_focus();
                                app.focus_venta_buscar = false;
                            }
                            if ui_kit::boton_exito(ui, "+ Agregar").clicked() {
                                if let Some(cod) = app.venta_catalogo_sel.clone() {
                                    if let Some(p) = app.productos.iter().find(|x| x.codigo_producto == cod).cloned() {
                                        agregar_al_carrito_cant(app, &p, 1);
                                    }
                                }
                            }
                        });

                        ui.add_space(4.0);
                        let filtro = app.venta_busqueda.trim().to_lowercase();
                        let cat_filter_id = if app.venta_cat_filtro_idx == 0 {
                            None
                        } else {
                            app.categorias.get(app.venta_cat_filtro_idx - 1).map(|c| c.id_categoria.as_str())
                        };
                        let filtrados_idx: Vec<usize> = app.productos.iter().enumerate().filter(|(_, p)| {
                            p.esta_activo()
                                && cat_filter_id.map(|cid| p.id_categoria == cid).unwrap_or(true)
                                && (filtro.is_empty() || p.nombre.to_lowercase().contains(&filtro) || p.codigo_barras.to_lowercase().contains(&filtro) || p.codigo_producto.to_lowercase().contains(&filtro))
                        }).map(|(i, _)| i).collect();

                        let mut double_click_prod: Option<Producto> = None;
                        let mut single_click_cod: Option<String> = None;
                        ui_kit::tabla_frame_h(ui, tema, cat_h + 24.0, |ui| {
                            TableBuilder::new(ui)
                                .id_salt("tbl_cat_rapido")
                                .max_scroll_height(cat_h)
                                .min_scrolled_height(cat_h)
                                .column(Column::initial(68.0))
                                .column(Column::initial(95.0))
                                .column(Column::remainder().at_least(110.0))
                                .column(Column::initial(60.0))
                                .column(Column::initial(46.0))
                                .header(24.0, |mut h| {
                                    for t in ["Código", "Barras", "Producto", "Precio", "Stock"] {
                                        h.col(|ui| {
                                            ui_kit::header_tabla_frame(ui, tema);
                                            ui_kit::header_celda(ui, t);
                                        });
                                    }
                                })
                                .body(|body| {
                                    body.rows(23.0, filtrados_idx.len(), |mut row| {
                                        let idx = row.index();
                                        let p = &app.productos[filtrados_idx[idx]];
                                        let sel = app.venta_catalogo_sel.as_deref() == Some(&p.codigo_producto);
                                        let precio_s = format!("${:.2}", p.precio_venta);
                                        let stock_s = p.stock_actual.to_string();
                                        let vals = [
                                            p.codigo_producto.as_str(),
                                            p.codigo_barras.as_str(),
                                            p.nombre.as_str(),
                                            precio_s.as_str(),
                                            stock_s.as_str(),
                                        ];
                                        for txt in vals {
                                            row.col(|ui| {
                                                let fg = ui_kit::fila_tabla_bg(ui, tema, idx, sel);
                                                let resp = ui_kit::celda_tabla_click(ui, txt, fg, 11.5);
                                                if resp.double_clicked() {
                                                    double_click_prod = Some(p.clone());
                                                } else if resp.clicked() {
                                                    single_click_cod = Some(p.codigo_producto.clone());
                                                }
                                            });
                                        }
                                    });
                                });
                        });
                        if let Some(p) = double_click_prod {
                            agregar_al_carrito_cant(app, &p, 1);
                        } else if let Some(cod) = single_click_cod {
                            app.venta_catalogo_sel = Some(cod);
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Vista previa del último comprobante:").strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(!app.venta_ticket_actual.is_empty(), egui::Button::new(RichText::new("🖨 Imprimir Ticket").strong().color(Color32::WHITE)).fill(tema.accent)).clicked() {
                                    match services::imprimir_ticket_windows("Ticket_Venta", &app.venta_ticket_actual) {
                                        Ok(p) => app.mostrar_alerta("Ticket Enviado a Impresora", &format!("Enviado a impresora predeterminada y guardado en:\n{}", p.display())),
                                        Err(e) => app.mostrar_alerta("Impresión de Ticket", &e),
                                    }
                                }
                            });
                        });
                        ScrollArea::vertical().id_salt("scroll_ticket_tab").max_height(cat_h + 4.0).show(ui, |ui| {
                            ui.set_min_height(cat_h);
                            if app.venta_ticket_actual.is_empty() {
                                ui.label("Aún no se ha generado ningún ticket en esta sesión.");
                            } else {
                                ui.label(RichText::new(&app.venta_ticket_actual).monospace().size(12.0));
                            }
                        });
                    }
                });

                ui.add_space(8.0);

                // Inferior: Panel de Cobro estilo eleventa
                ui_kit::panel_caja(ui, tema, |ui| {
                    let (subtotal, descuento, comision, total) = app.resumen_carrito();
                    let es_efectivo = app.venta_metodo_pago.eq_ignore_ascii_case("Efectivo");
                    let cambio = if es_efectivo {
                        (app.venta_pago_recibido.trim().parse::<f64>().unwrap_or(0.0) - total).max(0.0)
                    } else {
                        0.0
                    };

                    // Display LCD oscuro eleventa
                    egui::Frame::new()
                        .fill(tema.lcd_bg)
                        .stroke(Stroke::new(1.5_f32, tema.border))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(format!("Subtotal: ${:.2}", services::sin_cero_neg(subtotal))).size(12.0).color(Color32::from_rgb(0xcb, 0xd5, 0xe1)));
                                    let desc_txt = if descuento > 0.004 {
                                        format!("Descuento: -${:.2}", descuento)
                                    } else {
                                        "Descuento: $0.00".to_string()
                                    };
                                    ui.label(RichText::new(desc_txt).size(12.0).color(Color32::from_rgb(0xfb, 0xbf, 0x24)));
                                    let com_txt = if app.venta_metodo_pago.eq_ignore_ascii_case("Tarjeta") && app.comision_tarjeta_pct > 0.0 {
                                        format!("Comisión Tarjeta ({:.2}%): ${:.2}", app.comision_tarjeta_pct, comision)
                                    } else {
                                        "Comisión Tarjeta: $0.00".to_string()
                                    };
                                    ui.label(RichText::new(com_txt).size(12.0).color(Color32::from_rgb(0xcb, 0xd5, 0xe1)));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(format!("TOTAL: ${:.2}", total)).size(25.0).strong().color(Color32::from_rgb(0x4a, 0xde, 0x80)));
                                        ui.label(RichText::new(format!("Cambio: ${:.2}", cambio)).size(14.5).strong().color(Color32::from_rgb(0x38, 0xbd, 0xf8)));
                                    });
                                });
                            });
                        });

                    ui.add_space(6.0);
                    let puede_desc = app.usuario_actual.as_ref().map(|u| u.puede_descuento()).unwrap_or(false);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Cliente:").strong());
                        ui.add(egui::TextEdit::singleline(&mut app.venta_cliente).desired_width(145.0));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Forma Pago:").strong());
                        egui::ComboBox::from_id_salt("combo_metodo_pago_eleventa")
                            .width(120.0)
                            .selected_text(&app.venta_metodo_pago)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut app.venta_metodo_pago, "Efectivo".to_string(), "Efectivo");
                                ui.selectable_value(&mut app.venta_metodo_pago, "Tarjeta".to_string(), "Tarjeta");
                                ui.selectable_value(&mut app.venta_metodo_pago, "Transferencia".to_string(), "Transferencia");
                            });
                    });
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Desc. (%):").strong());
                        let d_resp = ui.add_enabled(puede_desc, egui::TextEdit::singleline(&mut app.venta_descuento_pct).desired_width(68.0));
                        if app.focus_venta_desc {
                            d_resp.request_focus();
                            app.focus_venta_desc = false;
                        }
                        ui.add_space(10.0);
                        ui.label(RichText::new("Pagó con ($):").strong());
                        let p_resp = ui.add_enabled(es_efectivo, egui::TextEdit::singleline(&mut app.venta_pago_recibido).hint_text("F11 · Efectivo").desired_width(120.0));
                        if app.focus_venta_pago && es_efectivo {
                            p_resp.request_focus();
                            app.focus_venta_pago = false;
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Pago rápido:").size(11.5).strong());
                        if ui_kit::boton_billete(ui, "Exacto", es_efectivo).clicked() {
                            app.venta_pago_recibido = format!("{:.2}", total);
                        }
                        for m in [50.0, 100.0, 200.0, 500.0] {
                            if ui_kit::boton_billete(ui, &format!("${:.0}", m), es_efectivo).clicked() {
                                app.venta_pago_recibido = format!("{:.2}", m);
                            }
                        }
                    });

                    ui.add_space(6.0);
                    if ui_kit::boton_cobrar_eleventa(ui, "✔ F12 — COBRAR VENTA Y EMITIR TICKET").clicked() {
                        cobrar_venta(app);
                    }
                });
            });
        });
    });
}

fn ajustar_cant_sel(app: &mut PosApp, delta: i32) {
    let Some(idx) = app.venta_carrito_sel else { return; };
    if idx >= app.venta_carrito.len() { return; }
    let cod = app.venta_carrito[idx].codigo_producto.clone();
    let max_stock = app.productos.iter().find(|p| p.codigo_producto == cod).map(|p| p.stock_actual).unwrap_or(9999);
    let nueva = app.venta_carrito[idx].cantidad + delta;
    if nueva <= 0 {
        app.venta_carrito.remove(idx);
        app.venta_carrito_sel = None;
    } else if nueva > max_stock {
        app.mostrar_alerta("Límite de stock", &format!("Solo hay {} unidades disponibles.", max_stock));
    } else {
        app.venta_carrito[idx].cantidad = nueva;
    }
}

pub fn agregar_al_carrito_cant(app: &mut PosApp, prod: &Producto, cant: i32) {
    if prod.stock_actual <= 0 {
        app.mostrar_alerta("Sin stock", &format!("El producto '{}' no tiene existencias.", prod.nombre));
        return;
    }
    if let Some(item) = app.venta_carrito.iter_mut().find(|d| d.codigo_producto == prod.codigo_producto) {
        if item.cantidad + cant > prod.stock_actual {
            app.mostrar_alerta("Límite de stock", &format!("Solo hay {} unidades disponibles.", prod.stock_actual));
            return;
        }
        item.cantidad += cant;
    } else {
        if cant > prod.stock_actual {
            app.mostrar_alerta("Límite de stock", &format!("Solo hay {} unidades disponibles.", prod.stock_actual));
            return;
        }
        app.venta_carrito.push(DetalleVenta {
            id_detalle_venta: format!("TMP-{}", app.venta_carrito.len() + 1),
            folio_venta: "PENDIENTE".to_string(),
            codigo_producto: prod.codigo_producto.clone(),
            nombre_producto: prod.nombre.clone(),
            cantidad: cant,
            precio_unitario: prod.precio_venta,
            descuento_linea: 0.0,
            impuesto_linea: 0.0,
            importe_linea: prod.precio_venta * (cant as f64),
            cantidad_devuelta: 0,
        });
    }
    app.venta_detalle_prod = format!(
        "{} ({}) — ${:.2} / {} | Stock disponible: {}",
        prod.nombre, prod.codigo_producto, prod.precio_venta, prod.unidad_medida, prod.stock_actual
    );
    app.venta_sugerencia_ia = services::recomendar_para_carrito(&app.productos, &app.venta_carrito);
}

pub fn cobrar_venta(app: &mut PosApp) {
    if app.venta_carrito.is_empty() {
        app.mostrar_alerta("Carrito vacío", "Escanee o seleccione al menos un producto para realizar la venta.");
        return;
    }
    let (subtotal, descuento, comision, total) = app.resumen_carrito();
    let pago_recibido = if app.venta_metodo_pago.eq_ignore_ascii_case("Efectivo") {
        let txt = app.venta_pago_recibido.trim();
        let val = if txt.is_empty() {
            total
        } else {
            match txt.parse::<f64>() {
                Ok(v) => v,
                Err(_) => {
                    app.mostrar_alerta("Pago inválido", "Ingrese un monto válido en Efectivo recibido.");
                    return;
                }
            }
        };
        if val + 0.001 < total {
            app.mostrar_alerta("Pago insuficiente", &format!("El monto recibido (${:.2}) es menor al total (${:.2}).", val, total));
            return;
        }
        val
    } else {
        total
    };
    let cambio = (pago_recibido - total).max(0.0);

    let folio = app.generar_folio("VTA");
    let fecha = Local::now().format("%Y-%m-%d").to_string();
    let hora = Local::now().format("%H:%M:%S").to_string();
    let cliente = if app.venta_cliente.trim().is_empty() { "Público en General".to_string() } else { app.venta_cliente.trim().to_string() };
    let cajero = app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_else(|| "Caja Principal".to_string());

    let venta = Venta {
        folio_venta: folio.clone(),
        fecha: fecha.clone(),
        hora: hora.clone(),
        cajero: cajero.clone(),
        cliente: cliente.clone(),
        metodo_pago: app.venta_metodo_pago.clone(),
        subtotal,
        descuento,
        impuestos: comision,
        total,
        pago_recibido,
        cambio,
        estado: "Completada".to_string(),
    };

    let mut detalles_db = Vec::new();
    let mut movs_db = Vec::new();
    for (i, item) in app.venta_carrito.iter().enumerate() {
        detalles_db.push(DetalleVenta {
            id_detalle_venta: format!("{}-{:02}", folio, i + 1),
            folio_venta: folio.clone(),
            codigo_producto: item.codigo_producto.clone(),
            nombre_producto: item.nombre_producto.clone(),
            cantidad: item.cantidad,
            precio_unitario: item.precio_unitario,
            descuento_linea: item.descuento_linea,
            impuesto_linea: 0.0,
            importe_linea: item.importe_linea,
            cantidad_devuelta: 0,
        });
        let stock_ant = app.productos.iter().find(|p| p.codigo_producto == item.codigo_producto).map(|p| p.stock_actual).unwrap_or(0);
        let stock_nvo = (stock_ant - item.cantidad).max(0);
        movs_db.push(MovimientoInventario {
            id_movimiento: app.generar_folio("MOV"),
            codigo_producto: item.codigo_producto.clone(),
            tipo_movimiento: "Salida".to_string(),
            cantidad: item.cantidad,
            stock_anterior: stock_ant,
            stock_nuevo: stock_nvo,
            motivo: format!("Venta en caja POS {}", folio),
            fecha: fecha.clone(),
            hora: hora.clone(),
            responsable: cajero.clone(),
        });
    }

    if let Err(e) = db::registrar_venta_completa(&venta, &detalles_db, &movs_db) {
        app.mostrar_alerta("Error al registrar venta", &e);
        return;
    }

    let mut ticket = format!(
        "==========================================\n{}\n         TICKET OFICIAL DE VENTA\n==========================================\nFolio  : {}\nFecha  : {} {}\nCliente: {}\nPago   : {}\n------------------------------------------\n",
        app.nombre_tienda.to_uppercase(), folio, fecha, hora, cliente, app.venta_metodo_pago
    );
    for d in &detalles_db {
        ticket.push_str(&format!("{:<2} x {:<22} ${:>8.2}\n", d.cantidad, services::recortar(&d.nombre_producto, 22), d.importe_linea));
    }
    ticket.push_str(&format!("------------------------------------------\nSUBTOTAL   : ${:>9.2}\nDESCUENTO  : -${:>8.2}\n", subtotal, descuento));
    if comision > 0.0 {
        ticket.push_str(&format!("COM. TARJETA ({:.2}%): ${:>6.2}\n", app.comision_tarjeta_pct, comision));
    }
    ticket.push_str(&format!("TOTAL MXN  : ${:>9.2}\nRECIBIDO   : ${:>9.2}\nCAMBIO     : ${:>9.2}\n==========================================\n      ¡Gracias por su preferencia!\n", total, pago_recibido, cambio));

    app.venta_ticket_actual = ticket;
    app.venta_tab_derecha = 1;
    app.venta_carrito.clear();
    app.venta_carrito_sel = None;
    app.venta_descuento_pct = "0".to_string();
    app.venta_pago_recibido.clear();
    app.recargar_ventas_bd();
}
