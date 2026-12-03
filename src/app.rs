use crate::db;
use crate::models::{
    Categoria, ColoresTema, DetalleVenta, Devolucion, MovimientoInventario, PaletaColores,
    Producto, Subcategoria, UsuarioPOS, Venta,
};
use crate::panels;
use crate::services;
use chrono::Local;
use eframe::egui::{self, Color32, Key, RichText, Stroke, Vec2};
use std::sync::atomic::{AtomicUsize, Ordering};

static SEQ_FOLIO: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Setup,
    Login,
    Ventas,
    Productos,
    Inventario,
    Devoluciones,
    Reportes,
    Ia,
    Corte,
    Admin,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModalCierre {
    Ninguno,
    Advertencia1,
    Confirmacion2,
    BackupListo,
}

pub struct PosApp {
    // Catálogos y datos en memoria
    pub categorias: Vec<Categoria>,
    pub subcategorias: Vec<Subcategoria>,
    pub productos: Vec<Producto>,
    pub movimientos: Vec<MovimientoInventario>,
    pub ventas: Vec<Venta>,
    pub detalles_venta: Vec<DetalleVenta>,
    pub devoluciones: Vec<Devolucion>,
    pub usuarios: Vec<UsuarioPOS>,

    // Estado general
    pub panel: Panel,
    pub usuario_actual: Option<UsuarioPOS>,
    pub paleta: PaletaColores,
    pub nombre_tienda: String,
    pub fondo_caja_inicial: f64,
    pub comision_tarjeta_pct: f64,
    pub mensaje_alerta: Option<(String, String)>,
    pub modal_cierre: ModalCierre,
    pub ruta_ultimo_backup: String,
    pub permitir_cerrar_ahora: bool,

    // Setup inicial
    pub setup_tienda: String,
    pub setup_fondo: String,
    pub setup_comision_tarjeta: String,
    pub setup_admin_nombre: String,
    pub setup_admin_usuario: String,
    pub setup_admin_clave: String,
    pub setup_admin_confirmar: String,
    pub setup_caj_nombre: String,
    pub setup_caj_usuario: String,
    pub setup_caj_clave: String,
    pub setup_caj_baja_prod: bool,
    pub setup_caj_fondo_caja: bool,
    pub setup_cajeros_borrador: Vec<UsuarioPOS>,
    pub setup_cajero_sel: Option<usize>,
    pub setup_mensaje: String,

    // Login
    pub login_idx_usuario: usize,
    pub login_usuario_manual: String,
    pub login_clave: String,
    pub login_mensaje: String,

    // F1 Ventas
    pub venta_busqueda: String,
    pub venta_descuento_pct: String,
    pub venta_metodo_pago: String,
    pub venta_pago_recibido: String,
    pub venta_cliente: String,
    pub venta_carrito: Vec<DetalleVenta>,
    pub venta_ticket_actual: String,
    pub venta_sugerencia_ia: String,

    // F2 Productos
    pub prod_filtro: String,
    pub prod_seleccionado: Option<String>,
    pub prod_codigo: String,
    pub prod_barras: String,
    pub prod_nombre: String,
    pub prod_desc: String,
    pub prod_cat_idx: usize,
    pub prod_sub_idx: usize,
    pub prod_unidad: String,
    pub prod_precio_compra: String,
    pub prod_precio_venta: String,
    pub prod_stock: String,
    pub prod_stock_min: String,
    pub prod_mensaje_escaner: String,

    // F3 Inventario
    pub inv_filtro: String,
    pub inv_cod_producto: String,
    pub inv_tipo_mov: String,
    pub inv_cantidad: String,
    pub inv_motivo: String,

    // F4 Devoluciones
    pub dev_folio_buscar: String,
    pub dev_venta_encontrada: Option<Venta>,
    pub dev_detalles_venta: Vec<DetalleVenta>,
    pub dev_cantidades: Vec<String>,
    pub dev_motivo: String,

    // F5 Reportes
    pub rep_tipo: String,
    pub rep_contenido: String,

    // F6 IA
    pub ia_pregunta: String,
    pub ia_salida: String,

    // F7 Corte
    pub corte_fondo_input: String,

    // F8 Admin
    pub admin_nombre_tienda_input: String,
    pub admin_comision_tarjeta_input: String,
    pub usr_sel_id: Option<String>,
    pub usr_usuario: String,
    pub usr_nombre: String,
    pub usr_clave: String,
    pub usr_rol: String,
    pub usr_perm_ventas: bool,
    pub usr_perm_descuento: bool,
    pub usr_perm_productos: bool,
    pub usr_perm_inventario: bool,
    pub usr_perm_devoluciones: bool,
    pub usr_perm_reportes: bool,
    pub usr_perm_ia: bool,
    pub usr_perm_corte: bool,
    pub usr_perm_admin: bool,
    pub usr_perm_baja_productos: bool,
    pub usr_perm_editar_fondo_caja: bool,
}

impl PosApp {
    pub fn new() -> Self {
        let _ = db::inicializar_base_datos();
        let categorias = db::cargar_categorias();
        let subcategorias = db::cargar_subcategorias();
        let productos = db::cargar_productos();
        let movimientos = db::cargar_movimientos();
        let ventas = db::cargar_ventas();
        let detalles_venta = db::cargar_detalles_venta();
        let devoluciones = db::cargar_devoluciones();
        let usuarios = db::cargar_usuarios();

        let paleta = PaletaColores::desde_clave(&db::obtener_configuracion(
            "PALETA_COLORES",
            "ELEVENTA_AZUL",
        ));
        let nombre_tienda = db::obtener_configuracion(
            "NOMBRE_NEGOCIO",
            "Minisúper y Abarrotes 'El Progreso'",
        );
        let fondo_str = db::obtener_configuracion("FONDO_CAJA_INICIAL", "500.00");
        let fondo_caja_inicial = fondo_str.trim().parse::<f64>().unwrap_or(500.0).max(0.0);
        let com_str = db::obtener_configuracion("COMISION_TARJETA_PCT", "0.00");
        let comision_tarjeta_pct = com_str.trim().parse::<f64>().unwrap_or(0.0).max(0.0);
        let com_fmt = format!("{:.2}", comision_tarjeta_pct);

        let primera = db::es_primera_ejecucion();
        let ia_resumen = services::generar_resumen_ejecutivo_ia(
            &productos,
            &ventas,
            &devoluciones,
            &categorias,
        );
        let rep_inicial = services::generar_reporte_texto(
            "Ventas",
            &nombre_tienda,
            &productos,
            &ventas,
            &devoluciones,
            &categorias,
        );

        let mut app = Self {
            categorias,
            subcategorias,
            productos,
            movimientos,
            ventas,
            detalles_venta,
            devoluciones,
            usuarios,
            panel: if primera { Panel::Setup } else { Panel::Login },
            usuario_actual: None,
            paleta,
            nombre_tienda: nombre_tienda.clone(),
            fondo_caja_inicial,
            comision_tarjeta_pct,
            mensaje_alerta: None,
            modal_cierre: ModalCierre::Ninguno,
            ruta_ultimo_backup: String::new(),
            permitir_cerrar_ahora: false,
            setup_tienda: String::new(),
            setup_fondo: format!("{:.2}", fondo_caja_inicial),
            setup_comision_tarjeta: com_fmt.clone(),
            setup_admin_nombre: String::new(),
            setup_admin_usuario: "admin".to_string(),
            setup_admin_clave: String::new(),
            setup_admin_confirmar: String::new(),
            setup_caj_nombre: String::new(),
            setup_caj_usuario: String::new(),
            setup_caj_clave: String::new(),
            setup_caj_baja_prod: false,
            setup_caj_fondo_caja: false,
            setup_cajeros_borrador: Vec::new(),
            setup_cajero_sel: None,
            setup_mensaje: "Complete el nombre de la tienda, comisión de tarjeta (0 = sin comisión), Administrador y cajeros.".to_string(),
            login_idx_usuario: 0,
            login_usuario_manual: String::new(),
            login_clave: String::new(),
            login_mensaje: "Seleccione su usuario e ingrese su contraseña/PIN para entrar a caja.".to_string(),
            venta_busqueda: String::new(),
            venta_descuento_pct: "0".to_string(),
            venta_metodo_pago: "Efectivo".to_string(),
            venta_pago_recibido: String::new(),
            venta_cliente: "Público en General".to_string(),
            venta_carrito: Vec::new(),
            venta_ticket_actual: String::new(),
            venta_sugerencia_ia: "Escanea un código de barras o busca un producto para iniciar la venta.".to_string(),
            prod_filtro: String::new(),
            prod_seleccionado: None,
            prod_codigo: String::new(),
            prod_barras: String::new(),
            prod_nombre: String::new(),
            prod_desc: String::new(),
            prod_cat_idx: 0,
            prod_sub_idx: 0,
            prod_unidad: "Pieza".to_string(),
            prod_precio_compra: String::new(),
            prod_precio_venta: String::new(),
            prod_stock: "0".to_string(),
            prod_stock_min: "5".to_string(),
            prod_mensaje_escaner: String::new(),
            inv_filtro: String::new(),
            inv_cod_producto: String::new(),
            inv_tipo_mov: "Entrada".to_string(),
            inv_cantidad: "1".to_string(),
            inv_motivo: "Reabastecimiento manual".to_string(),
            dev_folio_buscar: String::new(),
            dev_venta_encontrada: None,
            dev_detalles_venta: Vec::new(),
            dev_cantidades: Vec::new(),
            dev_motivo: String::new(),
            rep_tipo: "Ventas".to_string(),
            rep_contenido: rep_inicial,
            ia_pregunta: String::new(),
            ia_salida: ia_resumen,
            corte_fondo_input: format!("{:.2}", fondo_caja_inicial),
            admin_nombre_tienda_input: nombre_tienda,
            admin_comision_tarjeta_input: com_fmt,
            usr_sel_id: None,
            usr_usuario: String::new(),
            usr_nombre: String::new(),
            usr_clave: String::new(),
            usr_rol: "Cajero".to_string(),
            usr_perm_ventas: true,
            usr_perm_descuento: true,
            usr_perm_productos: true,
            usr_perm_inventario: true,
            usr_perm_devoluciones: true,
            usr_perm_reportes: true,
            usr_perm_ia: true,
            usr_perm_corte: true,
            usr_perm_admin: false,
            usr_perm_baja_productos: false,
            usr_perm_editar_fondo_caja: false,
        };
        app.prod_codigo = app.generar_siguiente_codigo_producto();
        app
    }

    pub fn generar_folio(&self, prefijo: &str) -> String {
        let n = SEQ_FOLIO.fetch_add(1, Ordering::Relaxed);
        let ts = Local::now().format("%y%m%d%H%M%S");
        format!("{}-{}-{:03}", prefijo, ts, n % 1000)
    }

    pub fn generar_siguiente_codigo_producto(&self) -> String {
        format!("PROD-{:04}", self.productos.len() + 1)
    }

    pub fn recargar_datos_bd(&mut self) {
        self.productos = db::cargar_productos();
        self.movimientos = db::cargar_movimientos();
        self.ventas = db::cargar_ventas();
        self.detalles_venta = db::cargar_detalles_venta();
        self.devoluciones = db::cargar_devoluciones();
        self.usuarios = db::cargar_usuarios();
    }

    pub fn mostrar_alerta(&mut self, titulo: &str, mensaje: &str) {
        self.mensaje_alerta = Some((titulo.to_string(), mensaje.to_string()));
    }

    pub fn calcular_comision_tarjeta(&self, base: f64) -> f64 {
        if self.venta_metodo_pago.eq_ignore_ascii_case("Tarjeta") && self.comision_tarjeta_pct > 0.0 {
            ((base * (self.comision_tarjeta_pct / 100.0)) * 100.0).round() / 100.0
        } else {
            0.0
        }
    }

    pub fn resumen_carrito(&mut self) -> (f64, f64, f64, f64) {
        let pct_desc = self
            .venta_descuento_pct
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0)
            .clamp(0.0, 100.0);
        let mut subtotal = 0.0;
        let mut descuento = 0.0;
        let mut base_total = 0.0;
        for dv in &mut self.venta_carrito {
            dv.recalcular_importes(pct_desc);
            subtotal += (dv.cantidad as f64) * dv.precio_unitario;
            descuento += dv.descuento_linea;
            base_total += dv.importe_linea;
        }
        let comision = self.calcular_comision_tarjeta(base_total);
        let total = base_total + comision;
        (subtotal, descuento, comision, total)
    }

    fn aplicar_tema_egui(&self, ctx: &egui::Context) -> ColoresTema {
        let c = self.paleta.colores();
        let mut visuals = if c.es_oscuro {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = c.bg;
        visuals.window_fill = c.card;
        visuals.extreme_bg_color = c.card_alt;
        visuals.widgets.noninteractive.bg_fill = c.card;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, c.text);
        visuals.widgets.inactive.bg_fill = c.card_alt;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, c.text);
        visuals.widgets.hovered.bg_fill = c.accent;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.selection.bg_fill = c.accent;
        ctx.set_visuals(visuals);
        c
    }

    fn manejar_atajos_teclado(&mut self, ctx: &egui::Context) {
        if self.usuario_actual.is_none() || self.panel == Panel::Setup || self.panel == Panel::Login {
            return;
        }
        let u = self.usuario_actual.clone().unwrap();
        let mut ir_a: Option<(Panel, bool, &str)> = None;
        ctx.input(|i| {
            if i.key_pressed(Key::F1) { ir_a = Some((Panel::Ventas, u.puede_ventas(), "F1 Ventas")); }
            else if i.key_pressed(Key::F2) { ir_a = Some((Panel::Productos, u.puede_productos(), "F2 Productos")); }
            else if i.key_pressed(Key::F3) { ir_a = Some((Panel::Inventario, u.puede_inventario(), "F3 Inventario")); }
            else if i.key_pressed(Key::F4) { ir_a = Some((Panel::Devoluciones, u.puede_devoluciones(), "F4 Devoluciones")); }
            else if i.key_pressed(Key::F5) { ir_a = Some((Panel::Reportes, u.puede_reportes(), "F5 Reportes")); }
            else if i.key_pressed(Key::F6) { ir_a = Some((Panel::Ia, u.puede_ia(), "F6 Asistente IA")); }
            else if i.key_pressed(Key::F7) { ir_a = Some((Panel::Corte, u.puede_corte(), "F7 Corte / Tablero")); }
            else if i.key_pressed(Key::F8) { ir_a = Some((Panel::Admin, u.puede_admin(), "F8 Admin")); }
        });
        if let Some((dest, permitido, nombre)) = ir_a {
            if permitido {
                self.panel = dest;
            } else {
                self.mostrar_alerta("Acceso restringido", &format!("Tu usuario no tiene permiso para {}.", nombre));
            }
        }
    }
}

impl eframe::App for PosApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Interceptar cierre para doble confirmación + backup local
        if !self.permitir_cerrar_ahora && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.modal_cierre == ModalCierre::Ninguno {
                self.modal_cierre = ModalCierre::Advertencia1;
            }
        }

        let tema = self.aplicar_tema_egui(ctx);
        self.manejar_atajos_teclado(ctx);

        // Barra superior (Header + Cinta F1-F8)
        egui::TopBottomPanel::top("header_pos")
            .frame(egui::Frame::new().fill(tema.header_1).inner_margin(10.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} — POS (Rust)", self.nombre_tienda.to_uppercase()))
                            .size(18.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let hora = Local::now().format("%d/%m/%Y %H:%M:%S").to_string();
                        ui.label(RichText::new(hora).color(Color32::from_gray(220)));
                        ui.separator();
                        if ui.button("🎨 Tema").clicked() {
                            self.paleta = self.paleta.siguiente();
                            let _ = db::guardar_configuracion("PALETA_COLORES", self.paleta.clave());
                        }
                        if let Some(u) = self.usuario_actual.clone() {
                            if ui.button("Cerrar Sesión").clicked() {
                                self.usuario_actual = None;
                                self.panel = Panel::Login;
                                self.login_clave.clear();
                                self.login_mensaje = "Sesión cerrada. Seleccione un usuario para continuar.".to_string();
                            }
                            ui.label(
                                RichText::new(format!("👤 {} ({})", u.nombre_completo, u.rol))
                                    .color(Color32::WHITE)
                                    .strong(),
                            );
                        } else {
                            ui.label(RichText::new("👤 Sin sesión activa").color(Color32::from_gray(210)));
                        }
                    });
                });

                if self.usuario_actual.is_some() && self.panel != Panel::Setup && self.panel != Panel::Login {
                    ui.add_space(6.0);
                    egui::Frame::new().fill(tema.ribbon).inner_margin(6.0).corner_radius(4.0).show(ui, |ui| {
                        let u = self.usuario_actual.clone().unwrap();
                        ui.horizontal_wrapped(|ui| {
                            let botones = [
                                (Panel::Ventas, "F1 Ventas", u.puede_ventas()),
                                (Panel::Productos, "F2 Productos", u.puede_productos()),
                                (Panel::Inventario, "F3 Inventario", u.puede_inventario()),
                                (Panel::Devoluciones, "F4 Devoluciones", u.puede_devoluciones()),
                                (Panel::Reportes, "F5 Reportes", u.puede_reportes()),
                                (Panel::Ia, "F6 IA", u.puede_ia()),
                                (Panel::Corte, "F7 Corte/Tablero", u.puede_corte()),
                                (Panel::Admin, "F8 Admin/Cajeros", u.puede_admin()),
                            ];
                            for (p, label, perm) in botones {
                                let activo = self.panel == p;
                                let bg = if activo { tema.tab_active } else { tema.accent };
                                let txt_col = if activo && !tema.es_oscuro { Color32::BLACK } else { Color32::WHITE };
                                let btn = egui::Button::new(RichText::new(label).strong().color(txt_col))
                                    .fill(bg)
                                    .min_size(Vec2::new(115.0, 30.0));
                                if ui.add_enabled(perm, btn).clicked() {
                                    self.panel = p;
                                }
                            }
                        });
                    });
                }
            });

        // Contenido principal
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(tema.bg).inner_margin(12.0))
            .show(ctx, |ui| {
                match self.panel {
                    Panel::Setup => panels::render_setup(self, ui, tema),
                    Panel::Login => panels::render_login(self, ui, tema),
                    Panel::Ventas => panels::render_ventas(self, ui, tema),
                    Panel::Productos => panels::render_productos(self, ui, tema),
                    Panel::Inventario => panels::render_inventario(self, ui, tema),
                    Panel::Devoluciones => panels::render_devoluciones(self, ui, tema),
                    Panel::Reportes => panels::render_reportes(self, ui, tema),
                    Panel::Ia => panels::render_ia(self, ui, tema),
                    Panel::Corte => panels::render_corte(self, ui, tema),
                    Panel::Admin => panels::render_admin(self, ui, tema),
                }
            });

        // Modal de alerta general
        if let Some((titulo, msg)) = self.mensaje_alerta.clone() {
            egui::Window::new(titulo)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(msg);
                    ui.add_space(10.0);
                    if ui.button("Aceptar").clicked() {
                        self.mensaje_alerta = None;
                    }
                });
        }

        // Modales de doble confirmación de cierre + backup local
        match self.modal_cierre {
            ModalCierre::Ninguno => {}
            ModalCierre::Advertencia1 => {
                egui::Window::new(format!("Advertencia de Cierre — {}", self.nombre_tienda))
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(RichText::new("¿Está seguro de que desea cerrar el Punto de Venta?").strong());
                        ui.add_space(4.0);
                        ui.label("Verifique que no queden ventas o cobros pendientes antes de salir.");
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui.button("Sí, continuar").clicked() {
                                self.modal_cierre = ModalCierre::Confirmacion2;
                            }
                            if ui.button("Cancelar").clicked() {
                                self.modal_cierre = ModalCierre::Ninguno;
                            }
                        });
                    });
            }
            ModalCierre::Confirmacion2 => {
                egui::Window::new("Segunda Confirmación — Cerrar POS")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(RichText::new("Confirmación final requerida para salir").strong());
                        ui.add_space(4.0);
                        ui.label("Al confirmar, se realizará un respaldo local completo de la base de datos Access (.accdb y .sql) y se cerrará el sistema.");
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui.button("Sí, hacer backup y cerrar").clicked() {
                                let _ = db::exportar_respaldo_productos_sql(&self.productos);
                                match db::crear_backup_local() {
                                    Ok(path) => {
                                        self.ruta_ultimo_backup = path.display().to_string();
                                        self.modal_cierre = ModalCierre::BackupListo;
                                    }
                                    Err(e) => {
                                        self.ruta_ultimo_backup = format!("Error al respaldar: {}", e);
                                        self.modal_cierre = ModalCierre::BackupListo;
                                    }
                                }
                            }
                            if ui.button("No, volver al POS").clicked() {
                                self.modal_cierre = ModalCierre::Ninguno;
                            }
                        });
                    });
            }
            ModalCierre::BackupListo => {
                egui::Window::new("Backup Local Completado")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label("Respaldo local guardado antes de cerrar:");
                        ui.label(RichText::new(&self.ruta_ultimo_backup).monospace());
                        ui.add_space(10.0);
                        if ui.button("Cerrar Sistema").clicked() {
                            self.permitir_cerrar_ahora = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
            }
        }
    }
}
