use crate::db;
use crate::models::{
    Categoria, ColoresTema, DetalleVenta, Devolucion, MovimientoInventario, PaletaColores,
    Producto, Subcategoria, UsuarioPOS, Venta,
};
use crate::panels;
use crate::panels_extra;
use crate::services;
use chrono::Local;
use eframe::egui::{self, Color32, CornerRadius, Key, RichText, Stroke, Vec2};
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
    pub tema_aplicado: Option<PaletaColores>,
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
    pub venta_escaner: String,
    pub venta_cantidad: String,
    pub venta_busqueda: String,
    pub venta_cat_filtro_idx: usize,
    pub venta_tab_derecha: usize, // 0 = Catálogo Rápido, 1 = Último Ticket
    pub venta_carrito_sel: Option<usize>,
    pub venta_catalogo_sel: Option<String>,
    pub venta_descuento_pct: String,
    pub venta_metodo_pago: String,
    pub venta_pago_recibido: String,
    pub venta_cliente: String,
    pub venta_carrito: Vec<DetalleVenta>,
    pub venta_ticket_actual: String,
    pub venta_detalle_prod: String,
    pub venta_sugerencia_ia: String,
    pub focus_venta_escaner: bool,
    pub focus_venta_buscar: bool,
    pub focus_venta_desc: bool,
    pub focus_venta_pago: bool,

    // F2 Productos + Categorías/Subcategorías
    pub prod_tab: usize, // 0 = Productos, 1 = Categorías y Subcategorías
    pub prod_filtro: String,
    pub prod_filtro_cat_idx: usize,
    pub prod_filtro_estado: String,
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

    pub cat_sel_id: Option<String>,
    pub cat_id: String,
    pub cat_nombre: String,
    pub cat_desc: String,
    pub cat_pasillo: String,
    pub sub_sel_id: Option<String>,
    pub sub_id: String,
    pub sub_cat_idx: usize,
    pub sub_nombre: String,
    pub sub_desc: String,

    // F3 Inventario
    pub inv_cod_producto: String,
    pub inv_info_prod: String,
    pub inv_tipo_mov: String,
    pub inv_cantidad: String,
    pub inv_motivo: String,
    pub inv_stock_min_edit: String,
    pub inv_filtro_estado: String,

    // F4 Devoluciones
    pub dev_folio_buscar: String,
    pub dev_venta_sel_folio: Option<String>,
    pub dev_detalle_sel_idx: Option<usize>,
    pub dev_cant_parcial: String,
    pub dev_motivo: String,
    pub dev_comprobante: String,

    // F5 Reportes
    pub rep_tipo: String,
    pub rep_contenido: String,
    pub rep_font_size: f32,

    // F6 IA
    pub ia_api_key: String,
    pub ia_pregunta: String,
    pub ia_salida: String,

    // F7 Corte
    pub corte_fondo_input: String,
    pub corte_resumen: String,

    // F8 Admin
    pub admin_tab: usize, // 0 = Cajeros y Permisos, 1 = Paleta y Negocio
    pub admin_nombre_tienda_input: String,
    pub admin_comision_tarjeta_input: String,
    pub usr_sel_id: Option<String>,
    pub usr_id: String,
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
        let snap = db::inicializar_y_cargar_inicio();
        let categorias = snap.categorias;
        let subcategorias = snap.subcategorias;
        let productos = snap.productos;
        let movimientos = snap.movimientos;
        let ventas = snap.ventas;
        let detalles_venta = snap.detalles_venta;
        let devoluciones = snap.devoluciones;
        let usuarios = snap.usuarios;

        let paleta = PaletaColores::desde_clave(&snap.paleta_clave);
        let nombre_tienda = snap.nombre_tienda;
        let fondo_caja_inicial = snap.fondo_caja_inicial;
        let comision_tarjeta_pct = snap.comision_tarjeta_pct;
        let com_fmt = format!("{:.2}", comision_tarjeta_pct);

        let primera = snap.es_primera_ejecucion;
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

        let primer_login_usr = usuarios
            .iter()
            .find(|u| u.esta_activo())
            .map(|u| u.usuario.clone())
            .unwrap_or_default();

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
            tema_aplicado: None,
            nombre_tienda: nombre_tienda.clone(),
            fondo_caja_inicial,
            comision_tarjeta_pct,
            mensaje_alerta: None,
            modal_cierre: ModalCierre::Ninguno,
            ruta_ultimo_backup: String::new(),
            permitir_cerrar_ahora: false,
            setup_tienda: String::new(),
            setup_fondo: format!("{:.2}", fondo_caja_inicial),
            setup_comision_tarjeta: "0".to_string(),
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
            setup_mensaje: "Complete el nombre de la tienda, la contraseña del Administrador y agregue sus cajeros.".to_string(),
            login_idx_usuario: 0,
            login_usuario_manual: primer_login_usr,
            login_clave: String::new(),
            login_mensaje: "Seleccione su usuario e ingrese su contraseña para iniciar caja.".to_string(),
            venta_escaner: String::new(),
            venta_cantidad: "1".to_string(),
            venta_busqueda: String::new(),
            venta_cat_filtro_idx: 0,
            venta_tab_derecha: 0,
            venta_carrito_sel: None,
            venta_catalogo_sel: None,
            venta_descuento_pct: "0".to_string(),
            venta_metodo_pago: "Efectivo".to_string(),
            venta_pago_recibido: String::new(),
            venta_cliente: "Público en General".to_string(),
            venta_carrito: Vec::new(),
            venta_ticket_actual: String::new(),
            venta_detalle_prod: "Listo para cobrar: escanee un código de barras o elija del catálogo rápido.".to_string(),
            venta_sugerencia_ia: "★ IA Sugerencia: Lista para analizar su ticket actual.".to_string(),
            focus_venta_escaner: false,
            focus_venta_buscar: false,
            focus_venta_desc: false,
            focus_venta_pago: false,
            prod_tab: 0,
            prod_filtro: String::new(),
            prod_filtro_cat_idx: 0,
            prod_filtro_estado: "Todos".to_string(),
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
            prod_stock: "10".to_string(),
            prod_stock_min: "5".to_string(),
            prod_mensaje_escaner: "Listo: pase el código de barras por el lector.".to_string(),
            cat_sel_id: None,
            cat_id: String::new(),
            cat_nombre: String::new(),
            cat_desc: String::new(),
            cat_pasillo: String::new(),
            sub_sel_id: None,
            sub_id: String::new(),
            sub_cat_idx: 0,
            sub_nombre: String::new(),
            sub_desc: String::new(),
            inv_cod_producto: String::new(),
            inv_info_prod: "Seleccione un artículo en la tabla o escanee su código.".to_string(),
            inv_tipo_mov: "Entrada".to_string(),
            inv_cantidad: "10".to_string(),
            inv_motivo: String::new(),
            inv_stock_min_edit: "5".to_string(),
            inv_filtro_estado: "Todos".to_string(),
            dev_folio_buscar: String::new(),
            dev_venta_sel_folio: None,
            dev_detalle_sel_idx: None,
            dev_cant_parcial: "1".to_string(),
            dev_motivo: String::new(),
            dev_comprobante: String::new(),
            rep_tipo: "Ventas".to_string(),
            rep_contenido: rep_inicial,
            rep_font_size: 13.0,
            ia_api_key: String::new(),
            ia_pregunta: String::new(),
            ia_salida: ia_resumen,
            corte_fondo_input: format!("{:.2}", fondo_caja_inicial),
            corte_resumen: String::new(),
            admin_tab: 0,
            admin_nombre_tienda_input: nombre_tienda,
            admin_comision_tarjeta_input: com_fmt,
            usr_sel_id: None,
            usr_id: String::new(),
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
        app.usr_id = app.generar_siguiente_id_usuario();
        app.regenerar_resumen_corte();
        app
    }

    pub fn generar_folio(&self, prefijo: &str) -> String {
        let n = SEQ_FOLIO.fetch_add(1, Ordering::Relaxed);
        let ts = Local::now().format("%y%m%d%H%M%S");
        format!("{}-{}-{:03}", prefijo, ts, n % 1000)
    }

    pub fn generar_siguiente_codigo_producto(&self) -> String {
        let max_num = self
            .productos
            .iter()
            .filter_map(|p| p.codigo_producto.strip_prefix("PROD-")?.parse::<usize>().ok())
            .max()
            .unwrap_or(self.productos.len());
        format!("PROD-{:04}", max_num.max(self.productos.len()) + 1)
    }

    pub fn generar_siguiente_id_usuario(&self) -> String {
        let max_num = self
            .usuarios
            .iter()
            .filter_map(|u| u.id_usuario.strip_prefix("USR-")?.parse::<usize>().ok())
            .max()
            .unwrap_or(self.usuarios.len());
        format!("USR-{:02}", max_num.max(self.usuarios.len()) + 1)
    }

    pub fn recargar_datos_bd(&mut self) {
        if let Some(t) = db::cargar_tablas_recarga() {
            self.categorias = t.categorias;
            self.subcategorias = t.subcategorias;
            self.productos = t.productos;
            self.movimientos = t.movimientos;
            self.ventas = t.ventas;
            self.detalles_venta = t.detalles_venta;
            self.devoluciones = t.devoluciones;
            self.usuarios = t.usuarios;
        }
        self.regenerar_resumen_corte();
    }

    pub fn recargar_productos_bd(&mut self) {
        if let Some((prods, movs)) = db::cargar_productos_y_movimientos() {
            self.productos = prods;
            self.movimientos = movs;
        }
    }

    pub fn recargar_ventas_bd(&mut self) {
        if let Some((ventas, dets, prods, movs)) = db::cargar_ventas_recarga() {
            self.ventas = ventas;
            self.detalles_venta = dets;
            self.productos = prods;
            self.movimientos = movs;
        }
        self.regenerar_resumen_corte();
    }

    pub fn recargar_devoluciones_bd(&mut self) {
        if let Some((devs, ventas, dets, prods, movs)) = db::cargar_devoluciones_recarga() {
            self.devoluciones = devs;
            self.ventas = ventas;
            self.detalles_venta = dets;
            self.productos = prods;
            self.movimientos = movs;
        }
        self.regenerar_resumen_corte();
    }

    pub fn recargar_categorias_bd(&mut self) {
        if let Some((cats, subs)) = db::cargar_categorias_y_subcategorias() {
            self.categorias = cats;
            self.subcategorias = subs;
        }
    }

    pub fn recargar_usuarios_bd(&mut self) {
        self.usuarios = db::cargar_usuarios();
    }

    pub fn regenerar_resumen_corte(&mut self) {
        let hoy = Local::now().format("%Y-%m-%d").to_string();
        let ventas_hoy: Vec<&Venta> = self.ventas.iter().filter(|v| v.fecha == hoy).collect();
        let z = services::sin_cero_neg;
        let total_hoy = z(ventas_hoy.iter().map(|v| v.total).sum());
        let ef = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Efectivo")).map(|v| v.total).sum());
        let tarj = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Tarjeta")).map(|v| v.total).sum());
        let trf = z(ventas_hoy.iter().filter(|v| v.metodo_pago.eq_ignore_ascii_case("Transferencia")).map(|v| v.total).sum());
        let com = z(ventas_hoy.iter().map(|v| v.impuestos).sum());
        let dev = z(self.devoluciones.iter().filter(|d| d.fecha == hoy).map(|d| d.total_reembolsado).sum());
        let dev_fmt = if dev > 0.004 {
            format!("-${:>8.2}", dev)
        } else {
            format!("${:>9.2}", 0.0)
        };
        let cajero = self.usuario_actual.as_ref().map(|u| u.nombre_completo.as_str()).unwrap_or("Sin turno");
        self.corte_resumen = format!(
            "==========================================\n{}\n         CORTE DE CAJA DEL DÍA\n==========================================\nFecha   : {}\nCajero  : {}\nTickets : {}\n------------------------------------------\nFondo Inicial      : ${:>9.2}\nVentas Efectivo    : ${:>9.2}\nVentas Tarjeta     : ${:>9.2}\nTransferencias     : ${:>9.2}\nComisión Tarjeta   : ${:>9.2}\nDevoluciones Hoy   : {}\n------------------------------------------\nEFECTIVO EN CAJA   : ${:>9.2}\nNETO DEL DÍA       : ${:>9.2}\n==========================================",
            self.nombre_tienda.to_uppercase(),
            hoy,
            cajero,
            ventas_hoy.len(),
            z(self.fondo_caja_inicial),
            ef,
            tarj,
            trf,
            com,
            dev_fmt,
            z(self.fondo_caja_inicial + ef - dev),
            z(total_hoy - dev)
        );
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

    fn aplicar_tema_egui(&mut self, ctx: &egui::Context) -> ColoresTema {
        let c = self.paleta.colores();
        if self.tema_aplicado == Some(self.paleta) {
            return c;
        }
        self.tema_aplicado = Some(self.paleta);
        let mut visuals = if c.es_oscuro {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = c.bg;
        visuals.window_fill = c.card;
        visuals.extreme_bg_color = if c.es_oscuro { Color32::from_rgb(0x0f, 0x17, 0x2a) } else { Color32::WHITE };
        visuals.widgets.noninteractive.bg_fill = c.card;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, c.text);
        visuals.widgets.inactive.bg_fill = if c.es_oscuro { Color32::from_rgb(0x0f, 0x17, 0x2a) } else { Color32::WHITE };
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, c.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, c.text);
        visuals.widgets.hovered.bg_fill = c.card_alt;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, c.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, c.text);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, c.accent);
        visuals.selection.bg_fill = c.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        ctx.set_visuals(visuals);
        c
    }

    fn manejar_atajos_teclado(&mut self, ctx: &egui::Context) {
        if self.usuario_actual.is_none() || self.panel == Panel::Setup || self.panel == Panel::Login {
            return;
        }
        let u = self.usuario_actual.clone().unwrap();
        let mut ir_a: Option<(Panel, bool, &str)> = None;
        let mut f9 = false;
        let mut f10 = false;
        let mut f11 = false;
        let mut f12 = false;

        ctx.input(|i| {
            if i.key_pressed(Key::F1) { ir_a = Some((Panel::Ventas, u.puede_ventas(), "F1 Ventas")); }
            else if i.key_pressed(Key::F2) { ir_a = Some((Panel::Productos, u.puede_productos(), "F2 Productos")); }
            else if i.key_pressed(Key::F3) { ir_a = Some((Panel::Inventario, u.puede_inventario(), "F3 Inventario")); }
            else if i.key_pressed(Key::F4) { ir_a = Some((Panel::Devoluciones, u.puede_devoluciones(), "F4 Devoluciones")); }
            else if i.key_pressed(Key::F5) { ir_a = Some((Panel::Reportes, u.puede_reportes(), "F5 Reportes")); }
            else if i.key_pressed(Key::F6) { ir_a = Some((Panel::Ia, u.puede_ia(), "F6 Asistente IA")); }
            else if i.key_pressed(Key::F7) { ir_a = Some((Panel::Corte, u.puede_corte(), "F7 Corte / Tablero")); }
            else if i.key_pressed(Key::F8) { ir_a = Some((Panel::Admin, u.puede_admin(), "F8 Cajeros / Tema")); }
            else if i.key_pressed(Key::F9) { f9 = true; }
            else if i.key_pressed(Key::F10) { f10 = true; }
            else if i.key_pressed(Key::F11) { f11 = true; }
            else if i.key_pressed(Key::F12) { f12 = true; }
        });

        if let Some((dest, permitido, nombre)) = ir_a {
            if permitido {
                self.panel = dest;
                if dest == Panel::Ventas {
                    self.focus_venta_escaner = true;
                }
            } else {
                self.mostrar_alerta("Acceso restringido", &format!("Tu usuario no tiene permiso para {}.", nombre));
            }
        }
        if self.panel == Panel::Ventas {
            if f9 { self.focus_venta_desc = true; }
            if f10 { self.venta_tab_derecha = 0; self.focus_venta_buscar = true; }
            if f11 { self.focus_venta_pago = true; }
            if f12 { panels::cobrar_venta(self); }
        }
    }
}

impl eframe::App for PosApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.permitir_cerrar_ahora && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.modal_cierre == ModalCierre::Ninguno {
                self.modal_cierre = ModalCierre::Advertencia1;
            }
        }

        // Actualizar reloj cada segundo
        ctx.request_repaint_after(std::time::Duration::from_secs(1));

        let tema = self.aplicar_tema_egui(ctx);
        self.manejar_atajos_teclado(ctx);

        // =================================================================
        // TOP: BARRA SUPERIOR + CINTA DE MÓDULOS ESTILO ELEVENTA
        // =================================================================
        egui::TopBottomPanel::top("header_pos")
            .frame(egui::Frame::new().fill(tema.header_1))
            .show(ctx, |ui| {
                // Barra superior (padding 8 16)
                egui::Frame::new()
                    .fill(tema.header_1)
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        let compacto = ui.available_width() < 1180.0;
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{} — POS", self.nombre_tienda.to_uppercase()))
                                        .size(if compacto { 14.5 } else { 16.0 })
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .truncate(),
                            );
                            ui.add_space(4.0);
                            let usr_pill = if let Some(u) = &self.usuario_actual {
                                if compacto {
                                    format!("👤 {}", u.nombre_completo)
                                } else {
                                    format!("👤 {} ({})", u.nombre_completo, u.rol)
                                }
                            } else if self.panel == Panel::Setup {
                                "⚙ Configuración Inicial (1ra vez)".to_string()
                            } else {
                                "👤 Sin sesión".to_string()
                            };
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 36))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(usr_pill).size(11.5).strong().color(Color32::from_rgb(0xe0, 0xf2, 0xfe)));
                                });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let hora = Local::now().format("%d/%m/%Y %H:%M:%S").to_string();
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 62))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(egui::Margin::symmetric(8, 3))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(hora).size(11.5).strong().color(Color32::WHITE));
                                    });

                                if self.usuario_actual.is_some() {
                                    if ui.add(
                                        egui::Button::new(RichText::new("🔒 Cambiar Cajero").size(11.5).strong().color(Color32::WHITE))
                                            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 42))
                                            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 64)))
                                            .corner_radius(CornerRadius::same(5)),
                                    ).clicked() {
                                        self.usuario_actual = None;
                                        self.panel = Panel::Login;
                                        self.login_clave.clear();
                                        self.login_mensaje = "Sesión cerrada. Seleccione su usuario para continuar.".to_string();
                                    }
                                }

                                if ui.add(
                                    egui::Button::new(RichText::new("🎨 Paleta").size(11.5).strong().color(Color32::WHITE))
                                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 42))
                                        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 64)))
                                        .corner_radius(CornerRadius::same(5)),
                                ).clicked() {
                                    self.paleta = self.paleta.siguiente();
                                    let _ = db::guardar_configuracion("PALETA_COLORES", self.paleta.clave());
                                }

                                ui.label(
                                    RichText::new(if compacto { "● Access" } else { "● Access (.accdb) Conectado" })
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::from_rgb(0x86, 0xef, 0xac)),
                                );
                                let cat_lbl = if compacto {
                                    format!("{} prod. | {} cat.", self.productos.len(), self.categorias.len())
                                } else {
                                    format!("Catálogo: {} productos | {} categorías", self.productos.len(), self.categorias.len())
                                };
                                ui.label(
                                    RichText::new(cat_lbl)
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::from_rgb(0xe0, 0xf2, 0xfe)),
                                );
                            });
                        });
                    });

                // Cinta de módulos tipo pestañas eleventa (F1..F8)
                if self.usuario_actual.is_some() && self.panel != Panel::Setup && self.panel != Panel::Login {
                    egui::Frame::new()
                        .fill(tema.ribbon)
                        .inner_margin(egui::Margin { left: 12, right: 12, top: 6, bottom: 0 })
                        .show(ui, |ui| {
                            let u = self.usuario_actual.clone().unwrap();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                let botones = [
                                    (Panel::Ventas, "F1  ★ Ventas", u.puede_ventas()),
                                    (Panel::Productos, "F2  📦 Productos", u.puede_productos()),
                                    (Panel::Inventario, "F3  ☰ Inventario", u.puede_inventario()),
                                    (Panel::Devoluciones, "F4  ↩ Devoluciones", u.puede_devoluciones()),
                                    (Panel::Reportes, "F5  📊 Reportes", u.puede_reportes()),
                                    (Panel::Ia, "F6  ✦ Asistente IA", u.puede_ia()),
                                    (Panel::Corte, "F7  💼 Corte / Tablero", u.puede_corte()),
                                    (Panel::Admin, "F8  ⚙ Cajeros / Tema", u.puede_admin()),
                                ];
                                for (p, label, perm) in botones {
                                    let activo = self.panel == p;
                                    let fill = if activo {
                                        tema.bg
                                    } else {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                                    };
                                    let txt_col = if activo { tema.text } else { Color32::from_rgb(0xf1, 0xf5, 0xf9) };
                                    let border = if activo {
                                        Stroke::new(2.0_f32, tema.tab_active)
                                    } else {
                                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42))
                                    };
                                    let btn = egui::Button::new(RichText::new(label).size(12.0).strong().color(txt_col))
                                        .fill(fill)
                                        .stroke(border)
                                        .corner_radius(CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 })
                                        .min_size(Vec2::new(0.0, 32.0));
                                    if ui.add_enabled(perm, btn).clicked() {
                                        self.panel = p;
                                    }
                                }
                            });
                        });
                }
            });

        // =================================================================
        // BOTTOM: BARRA INFERIOR DE ATAJOS ESTILO ELEVENTA
        // =================================================================
        egui::TopBottomPanel::bottom("barra_inferior_pos")
            .frame(
                egui::Frame::new()
                    .fill(tema.status_bg)
                    .stroke(Stroke::new(1.0_f32, tema.border))
                    .inner_margin(egui::Margin::symmetric(14, 5)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Atajos: F1 Ventas · F2 Productos · F3 Inventario · F4 Devoluciones · F5 Reportes · F6 IA · F7 Corte · F8 Cajeros  |  Caja: ENTER Agregar · F9 Desc.% · F10 Buscar · F11 Efectivo · F12 Cobrar")
                        .size(11.5)
                        .strong()
                        .color(tema.text),
                );
            });

        // =================================================================
        // CENTER: CONTENIDO PRINCIPAL
        // =================================================================
        let center_fill = if self.panel == Panel::Setup || self.panel == Panel::Login {
            tema.header_1
        } else {
            tema.bg
        };
        let center_margin = if self.panel == Panel::Setup || self.panel == Panel::Login {
            20.0
        } else {
            12.0
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(center_fill).inner_margin(center_margin))
            .show(ctx, |ui| {
                match self.panel {
                    Panel::Setup => panels::render_setup(self, ui, tema),
                    Panel::Login => panels::render_login(self, ui, tema),
                    Panel::Ventas => panels::render_ventas(self, ui, tema),
                    Panel::Productos => panels_extra::render_productos(self, ui, tema),
                    Panel::Inventario => panels_extra::render_inventario(self, ui, tema),
                    Panel::Devoluciones => panels_extra::render_devoluciones(self, ui, tema),
                    Panel::Reportes => panels_extra::render_reportes(self, ui, tema),
                    Panel::Ia => panels_extra::render_ia(self, ui, tema),
                    Panel::Corte => panels_extra::render_corte(self, ui, tema),
                    Panel::Admin => panels_extra::render_admin(self, ui, tema),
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

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        db::cerrar_conexion_cacheada();
    }
}
