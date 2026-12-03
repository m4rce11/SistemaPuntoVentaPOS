use eframe::egui::Color32;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug)]
pub struct Categoria {
    pub id_categoria: String,
    pub nombre_categoria: String,
    pub descripcion: String,
    pub pasillo: String,
    pub estado: String,
}

#[derive(Clone, Debug)]
pub struct Subcategoria {
    pub id_subcategoria: String,
    pub id_categoria: String,
    pub nombre_subcategoria: String,
    pub descripcion: String,
    pub estado: String,
}

#[derive(Clone, Debug)]
pub struct Producto {
    pub codigo_producto: String,
    pub codigo_barras: String,
    pub nombre: String,
    pub descripcion: String,
    pub id_categoria: String,
    pub id_subcategoria: String,
    pub unidad_medida: String,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub tasa_impuesto: f64,
    pub stock_actual: i32,
    pub stock_minimo: i32,
    pub ruta_imagen: String,
    pub estado: String,
}

impl Producto {
    pub fn esta_activo(&self) -> bool {
        self.estado.eq_ignore_ascii_case("Activo")
    }

    pub fn tiene_bajo_stock(&self) -> bool {
        self.esta_activo() && self.stock_actual <= self.stock_minimo
    }
}

#[derive(Clone, Debug)]
pub struct MovimientoInventario {
    pub id_movimiento: String,
    pub codigo_producto: String,
    pub tipo_movimiento: String,
    pub cantidad: i32,
    pub stock_anterior: i32,
    pub stock_nuevo: i32,
    pub motivo: String,
    pub fecha: String,
    pub hora: String,
    pub responsable: String,
}

#[derive(Clone, Debug)]
pub struct Venta {
    pub folio_venta: String,
    pub fecha: String,
    pub hora: String,
    pub cajero: String,
    pub cliente: String,
    pub metodo_pago: String,
    pub subtotal: f64,
    pub descuento: f64,
    pub impuestos: f64, // Almacena comisión por pago con tarjeta (IVA = 0)
    pub total: f64,
    pub pago_recibido: f64,
    pub cambio: f64,
    pub estado: String,
}

#[derive(Clone, Debug)]
pub struct DetalleVenta {
    pub id_detalle_venta: String,
    pub folio_venta: String,
    pub codigo_producto: String,
    pub nombre_producto: String,
    pub cantidad: i32,
    pub precio_unitario: f64,
    pub descuento_linea: f64,
    pub impuesto_linea: f64,
    pub importe_linea: f64,
    pub cantidad_devuelta: i32,
}

impl DetalleVenta {
    pub fn recalcular_importes(&mut self, porcentaje_descuento: f64) {
        let bruto = (self.cantidad as f64) * self.precio_unitario;
        let desc = bruto * (porcentaje_descuento.clamp(0.0, 100.0) / 100.0);
        let base = (bruto - desc).max(0.0);
        self.descuento_linea = (desc * 100.0).round() / 100.0;
        self.impuesto_linea = 0.0; // Sin IVA
        self.importe_linea = (base * 100.0).round() / 100.0;
    }
}

#[derive(Clone, Debug)]
pub struct Devolucion {
    pub folio_devolucion: String,
    pub folio_venta: String,
    pub fecha: String,
    pub hora: String,
    pub tipo_devolucion: String,
    pub motivo: String,
    pub total_reembolsado: f64,
    pub autorizado_por: String,
    pub estado: String,
}

#[derive(Clone, Debug)]
pub struct DetalleDevolucion {
    pub id_detalle_devolucion: String,
    pub folio_devolucion: String,
    pub codigo_producto: String,
    pub nombre_producto: String,
    pub cantidad_devuelta: i32,
    pub precio_unitario: f64,
    pub monto_reembolsado: f64,
}

#[derive(Clone, Debug)]
pub struct UsuarioPOS {
    pub id_usuario: String,
    pub usuario: String,
    pub nombre_completo: String,
    pub clave_hash: String,
    pub rol: String,
    pub perm_ventas: bool,
    pub perm_descuento: bool,
    pub perm_productos: bool,
    pub perm_inventario: bool,
    pub perm_devoluciones: bool,
    pub perm_reportes: bool,
    pub perm_ia: bool,
    pub perm_corte: bool,
    pub perm_admin: bool,
    pub perm_baja_productos: bool,
    pub perm_editar_fondo_caja: bool,
    pub estado: String,
}

impl UsuarioPOS {
    pub fn hash_clave(texto_plano: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(texto_plano.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn verificar_clave(&self, clave_ingresada: &str) -> bool {
        let hash = Self::hash_clave(clave_ingresada);
        hash.eq_ignore_ascii_case(&self.clave_hash) || clave_ingresada == self.clave_hash
    }

    pub fn es_administrador(&self) -> bool {
        self.rol.eq_ignore_ascii_case("Administrador")
    }

    pub fn esta_activo(&self) -> bool {
        self.estado.eq_ignore_ascii_case("Activo")
    }

    pub fn puede_ventas(&self) -> bool { self.perm_ventas || self.es_administrador() }
    pub fn puede_descuento(&self) -> bool { self.perm_descuento || self.es_administrador() }
    pub fn puede_productos(&self) -> bool { self.perm_productos || self.es_administrador() }
    pub fn puede_inventario(&self) -> bool { self.perm_inventario || self.es_administrador() }
    pub fn puede_devoluciones(&self) -> bool { self.perm_devoluciones || self.es_administrador() }
    pub fn puede_reportes(&self) -> bool { self.perm_reportes || self.es_administrador() }
    pub fn puede_ia(&self) -> bool { self.perm_ia || self.es_administrador() }
    pub fn puede_corte(&self) -> bool { self.perm_corte || self.es_administrador() }
    pub fn puede_admin(&self) -> bool { self.perm_admin || self.es_administrador() }
    pub fn puede_baja_productos(&self) -> bool { self.perm_baja_productos || self.es_administrador() }
    pub fn puede_editar_fondo_caja(&self) -> bool { self.perm_editar_fondo_caja || self.es_administrador() }

    pub fn permisos_resumen(&self) -> String {
        if self.es_administrador() {
            return "Acceso Total (Administrador)".to_string();
        }
        let mut lista = Vec::new();
        if self.puede_ventas() { lista.push("Ventas"); }
        if self.puede_descuento() { lista.push("Desc."); }
        if self.puede_productos() { lista.push("Productos"); }
        if self.puede_inventario() { lista.push("Inventario"); }
        if self.puede_devoluciones() { lista.push("Devoluc."); }
        if self.puede_reportes() { lista.push("Reportes"); }
        if self.puede_ia() { lista.push("IA"); }
        if self.puede_corte() { lista.push("Corte"); }
        if self.puede_baja_productos() { lista.push("Baja Prod."); }
        if self.puede_editar_fondo_caja() { lista.push("Fondo Caja"); }
        if self.puede_admin() { lista.push("Admin"); }
        if lista.is_empty() {
            "Sin permisos".to_string()
        } else {
            lista.join(", ")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletaColores {
    EleventaAzul,
    EsmeraldaTienda,
    GrafitoOscuro,
    TerracotaCalido,
    IndigoEjecutivo,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct ColoresTema {
    pub bg: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub header_1: Color32,
    pub header_2: Color32,
    pub ribbon: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub table_header: Color32,
    pub row_odd: Color32,
    pub scanner_bg: Color32,
    pub status_bg: Color32,
    pub lcd_bg: Color32,
    pub tab_active: Color32,
    pub es_oscuro: bool,
}

impl PaletaColores {
    pub fn clave(&self) -> &'static str {
        match self {
            Self::EleventaAzul => "ELEVENTA_AZUL",
            Self::EsmeraldaTienda => "ESMERALDA_TIENDA",
            Self::GrafitoOscuro => "GRAFITO_OSCURO",
            Self::TerracotaCalido => "TERRACOTA_CALIDO",
            Self::IndigoEjecutivo => "INDIGO_EJECUTIVO",
        }
    }

    pub fn nombre_amigable(&self) -> &'static str {
        match self {
            Self::EleventaAzul => "Eleventa Clásico (Azul)",
            Self::EsmeraldaTienda => "Esmeralda Tienda (Verde)",
            Self::GrafitoOscuro => "Grafito Nocturno (Oscuro)",
            Self::TerracotaCalido => "Terracota Cálido (Naranja)",
            Self::IndigoEjecutivo => "Índigo Ejecutivo",
        }
    }

    pub fn desde_clave(clave: &str) -> Self {
        match clave.trim().to_uppercase().as_str() {
            "ESMERALDA_TIENDA" => Self::EsmeraldaTienda,
            "GRAFITO_OSCURO" => Self::GrafitoOscuro,
            "TERRACOTA_CALIDO" => Self::TerracotaCalido,
            "INDIGO_EJECUTIVO" => Self::IndigoEjecutivo,
            _ => Self::EleventaAzul,
        }
    }

    pub fn siguiente(&self) -> Self {
        match self {
            Self::EleventaAzul => Self::EsmeraldaTienda,
            Self::EsmeraldaTienda => Self::GrafitoOscuro,
            Self::GrafitoOscuro => Self::TerracotaCalido,
            Self::TerracotaCalido => Self::IndigoEjecutivo,
            Self::IndigoEjecutivo => Self::EleventaAzul,
        }
    }

    #[allow(dead_code)]
    pub fn todas() -> [Self; 5] {
        [
            Self::EleventaAzul,
            Self::EsmeraldaTienda,
            Self::GrafitoOscuro,
            Self::TerracotaCalido,
            Self::IndigoEjecutivo,
        ]
    }

    pub fn colores(&self) -> ColoresTema {
        match self {
            Self::EleventaAzul => ColoresTema {
                bg: Color32::from_rgb(0xed, 0xf2, 0xf7),
                card: Color32::WHITE,
                card_alt: Color32::from_rgb(0xf8, 0xfa, 0xfc),
                border: Color32::from_rgb(0xcb, 0xd5, 0xe1),
                text: Color32::from_rgb(0x0f, 0x17, 0x2a),
                muted: Color32::from_rgb(0x47, 0x55, 0x69),
                header_1: Color32::from_rgb(0x0f, 0x4c, 0x75),
                header_2: Color32::from_rgb(0x1b, 0x6c, 0xa8),
                ribbon: Color32::from_rgb(0x14, 0x53, 0x7d),
                accent: Color32::from_rgb(0x1b, 0x6c, 0xa8),
                accent_hover: Color32::from_rgb(0x15, 0x58, 0x85),
                table_header: Color32::from_rgb(0x1e, 0x3a, 0x5f),
                row_odd: Color32::from_rgb(0xf8, 0xfa, 0xfc),
                scanner_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
                status_bg: Color32::from_rgb(0xe2, 0xe8, 0xf0),
                lcd_bg: Color32::from_rgb(0x0f, 0x17, 0x2a),
                tab_active: Color32::from_rgb(0x22, 0xc5, 0x5e),
                es_oscuro: false,
            },
            Self::EsmeraldaTienda => ColoresTema {
                bg: Color32::from_rgb(0xec, 0xfd, 0xf5),
                card: Color32::WHITE,
                card_alt: Color32::from_rgb(0xf0, 0xfd, 0xf4),
                border: Color32::from_rgb(0xa7, 0xf3, 0xd0),
                text: Color32::from_rgb(0x06, 0x4e, 0x3b),
                muted: Color32::from_rgb(0x3f, 0x62, 0x57),
                header_1: Color32::from_rgb(0x06, 0x5f, 0x46),
                header_2: Color32::from_rgb(0x05, 0x96, 0x69),
                ribbon: Color32::from_rgb(0x04, 0x78, 0x57),
                accent: Color32::from_rgb(0x05, 0x96, 0x69),
                accent_hover: Color32::from_rgb(0x04, 0x78, 0x57),
                table_header: Color32::from_rgb(0x06, 0x4e, 0x3b),
                row_odd: Color32::from_rgb(0xf0, 0xfd, 0xf4),
                scanner_bg: Color32::from_rgb(0xd1, 0xfa, 0xe5),
                status_bg: Color32::from_rgb(0xd1, 0xfa, 0xe5),
                lcd_bg: Color32::from_rgb(0x05, 0x2e, 0x16),
                tab_active: Color32::from_rgb(0xfb, 0xbf, 0x24),
                es_oscuro: false,
            },
            Self::GrafitoOscuro => ColoresTema {
                bg: Color32::from_rgb(0x0b, 0x11, 0x20),
                card: Color32::from_rgb(0x1e, 0x29, 0x3b),
                card_alt: Color32::from_rgb(0x16, 0x20, 0x32),
                border: Color32::from_rgb(0x33, 0x41, 0x55),
                text: Color32::from_rgb(0xf1, 0xf5, 0xf9),
                muted: Color32::from_rgb(0x94, 0xa3, 0xb8),
                header_1: Color32::from_rgb(0x02, 0x06, 0x17),
                header_2: Color32::from_rgb(0x0f, 0x17, 0x2a),
                ribbon: Color32::from_rgb(0x11, 0x18, 0x27),
                accent: Color32::from_rgb(0x02, 0x84, 0xc7),
                accent_hover: Color32::from_rgb(0x03, 0x69, 0xa1),
                table_header: Color32::from_rgb(0x0f, 0x17, 0x2a),
                row_odd: Color32::from_rgb(0x17, 0x21, 0x33),
                scanner_bg: Color32::from_rgb(0x0c, 0x4a, 0x6e),
                status_bg: Color32::from_rgb(0x11, 0x18, 0x27),
                lcd_bg: Color32::from_rgb(0x02, 0x06, 0x17),
                tab_active: Color32::from_rgb(0x38, 0xbd, 0xf8),
                es_oscuro: true,
            },
            Self::TerracotaCalido => ColoresTema {
                bg: Color32::from_rgb(0xff, 0xf7, 0xed),
                card: Color32::WHITE,
                card_alt: Color32::from_rgb(0xff, 0xfb, 0xeb),
                border: Color32::from_rgb(0xfe, 0xd7, 0xaa),
                text: Color32::from_rgb(0x43, 0x14, 0x07),
                muted: Color32::from_rgb(0x7c, 0x2d, 0x12),
                header_1: Color32::from_rgb(0x7c, 0x2d, 0x12),
                header_2: Color32::from_rgb(0xea, 0x58, 0x0c),
                ribbon: Color32::from_rgb(0x9a, 0x34, 0x12),
                accent: Color32::from_rgb(0xea, 0x58, 0x0c),
                accent_hover: Color32::from_rgb(0xc2, 0x41, 0x0c),
                table_header: Color32::from_rgb(0x7c, 0x2d, 0x12),
                row_odd: Color32::from_rgb(0xff, 0xf7, 0xed),
                scanner_bg: Color32::from_rgb(0xff, 0xed, 0xd5),
                status_bg: Color32::from_rgb(0xfe, 0xd7, 0xaa),
                lcd_bg: Color32::from_rgb(0x1c, 0x19, 0x17),
                tab_active: Color32::from_rgb(0x22, 0xc5, 0x5e),
                es_oscuro: false,
            },
            Self::IndigoEjecutivo => ColoresTema {
                bg: Color32::from_rgb(0xee, 0xf2, 0xff),
                card: Color32::WHITE,
                card_alt: Color32::from_rgb(0xf5, 0xf3, 0xff),
                border: Color32::from_rgb(0xc7, 0xd2, 0xfe),
                text: Color32::from_rgb(0x1e, 0x1b, 0x4b),
                muted: Color32::from_rgb(0x43, 0x38, 0xca),
                header_1: Color32::from_rgb(0x31, 0x2e, 0x81),
                header_2: Color32::from_rgb(0x4f, 0x46, 0xe5),
                ribbon: Color32::from_rgb(0x37, 0x30, 0xa3),
                accent: Color32::from_rgb(0x4f, 0x46, 0xe5),
                accent_hover: Color32::from_rgb(0x43, 0x38, 0xca),
                table_header: Color32::from_rgb(0x31, 0x2e, 0x81),
                row_odd: Color32::from_rgb(0xf5, 0xf3, 0xff),
                scanner_bg: Color32::from_rgb(0xe0, 0xe7, 0xff),
                status_bg: Color32::from_rgb(0xe0, 0xe7, 0xff),
                lcd_bg: Color32::from_rgb(0x0f, 0x17, 0x2a),
                tab_active: Color32::from_rgb(0x10, 0xb9, 0x81),
                es_oscuro: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detalle_venta_sin_iva_y_con_descuento() {
        let mut d = DetalleVenta {
            id_detalle_venta: "D1".into(),
            folio_venta: "V1".into(),
            codigo_producto: "P1".into(),
            nombre_producto: "Refresco".into(),
            cantidad: 2,
            precio_unitario: 50.0,
            descuento_linea: 0.0,
            impuesto_linea: 0.0,
            importe_linea: 0.0,
            cantidad_devuelta: 0,
        };
        d.recalcular_importes(10.0);
        assert_eq!(d.descuento_linea, 10.0);
        assert_eq!(d.impuesto_linea, 0.0);
        assert_eq!(d.importe_linea, 90.0);
    }

    #[test]
    fn permisos_y_clave_hash_cajero_y_admin() {
        let hash = UsuarioPOS::hash_clave("1234");
        let cajero = UsuarioPOS {
            id_usuario: "USR-02".into(),
            usuario: "caj1".into(),
            nombre_completo: "Cajero Uno".into(),
            clave_hash: hash,
            rol: "Cajero".into(),
            perm_ventas: true,
            perm_descuento: true,
            perm_productos: true,
            perm_inventario: true,
            perm_devoluciones: true,
            perm_reportes: true,
            perm_ia: true,
            perm_corte: true,
            perm_admin: false,
            perm_baja_productos: false,
            perm_editar_fondo_caja: false,
            estado: "Activo".into(),
        };
        assert!(cajero.verificar_clave("1234"));
        assert!(!cajero.verificar_clave("9999"));
        assert!(cajero.puede_productos());
        assert!(cajero.puede_corte());
        assert!(!cajero.puede_baja_productos());
        assert!(!cajero.puede_editar_fondo_caja());
        assert!(!cajero.puede_admin());
    }
}

