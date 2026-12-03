use crate::app::{Panel, PosApp};
use crate::db;
use crate::models::{
    ColoresTema, DetalleDevolucion, DetalleVenta, Devolucion, MovimientoInventario, PaletaColores,
    Producto, UsuarioPOS, Venta,
};
use crate::services;
use chrono::Local;
use eframe::egui::{self, Color32, Key, RichText, ScrollArea, Vec2};

pub fn render_setup(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            egui::Frame::new()
                .fill(tema.card)
                .stroke(egui::Stroke::new(1.0_f32, tema.border))
                .corner_radius(8.0)
                .inner_margin(18.0)
                .show(ui, |ui| {
                    ui.set_max_width(760.0);
                    ui.heading("⚙ CONFIGURACIÓN INICIAL DEL PUNTO DE VENTA (1RA VEZ)");
                    ui.label("Estos datos se guardarán en Access (DatosPuntoVenta.accdb) y no se sobrescribirán al volver a abrir el programa.");
                    ui.separator();

                    egui::Grid::new("grid_setup_tienda").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                        ui.label("Nombre del Minisúper / Tienda:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_tienda).desired_width(340.0));
                        ui.end_row();

                        ui.label("Fondo inicial en caja ($):");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_fondo).desired_width(140.0));
                        ui.end_row();

                        ui.label("Comisión por pago con Tarjeta (%):");
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut app.setup_comision_tarjeta).desired_width(100.0));
                            ui.label("(0 = sin comisión; solo aplica en Tarjeta)");
                        });
                        ui.end_row();
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new("1. Cuenta del Administrador (Dueño)").strong().size(15.0));
                    egui::Grid::new("grid_setup_admin").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                        ui.label("Nombre completo:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_admin_nombre).desired_width(280.0));
                        ui.end_row();
                        ui.label("Usuario:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_admin_usuario).desired_width(200.0));
                        ui.end_row();
                        ui.label("Contraseña / PIN:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_admin_clave).password(true).desired_width(200.0));
                        ui.end_row();
                        ui.label("Confirmar contraseña:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_admin_confirmar).password(true).desired_width(200.0));
                        ui.end_row();
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new("2. Cajeros Iniciales (opcional, puedes agregar varios)").strong().size(15.0));
                    egui::Grid::new("grid_setup_caj").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                        ui.label("Nombre del cajero:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_caj_nombre).desired_width(240.0));
                        ui.end_row();
                        ui.label("Usuario de acceso:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_caj_usuario).desired_width(180.0));
                        ui.end_row();
                        ui.label("Contraseña / PIN:");
                        ui.add(egui::TextEdit::singleline(&mut app.setup_caj_clave).password(true).desired_width(180.0));
                        ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut app.setup_caj_baja_prod, "Permitir dar de baja productos");
                        ui.checkbox(&mut app.setup_caj_fondo_caja, "Permitir editar fondo de caja");
                    });
                    ui.horizontal(|ui| {
                        if ui.button("+ Agregar Cajero a la lista").clicked() {
                            agregar_cajero_setup(app);
                        }
                        if ui.button("Quitar seleccionado").clicked() {
                            if let Some(idx) = app.setup_cajero_sel.take() {
                                if idx < app.setup_cajeros_borrador.len() {
                                    app.setup_cajeros_borrador.remove(idx);
                                }
                            }
                        }
                    });

                    if !app.setup_cajeros_borrador.is_empty() {
                        ui.add_space(6.0);
                        for (i, c) in app.setup_cajeros_borrador.iter().enumerate() {
                            let sel = app.setup_cajero_sel == Some(i);
                            if ui.selectable_label(sel, format!("{} (@{}) — {}", c.nombre_completo, c.usuario, c.permisos_resumen())).clicked() {
                                app.setup_cajero_sel = Some(i);
                            }
                        }
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(&app.setup_mensaje).color(tema.accent));
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(RichText::new("✓ FINALIZAR CONFIGURACIÓN Y GUARDAR").strong().color(Color32::WHITE)).fill(Color32::from_rgb(22, 163, 74)).min_size(Vec2::new(320.0, 38.0))).clicked() {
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
        app.setup_mensaje = "⚠ El usuario del cajero no puede ser igual al Administrador.".to_string();
        return false;
    }
    if app.setup_cajeros_borrador.iter().any(|u| u.usuario.eq_ignore_ascii_case(&usr)) {
        app.setup_mensaje = format!("⚠ Ya agregaste un cajero con usuario '{}'.", usr);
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
    app.setup_mensaje = format!("✅ Cajero '{}' agregado ({} en lista).", nom, app.setup_cajeros_borrador.len());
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
    app.panel = Panel::Login;
    app.mostrar_alerta(
        "Configuración Inicial Completada",
        &format!("Se guardó '{}', el Administrador ({}) y {} cajero(s).", tienda, admin_usr, lista.len() - 1),
    );
}

pub fn render_login(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        egui::Frame::new()
            .fill(tema.card)
            .stroke(egui::Stroke::new(1.0_f32, tema.border))
            .corner_radius(10.0)
            .inner_margin(24.0)
            .show(ui, |ui| {
                ui.set_max_width(440.0);
                ui.heading("INICIO DE TURNO POS");
                ui.label(RichText::new(&app.nombre_tienda).size(16.0).strong().color(tema.accent));
                ui.separator();

                let activos: Vec<UsuarioPOS> = app.usuarios.iter().filter(|u| u.esta_activo()).cloned().collect();
                if !activos.is_empty() {
                    if app.login_idx_usuario >= activos.len() {
                        app.login_idx_usuario = 0;
                    }
                    ui.label("Seleccionar Cajero / Administrador:");
                    egui::ComboBox::from_id_salt("combo_login_usr")
                        .width(360.0)
                        .selected_text(format!("{} ({})", activos[app.login_idx_usuario].nombre_completo, activos[app.login_idx_usuario].rol))
                        .show_ui(ui, |ui| {
                            for (i, u) in activos.iter().enumerate() {
                                ui.selectable_value(
                                    &mut app.login_idx_usuario,
                                    i,
                                    format!("{} — {} (@{})", u.nombre_completo, u.rol, u.usuario),
                                );
                            }
                        });
                } else {
                    ui.label("Usuario:");
                    ui.add(egui::TextEdit::singleline(&mut app.login_usuario_manual).desired_width(360.0));
                }

                ui.add_space(8.0);
                ui.label("Contraseña / PIN de acceso:");
                let resp = ui.add(egui::TextEdit::singleline(&mut app.login_clave).password(true).desired_width(360.0));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));

                ui.add_space(8.0);
                ui.label(RichText::new(&app.login_mensaje).color(tema.muted));
                ui.add_space(10.0);

                if ui.add(egui::Button::new(RichText::new("✓ ENTRAR AL SISTEMA POS (ENTER)").strong().color(Color32::WHITE)).fill(Color32::from_rgb(22, 163, 74)).min_size(Vec2::new(360.0, 38.0))).clicked() || enter {
                    let seleccionado = activos.get(app.login_idx_usuario).cloned();
                    let usuario_match = if let Some(u) = seleccionado {
                        Some(u)
                    } else {
                        let m = app.login_usuario_manual.trim().to_string();
                        app.usuarios.iter().find(|u| u.esta_activo() && u.usuario.eq_ignore_ascii_case(&m)).cloned()
                    };
                    match usuario_match {
                        Some(u) if u.verificar_clave(&app.login_clave) => {
                            app.usuario_actual = Some(u.clone());
                            app.login_clave.clear();
                            app.panel = if u.puede_ventas() { Panel::Ventas } else if u.puede_corte() { Panel::Corte } else { Panel::Admin };
                        }
                        Some(_) => {
                            app.login_mensaje = "❌ Contraseña o PIN incorrecto.".to_string();
                        }
                        None => {
                            app.login_mensaje = "⚠ Usuario no encontrado o dado de baja.".to_string();
                        }
                    }
                }
            });
    });
}

// =========================================================================
// F1 VENTAS (0% IVA + COMISIÓN OPCIONAL SOLO PARA TARJETA)
// =========================================================================

pub fn render_ventas(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.columns(2, |cols| {
        // Columna izquierda: Escáner + Catálogo + Carrito
        cols[0].group(|ui| {
            ui.heading("F1 · Caja Registradora (Sin IVA)");
            ui.horizontal(|ui| {
                ui.label("Código / Buscar:");
                let r = ui.add(egui::TextEdit::singleline(&mut app.venta_busqueda).desired_width(240.0));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if ui.button("Agregar").clicked() || enter {
                    let q = app.venta_busqueda.trim().to_lowercase();
                    if let Some(prod) = app.productos.iter().find(|p| p.esta_activo() && (p.codigo_barras.eq_ignore_ascii_case(&q) || p.codigo_producto.eq_ignore_ascii_case(&q) || p.nombre.to_lowercase().contains(&q))).cloned() {
                        agregar_al_carrito(app, &prod);
                        app.venta_busqueda.clear();
                    }
                }
            });

            // Catálogo rápido filtrado
            let filtro = app.venta_busqueda.trim().to_lowercase();
            ui.label(RichText::new("Catálogo rápido (clic para agregar):").small().color(tema.muted));
            ScrollArea::vertical().id_salt("scroll_cat_venta").max_height(140.0).show(ui, |ui| {
                let prods: Vec<Producto> = app.productos.iter().filter(|p| p.esta_activo() && (filtro.is_empty() || p.nombre.to_lowercase().contains(&filtro) || p.codigo_barras.contains(&filtro) || p.codigo_producto.to_lowercase().contains(&filtro))).take(25).cloned().collect();
                for p in prods {
                    if ui.button(format!("{} | {} — ${:.2} (Stock: {})", p.codigo_producto, p.nombre, p.precio_venta, p.stock_actual)).clicked() {
                        agregar_al_carrito(app, &p);
                    }
                }
            });

            ui.separator();
            ui.label(RichText::new("Carrito de Venta Actual:").strong());
            ScrollArea::vertical().id_salt("scroll_carrito").max_height(250.0).show(ui, |ui| {
                let mut accion: Option<(usize, i32)> = None;
                for (idx, item) in app.venta_carrito.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} x {} — ${:.2}", item.cantidad, services::recortar(&item.nombre_producto, 26), item.importe_linea));
                        if ui.small_button("+").clicked() { accion = Some((idx, 1)); }
                        if ui.small_button("-").clicked() { accion = Some((idx, -1)); }
                        if ui.small_button("🗑").clicked() { accion = Some((idx, -9999)); }
                    });
                }
                if let Some((idx, delta)) = accion {
                    if delta == -9999 {
                        app.venta_carrito.remove(idx);
                    } else {
                        let nueva = app.venta_carrito[idx].cantidad + delta;
                        if nueva <= 0 {
                            app.venta_carrito.remove(idx);
                        } else {
                            app.venta_carrito[idx].cantidad = nueva;
                        }
                    }
                }
            });
            ui.label(RichText::new(&app.venta_sugerencia_ia).small().color(tema.accent));
        });

        // Columna derecha: Totales, Método de pago, Comisión Tarjeta y Ticket
        cols[1].group(|ui| {
            let (subtotal, descuento, comision, total) = app.resumen_carrito();

            egui::Frame::new().fill(tema.lcd_bg).corner_radius(6.0).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new(format!("Subtotal: ${:.2}", subtotal)).color(Color32::from_gray(210)));
                ui.label(RichText::new(format!("Descuento: -${:.2}", descuento)).color(Color32::from_rgb(251, 191, 36)));
                if app.venta_metodo_pago.eq_ignore_ascii_case("Tarjeta") && app.comision_tarjeta_pct > 0.0 {
                    ui.label(RichText::new(format!("Comisión Tarjeta ({:.2}%): ${:.2}", app.comision_tarjeta_pct, comision)).color(Color32::from_rgb(56, 189, 248)));
                } else {
                    ui.label(RichText::new("Comisión Tarjeta: $0.00").color(Color32::from_gray(180)));
                }
                ui.label(RichText::new(format!("TOTAL: ${:.2}", total)).size(26.0).strong().color(Color32::from_rgb(34, 197, 94)));
            });

            ui.add_space(6.0);
            let puede_desc = app.usuario_actual.as_ref().map(|u| u.puede_descuento()).unwrap_or(false);
            egui::Grid::new("grid_cobro").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Cliente:");
                ui.add(egui::TextEdit::singleline(&mut app.venta_cliente).desired_width(220.0));
                ui.end_row();
                ui.label("Descuento (%):");
                ui.add_enabled(puede_desc, egui::TextEdit::singleline(&mut app.venta_descuento_pct).desired_width(100.0));
                ui.end_row();
                ui.label("Método de pago:");
                egui::ComboBox::from_id_salt("combo_metodo_pago")
                    .selected_text(&app.venta_metodo_pago)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.venta_metodo_pago, "Efectivo".to_string(), "Efectivo");
                        ui.selectable_value(&mut app.venta_metodo_pago, "Tarjeta".to_string(), "Tarjeta");
                        ui.selectable_value(&mut app.venta_metodo_pago, "Transferencia".to_string(), "Transferencia");
                    });
                ui.end_row();
            });

            let es_efectivo = app.venta_metodo_pago.eq_ignore_ascii_case("Efectivo");
            if es_efectivo {
                ui.horizontal(|ui| {
                    ui.label("Efectivo recibido ($):");
                    ui.add(egui::TextEdit::singleline(&mut app.venta_pago_recibido).desired_width(100.0));
                    if ui.button("Exacto").clicked() { app.venta_pago_recibido = format!("{:.2}", total); }
                    for m in [50.0, 100.0, 200.0, 500.0] {
                        if ui.button(format!("${:.0}", m)).clicked() {
                            app.venta_pago_recibido = format!("{:.2}", m);
                        }
                    }
                });
                let rec = app.venta_pago_recibido.trim().parse::<f64>().unwrap_or(0.0);
                let cambio = (rec - total).max(0.0);
                ui.label(RichText::new(format!("Cambio: ${:.2}", cambio)).strong().size(15.0));
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("✓ COBRAR VENTA").strong().color(Color32::WHITE)).fill(Color32::from_rgb(22, 163, 74)).min_size(Vec2::new(180.0, 34.0))).clicked() {
                    cobrar_venta(app);
                }
                if ui.button("Limpiar Carrito").clicked() {
                    app.venta_carrito.clear();
                    app.venta_descuento_pct = "0".to_string();
                    app.venta_pago_recibido.clear();
                }
            });

            if !app.venta_ticket_actual.is_empty() {
                ui.separator();
                ui.label(RichText::new("Último Ticket Generado:").strong());
                ScrollArea::vertical().id_salt("scroll_ticket").max_height(180.0).show(ui, |ui| {
                    ui.label(RichText::new(&app.venta_ticket_actual).monospace().size(12.0));
                });
            }
        });
    });
}

fn agregar_al_carrito(app: &mut PosApp, prod: &Producto) {
    if prod.stock_actual <= 0 {
        app.mostrar_alerta("Sin stock", &format!("El producto '{}' no tiene existencias.", prod.nombre));
        return;
    }
    if let Some(item) = app.venta_carrito.iter_mut().find(|d| d.codigo_producto == prod.codigo_producto) {
        if item.cantidad + 1 > prod.stock_actual {
            app.mostrar_alerta("Límite de stock", &format!("Solo hay {} unidades disponibles.", prod.stock_actual));
            return;
        }
        item.cantidad += 1;
    } else {
        app.venta_carrito.push(DetalleVenta {
            id_detalle_venta: format!("TMP-{}", app.venta_carrito.len() + 1),
            folio_venta: "PENDIENTE".to_string(),
            codigo_producto: prod.codigo_producto.clone(),
            nombre_producto: prod.nombre.clone(),
            cantidad: 1,
            precio_unitario: prod.precio_venta,
            descuento_linea: 0.0,
            impuesto_linea: 0.0,
            importe_linea: prod.precio_venta,
            cantidad_devuelta: 0,
        });
    }
    app.venta_sugerencia_ia = services::recomendar_para_carrito(&app.productos, &app.venta_carrito);
}

fn cobrar_venta(app: &mut PosApp) {
    if app.venta_carrito.is_empty() {
        app.mostrar_alerta("Carrito vacío", "Agregue al menos un producto para cobrar.");
        return;
    }
    let (subtotal, descuento, comision, total) = app.resumen_carrito();
    let pago_recibido = if app.venta_metodo_pago.eq_ignore_ascii_case("Efectivo") {
        let txt = app.venta_pago_recibido.trim();
        let val = if txt.is_empty() { total } else {
            match txt.parse::<f64>() {
                Ok(v) => v,
                Err(_) => {
                    app.mostrar_alerta("Pago inválido", "Ingrese un monto numérico en Efectivo recibido.");
                    return;
                }
            }
        };
        if val + 0.001 < total {
            app.mostrar_alerta("Pago insuficiente", &format!("Recibido (${:.2}) es menor al total (${:.2}).", val, total));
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
    let cajero = app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_else(|| "Caja".to_string());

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
        app.mostrar_alerta("Error al registrar venta", &e.to_string());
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
    app.venta_carrito.clear();
    app.venta_descuento_pct = "0".to_string();
    app.venta_pago_recibido.clear();
    app.recargar_datos_bd();
}

// =========================================================================
// F2 PRODUCTOS
// =========================================================================

pub fn render_productos(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.columns(2, |cols| {
        cols[0].group(|ui| {
            ui.heading("F2 · Alta / Edición de Productos");
            egui::Grid::new("grid_prod").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Código interno:");
                ui.add(egui::TextEdit::singleline(&mut app.prod_codigo).desired_width(160.0));
                ui.end_row();

                ui.label("Código de barras:");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut app.prod_barras).desired_width(160.0));
                    if ui.button("🔍 Buscar EAN").clicked() {
                        let sug = services::consultar_codigo_barras_externo(&app.prod_barras);
                        if sug.encontrado_externo {
                            app.prod_nombre = sug.nombre_sugerido;
                            app.prod_desc = sug.descripcion_sugerida;
                            app.prod_unidad = sug.unidad_sugerida;
                            app.prod_mensaje_escaner = "✅ Producto encontrado en OpenFoodFacts.".to_string();
                        } else {
                            app.prod_mensaje_escaner = "ℹ No encontrado en catálogo externo; captura manual.".to_string();
                        }
                    }
                });
                ui.end_row();

                ui.label("Nombre:");
                ui.add(egui::TextEdit::singleline(&mut app.prod_nombre).desired_width(240.0));
                ui.end_row();

                ui.label("Categoría:");
                let cat_nom = app.categorias.get(app.prod_cat_idx).map(|c| c.nombre_categoria.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("combo_cat_prod").selected_text(cat_nom).show_ui(ui, |ui| {
                    for (i, c) in app.categorias.iter().enumerate() {
                        if ui.selectable_value(&mut app.prod_cat_idx, i, &c.nombre_categoria).clicked() {
                            app.prod_sub_idx = 0;
                        }
                    }
                });
                ui.end_row();

                let cat_id = app.categorias.get(app.prod_cat_idx).map(|c| c.id_categoria.clone()).unwrap_or_default();
                let subs: Vec<(usize, String)> = app.subcategorias.iter().enumerate().filter(|(_, s)| s.id_categoria == cat_id).map(|(i, s)| (i, s.nombre_subcategoria.clone())).collect();
                ui.label("Subcategoría:");
                let sub_nom = subs.get(app.prod_sub_idx).map(|(_, n)| n.clone()).unwrap_or_else(|| "General".to_string());
                egui::ComboBox::from_id_salt("combo_sub_prod").selected_text(sub_nom).show_ui(ui, |ui| {
                    for (idx_local, (_, nom)) in subs.iter().enumerate() {
                        ui.selectable_value(&mut app.prod_sub_idx, idx_local, nom);
                    }
                });
                ui.end_row();

                ui.label("Unidad:");
                egui::ComboBox::from_id_salt("combo_unidad").selected_text(&app.prod_unidad).show_ui(ui, |ui| {
                    for u in ["Pieza", "Kilogramo", "Litro", "Paquete", "Caja", "Botella"] {
                        ui.selectable_value(&mut app.prod_unidad, u.to_string(), u);
                    }
                });
                ui.end_row();

                ui.label("Precio Compra ($):");
                ui.add(egui::TextEdit::singleline(&mut app.prod_precio_compra).desired_width(120.0));
                ui.end_row();
                ui.label("Precio Venta ($):");
                ui.add(egui::TextEdit::singleline(&mut app.prod_precio_venta).desired_width(120.0));
                ui.end_row();
                ui.label("Stock Actual:");
                ui.add(egui::TextEdit::singleline(&mut app.prod_stock).desired_width(100.0));
                ui.end_row();
                ui.label("Stock Mínimo:");
                ui.add(egui::TextEdit::singleline(&mut app.prod_stock_min).desired_width(100.0));
                ui.end_row();
            });
            ui.label(RichText::new(&app.prod_mensaje_escaner).small().color(tema.accent));

            let puede_baja = app.usuario_actual.as_ref().map(|u| u.puede_baja_productos()).unwrap_or(false);
            ui.horizontal(|ui| {
                if ui.button("💾 Guardar Nuevo").clicked() { guardar_producto(app, false); }
                if ui.button("✏ Actualizar").clicked() { guardar_producto(app, true); }
                if ui.add_enabled(puede_baja, egui::Button::new("🔄 Activar/Baja")).clicked() {
                    if let Some(cod) = app.prod_seleccionado.clone() {
                        if let Some(mut p) = app.productos.iter().find(|x| x.codigo_producto == cod).cloned() {
                            p.estado = if p.esta_activo() { "Inactivo".to_string() } else { "Activo".to_string() };
                            let _ = db::actualizar_producto(&p);
                            app.recargar_datos_bd();
                        }
                    }
                }
                if ui.button("Nuevo / Limpiar").clicked() {
                    app.prod_seleccionado = None;
                    app.prod_codigo = app.generar_siguiente_codigo_producto();
                    app.prod_barras.clear();
                    app.prod_nombre.clear();
                    app.prod_desc.clear();
                    app.prod_precio_compra.clear();
                    app.prod_precio_venta.clear();
                    app.prod_stock = "0".to_string();
                }
            });
        });

        cols[1].group(|ui| {
            ui.heading("Catálogo de Productos");
            ui.horizontal(|ui| {
                ui.label("Filtrar:");
                ui.text_edit_singleline(&mut app.prod_filtro);
            });
            let f = app.prod_filtro.trim().to_lowercase();
            ScrollArea::vertical().id_salt("scroll_prods").max_height(460.0).show(ui, |ui| {
                for p in app.productos.clone() {
                    if !f.is_empty() && !p.nombre.to_lowercase().contains(&f) && !p.codigo_barras.contains(&f) && !p.codigo_producto.to_lowercase().contains(&f) {
                        continue;
                    }
                    let sel = app.prod_seleccionado.as_deref() == Some(&p.codigo_producto);
                    let lbl = format!("{} | {} | ${:.2} | Stock: {} | {}", p.codigo_producto, p.nombre, p.precio_venta, p.stock_actual, p.estado);
                    if ui.selectable_label(sel, lbl).clicked() {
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
                }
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
    let subs: Vec<&crate::models::Subcategoria> = app.subcategorias.iter().filter(|s| s.id_categoria == cat_id).collect();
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
        tasa_impuesto: 0.0, // Sin IVA
        stock_actual: stock,
        stock_minimo: stock_min,
        ruta_imagen: String::new(),
        estado: "Activo".to_string(),
    };

    if es_edicion {
        if let Err(e) = db::actualizar_producto(&p) {
            app.mostrar_alerta("Error al actualizar", &e.to_string());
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
            app.mostrar_alerta("Error al guardar", &e.to_string());
            return;
        }
    }
    app.recargar_datos_bd();
    app.prod_codigo = app.generar_siguiente_codigo_producto();
    app.mostrar_alerta("Producto Guardado", "Catálogo actualizado correctamente en Access.");
}

// =========================================================================
// F3 INVENTARIO
// =========================================================================

pub fn render_inventario(app: &mut PosApp, ui: &mut egui::Ui, _tema: ColoresTema) {
    ui.heading("F3 · Control de Inventario y Movimientos");
    ui.horizontal(|ui| {
        ui.label("Código Producto:");
        ui.add(egui::TextEdit::singleline(&mut app.inv_cod_producto).desired_width(120.0));
        egui::ComboBox::from_id_salt("combo_tipo_mov").selected_text(&app.inv_tipo_mov).show_ui(ui, |ui| {
            ui.selectable_value(&mut app.inv_tipo_mov, "Entrada".to_string(), "Entrada");
            ui.selectable_value(&mut app.inv_tipo_mov, "Salida".to_string(), "Salida");
            ui.selectable_value(&mut app.inv_tipo_mov, "Ajuste".to_string(), "Ajuste (Fijar stock)");
        });
        ui.label("Cantidad:");
        ui.add(egui::TextEdit::singleline(&mut app.inv_cantidad).desired_width(70.0));
        ui.label("Motivo:");
        ui.add(egui::TextEdit::singleline(&mut app.inv_motivo).desired_width(180.0));
        if ui.button("Aplicar Movimiento").clicked() {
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
                    motivo: app.inv_motivo.clone(),
                    fecha: Local::now().format("%Y-%m-%d").to_string(),
                    hora: Local::now().format("%H:%M:%S").to_string(),
                    responsable: app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_default(),
                };
                let _ = db::registrar_movimiento_stock(&prod.codigo_producto, nuevo, &mov);
                app.recargar_datos_bd();
            } else {
                app.mostrar_alerta("Producto no encontrado", "Verifique el código de producto.");
            }
        }
    });
    ui.separator();
    ui.columns(2, |cols| {
        cols[0].group(|ui| {
            ui.label(RichText::new("Existencias Actuales (clic para seleccionar):").strong());
            ScrollArea::vertical().id_salt("scroll_inv_ex").max_height(420.0).show(ui, |ui| {
                for p in &app.productos {
                    let col = if p.tiene_bajo_stock() { Color32::from_rgb(220, 38, 38) } else { Color32::from_rgb(22, 163, 74) };
                    if ui.selectable_label(false, RichText::new(format!("{} | {} | Stock: {} (Mín: {})", p.codigo_producto, p.nombre, p.stock_actual, p.stock_minimo)).color(col)).clicked() {
                        app.inv_cod_producto = p.codigo_producto.clone();
                    }
                }
            });
        });
        cols[1].group(|ui| {
            ui.label(RichText::new("Historial de Movimientos:").strong());
            ScrollArea::vertical().id_salt("scroll_inv_mov").max_height(420.0).show(ui, |ui| {
                for m in app.movimientos.iter().take(100) {
                    ui.label(format!("{} {} | {} | {} ({} -> {}) | {}", m.fecha, m.hora, m.codigo_producto, m.tipo_movimiento, m.stock_anterior, m.stock_nuevo, m.motivo));
                }
            });
        });
    });
}

// =========================================================================
// F4 DEVOLUCIONES
// =========================================================================

pub fn render_devoluciones(app: &mut PosApp, ui: &mut egui::Ui, _tema: ColoresTema) {
    ui.heading("F4 · Devoluciones y Reembolsos");
    ui.horizontal(|ui| {
        ui.label("Folio de Venta:");
        ui.add(egui::TextEdit::singleline(&mut app.dev_folio_buscar).desired_width(200.0));
        if ui.button("Buscar Venta").clicked() {
            let f = app.dev_folio_buscar.trim();
            app.dev_venta_encontrada = app.ventas.iter().find(|v| v.folio_venta.eq_ignore_ascii_case(f)).cloned();
            app.dev_detalles_venta = app.detalles_venta.iter().filter(|d| d.folio_venta.eq_ignore_ascii_case(f)).cloned().collect();
            app.dev_cantidades = vec!["0".to_string(); app.dev_detalles_venta.len()];
        }
    });

    if let Some(v) = app.dev_venta_encontrada.clone() {
        ui.label(RichText::new(format!("Venta {} | Fecha: {} | Total: ${:.2} | Estado: {}", v.folio_venta, v.fecha, v.total, v.estado)).strong());
        for (i, d) in app.dev_detalles_venta.iter().enumerate() {
            let disp = (d.cantidad - d.cantidad_devuelta).max(0);
            ui.horizontal(|ui| {
                ui.label(format!("{} (Comprados: {}, Disp. devolver: {}, P.U.: ${:.2}) -> Devolver:", d.nombre_producto, d.cantidad, disp, d.precio_unitario));
                if let Some(c) = app.dev_cantidades.get_mut(i) {
                    ui.add(egui::TextEdit::singleline(c).desired_width(60.0));
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Motivo:");
            ui.add(egui::TextEdit::singleline(&mut app.dev_motivo).desired_width(260.0));
            if ui.button("✓ Procesar Devolución").clicked() {
                procesar_devolucion(app, &v);
            }
        });
    }

    ui.separator();
    ui.label(RichText::new("Historial de Devoluciones:").strong());
    ScrollArea::vertical().id_salt("scroll_devs").max_height(260.0).show(ui, |ui| {
        for d in &app.devoluciones {
            ui.label(format!("{} | Venta: {} | {} {} | ${:.2} | {}", d.folio_devolucion, d.folio_venta, d.fecha, d.hora, d.total_reembolsado, d.motivo));
        }
    });
}

fn procesar_devolucion(app: &mut PosApp, venta: &Venta) {
    let mut detalles_dev = Vec::new();
    let mut movs = Vec::new();
    let mut total_reemb = 0.0;
    let fecha = Local::now().format("%Y-%m-%d").to_string();
    let hora = Local::now().format("%H:%M:%S").to_string();
    let folio_dev = app.generar_folio("DEV");
    let resp = app.usuario_actual.as_ref().map(|u| u.nombre_completo.clone()).unwrap_or_default();

    for (i, d) in app.dev_detalles_venta.iter().enumerate() {
        let cant = app.dev_cantidades.get(i).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(0);
        let disp = (d.cantidad - d.cantidad_devuelta).max(0);
        if cant > 0 && cant <= disp {
            let monto = (cant as f64) * d.precio_unitario;
            total_reemb += monto;
            detalles_dev.push(DetalleDevolucion {
                id_detalle_devolucion: format!("{}-{:02}", folio_dev, detalles_dev.len() + 1),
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
                tipo_movimiento: "Entrada".to_string(),
                cantidad: cant,
                stock_anterior: ant,
                stock_nuevo: ant + cant,
                motivo: format!("Devolución {}", folio_dev),
                fecha: fecha.clone(),
                hora: hora.clone(),
                responsable: resp.clone(),
            });
        }
    }
    if detalles_dev.is_empty() {
        app.mostrar_alerta("Sin cantidades", "Indique al menos una cantidad válida a devolver.");
        return;
    }
    let dev = Devolucion {
        folio_devolucion: folio_dev,
        folio_venta: venta.folio_venta.clone(),
        fecha,
        hora,
        tipo_devolucion: "Parcial".to_string(),
        motivo: if app.dev_motivo.trim().is_empty() { "Devolución en mostrador".to_string() } else { app.dev_motivo.trim().to_string() },
        total_reembolsado: total_reemb,
        autorizado_por: resp,
        estado: "Aplicada".to_string(),
    };
    if let Err(e) = db::registrar_devolucion_completa(&dev, &detalles_dev, &movs, "Con Devolución") {
        app.mostrar_alerta("Error", &e.to_string());
        return;
    }
    app.recargar_datos_bd();
    app.dev_venta_encontrada = None;
    app.mostrar_alerta("Devolución Aplicada", &format!("Reembolso registrado: ${:.2} MXN.", total_reemb));
}

// =========================================================================
// F5 REPORTES
// =========================================================================

pub fn render_reportes(app: &mut PosApp, ui: &mut egui::Ui, _tema: ColoresTema) {
    ui.heading("F5 · Reportes y Exportación");
    ui.horizontal(|ui| {
        for t in ["Ventas", "Inventario", "Devoluciones", "Resumen Ejecutivo"] {
            if ui.selectable_label(app.rep_tipo == t, t).clicked() {
                app.rep_tipo = t.to_string();
                app.rep_contenido = services::generar_reporte_texto(t, &app.nombre_tienda, &app.productos, &app.ventas, &app.devoluciones, &app.categorias);
            }
        }
        if ui.button("🔄 Actualizar").clicked() {
            app.rep_contenido = services::generar_reporte_texto(&app.rep_tipo, &app.nombre_tienda, &app.productos, &app.ventas, &app.devoluciones, &app.categorias);
        }
        if ui.button("📄 Exportar HTML Imprimible").clicked() {
            match services::exportar_reporte_archivo(&app.rep_tipo, &app.rep_contenido) {
                Ok(path) => app.mostrar_alerta("Reporte Exportado", &format!("Guardado en:\n{}", path.display())),
                Err(e) => app.mostrar_alerta("Error", &e.to_string()),
            }
        }
    });
    ui.separator();
    ScrollArea::vertical().id_salt("scroll_rep").show(ui, |ui| {
        ui.label(RichText::new(&app.rep_contenido).monospace().size(13.0));
    });
}

// =========================================================================
// F6 ASISTENTE IA
// =========================================================================

pub fn render_ia(app: &mut PosApp, ui: &mut egui::Ui, _tema: ColoresTema) {
    ui.heading("F6 · Asistente Inteligente de Negocio (IA)");
    ui.horizontal(|ui| {
        if ui.button("📊 Resumen Ejecutivo").clicked() {
            app.ia_salida = services::generar_resumen_ejecutivo_ia(&app.productos, &app.ventas, &app.devoluciones, &app.categorias);
        }
        if ui.button("📦 Plan Reabastecimiento").clicked() {
            app.ia_salida = services::generar_plan_reabastecimiento_ia(&app.productos, &app.detalles_venta);
        }
        if ui.button("📈 Análisis y Demanda").clicked() {
            app.ia_salida = services::generar_analisis_ventas_ia(&app.productos, &app.ventas, &app.detalles_venta);
        }
    });
    ui.horizontal(|ui| {
        ui.label("Consulta libre:");
        ui.add(egui::TextEdit::singleline(&mut app.ia_pregunta).desired_width(360.0));
        if ui.button("Consultar IA").clicked() {
            app.ia_salida = services::responder_consulta_ia(&app.ia_pregunta, &app.productos, &app.ventas, &app.detalles_venta, &app.devoluciones, &app.categorias);
        }
    });
    ui.separator();
    ScrollArea::vertical().id_salt("scroll_ia").show(ui, |ui| {
        ui.label(RichText::new(&app.ia_salida).monospace().size(13.0));
    });
}

// =========================================================================
// F7 CORTE / TABLERO
// =========================================================================

pub fn render_corte(app: &mut PosApp, ui: &mut egui::Ui, tema: ColoresTema) {
    ui.heading("F7 · Corte de Caja y Tablero Diario");
    let hoy = Local::now().format("%Y-%m-%d").to_string();
    let ventas_hoy: Vec<Venta> = app.ventas.iter().filter(|v| v.fecha == hoy).cloned().collect();

    let total_hoy: f64 = ventas_hoy.iter().map(|v| v.total).sum();
    let efectivo_hoy: f64 = ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Efectivo")).map(|v| v.total).sum();
    let tarjeta_hoy: f64 = ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Tarjeta")).map(|v| v.total).sum();
    let transf_hoy: f64 = ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Transferencia")).map(|v| v.total).sum();
    let com_hoy: f64 = ventas_hoy.iter().map(|v| v.impuestos).sum();
    let dev_hoy: f64 = app.devoluciones.iter().filter(|d| d.fecha == hoy).map(|d| d.total_reembolsado).sum();
    let esperado_caja = app.fondo_caja_inicial + efectivo_hoy - dev_hoy;

    ui.horizontal_wrapped(|ui| {
        kpi_card(ui, tema, "Ventas Hoy", &format!("${:.2} ({} tickets)", total_hoy, ventas_hoy.len()));
        kpi_card(ui, tema, "Efectivo", &format!("${:.2}", efectivo_hoy));
        kpi_card(ui, tema, "Tarjeta", &format!("${:.2}", tarjeta_hoy));
        kpi_card(ui, tema, "Transferencia", &format!("${:.2}", transf_hoy));
        kpi_card(ui, tema, "Com. Tarjeta", &format!("${:.2}", com_hoy));
        kpi_card(ui, tema, "Devoluciones Hoy", &format!("-${:.2}", dev_hoy));
        kpi_card(ui, tema, "Efectivo Esperado Caja", &format!("${:.2}", esperado_caja));
    });

    ui.add_space(8.0);
    let puede_fondo = app.usuario_actual.as_ref().map(|u| u.puede_editar_fondo_caja()).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.label("Fondo inicial en caja ($):");
        ui.add_enabled(puede_fondo, egui::TextEdit::singleline(&mut app.corte_fondo_input).desired_width(100.0));
        if ui.add_enabled(puede_fondo, egui::Button::new("Guardar Fondo")).clicked() {
            if let Ok(v) = app.corte_fondo_input.trim().parse::<f64>() {
                if v >= 0.0 {
                    app.fondo_caja_inicial = v;
                    let fmt = format!("{:.2}", v);
                    app.corte_fondo_input = fmt.clone();
                    let _ = db::guardar_configuracion("FONDO_CAJA_INICIAL", &fmt);
                    app.mostrar_alerta("Fondo Actualizado", &format!("Fondo de caja guardado: ${}", fmt));
                }
            }
        }
    });

    ui.separator();
    ui.label(RichText::new(format!("Ventas de Hoy ({}):", hoy)).strong());
    ScrollArea::vertical().id_salt("scroll_corte").show(ui, |ui| {
        for v in ventas_hoy {
            ui.label(format!("{} | {} | Cajero: {} | {} | Total: ${:.2} (Com. Tarjeta: ${:.2})", v.folio_venta, v.hora, v.cajero, v.metodo_pago, v.total, v.impuestos));
        }
    });
}

fn kpi_card(ui: &mut egui::Ui, tema: ColoresTema, titulo: &str, valor: &str) {
    egui::Frame::new()
        .fill(tema.card)
        .stroke(egui::Stroke::new(1.0_f32, tema.border))
        .corner_radius(6.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(RichText::new(titulo).small().color(tema.muted));
            ui.label(RichText::new(valor).strong().size(15.0).color(tema.accent));
        });
}

// =========================================================================
// F8 ADMIN / CAJEROS / PALETA / COMISIÓN TARJETA
// =========================================================================

pub fn render_admin(app: &mut PosApp, ui: &mut egui::Ui, _tema: ColoresTema) {
    ui.heading("F8 · Administración, Cajeros, Comisión Tarjeta y Paleta");
    ui.group(|ui| {
        ui.label(RichText::new("Datos del Negocio, Comisión Tarjeta y Tema:").strong());
        ui.horizontal(|ui| {
            ui.label("Nombre tienda:");
            ui.add(egui::TextEdit::singleline(&mut app.admin_nombre_tienda_input).desired_width(240.0));
            if ui.button("Guardar Nombre").clicked() {
                let n = app.admin_nombre_tienda_input.trim().to_string();
                if !n.is_empty() {
                    app.nombre_tienda = n.clone();
                    let _ = db::guardar_configuracion("NOMBRE_NEGOCIO", &n);
                    app.mostrar_alerta("Nombre Guardado", &n);
                }
            }
            ui.separator();
            ui.label("Comisión Tarjeta (%):");
            ui.add(egui::TextEdit::singleline(&mut app.admin_comision_tarjeta_input).desired_width(70.0));
            if ui.button("Guardar Comisión").clicked() {
                let raw = app.admin_comision_tarjeta_input.trim();
                let val = if raw.is_empty() { Ok(0.0) } else { raw.parse::<f64>() };
                match val {
                    Ok(v) if v >= 0.0 && v.is_finite() => {
                        app.comision_tarjeta_pct = v;
                        let fmt = format!("{:.2}", v);
                        app.admin_comision_tarjeta_input = fmt.clone();
                        let _ = db::guardar_configuracion("COMISION_TARJETA_PCT", &fmt);
                        app.mostrar_alerta("Comisión Guardada", &format!("Comisión Tarjeta: {}% (0 = sin comisión).", fmt));
                    }
                    _ => app.mostrar_alerta("Valor inválido", "Ingrese un porcentaje >= 0."),
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Paleta:");
            for p in PaletaColores::todas() {
                if ui.selectable_label(app.paleta == p, p.nombre_amigable()).clicked() {
                    app.paleta = p;
                    let _ = db::guardar_configuracion("PALETA_COLORES", p.clave());
                }
            }
        });
    });

    ui.add_space(8.0);
    ui.columns(2, |cols| {
        cols[0].group(|ui| {
            ui.label(RichText::new("Alta / Edición de Usuario / Cajero:").strong());
            egui::Grid::new("grid_usr").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Usuario:"); ui.text_edit_singleline(&mut app.usr_usuario); ui.end_row();
                ui.label("Nombre:"); ui.text_edit_singleline(&mut app.usr_nombre); ui.end_row();
                ui.label("Nueva Clave/PIN:"); ui.add(egui::TextEdit::singleline(&mut app.usr_clave).password(true)); ui.end_row();
                ui.label("Rol:");
                egui::ComboBox::from_id_salt("combo_rol_usr").selected_text(&app.usr_rol).show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.usr_rol, "Cajero".to_string(), "Cajero");
                    ui.selectable_value(&mut app.usr_rol, "Administrador".to_string(), "Administrador");
                });
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut app.usr_perm_ventas, "Ventas");
                ui.checkbox(&mut app.usr_perm_descuento, "Descuentos");
                ui.checkbox(&mut app.usr_perm_productos, "Productos");
                ui.checkbox(&mut app.usr_perm_inventario, "Inventario");
                ui.checkbox(&mut app.usr_perm_devoluciones, "Devoluciones");
                ui.checkbox(&mut app.usr_perm_reportes, "Reportes");
                ui.checkbox(&mut app.usr_perm_ia, "IA");
                ui.checkbox(&mut app.usr_perm_corte, "Corte");
                ui.checkbox(&mut app.usr_perm_baja_productos, "Baja Prod.");
                ui.checkbox(&mut app.usr_perm_editar_fondo_caja, "Fondo Caja");
                ui.checkbox(&mut app.usr_perm_admin, "Admin");
            });
            ui.horizontal(|ui| {
                if ui.button("💾 Crear Usuario").clicked() { guardar_usuario(app, false); }
                if ui.button("✏ Actualizar").clicked() { guardar_usuario(app, true); }
                if ui.button("🔄 Activar/Desactivar").clicked() {
                    if let Some(id) = app.usr_sel_id.clone() {
                        if let Some(mut u) = app.usuarios.iter().find(|x| x.id_usuario == id).cloned() {
                            u.estado = if u.esta_activo() { "Inactivo".to_string() } else { "Activo".to_string() };
                            let _ = db::actualizar_usuario(&u);
                            app.recargar_datos_bd();
                        }
                    }
                }
            });
        });

        cols[1].group(|ui| {
            ui.label(RichText::new("Usuarios Registrados:").strong());
            ScrollArea::vertical().id_salt("scroll_usrs").max_height(320.0).show(ui, |ui| {
                for u in app.usuarios.clone() {
                    let sel = app.usr_sel_id.as_deref() == Some(&u.id_usuario);
                    if ui.selectable_label(sel, format!("{} | @{} ({}) | {} | {}", u.nombre_completo, u.usuario, u.rol, u.estado, u.permisos_resumen())).clicked() {
                        app.usr_sel_id = Some(u.id_usuario);
                        app.usr_usuario = u.usuario;
                        app.usr_nombre = u.nombre_completo;
                        app.usr_clave.clear();
                        app.usr_rol = u.rol;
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
                }
            });
        });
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
        let id = format!("USR-{:02}", app.usuarios.len() + 1);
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
            app.mostrar_alerta("Error", &e.to_string());
            return;
        }
    }
    app.usr_clave.clear();
    app.recargar_datos_bd();
    app.mostrar_alerta("Usuario Guardado", "Permisos y usuario guardados en Access.");
}
