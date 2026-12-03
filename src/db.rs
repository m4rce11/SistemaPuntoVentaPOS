use crate::models::{
    Categoria, DetalleDevolucion, DetalleVenta, Devolucion, MovimientoInventario, Producto,
    Subcategoria, UsuarioPOS, Venta,
};
use chrono::Local;
use odbc_api::{
    buffers::{Indicator, TextRowSet},
    parameter::VarWCharBox,
    Connection, ConnectionOptions, Cursor, Environment, IntoParameter, ResultSetMetadata,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub const ARCHIVO_ACCDB: &str = "DatosPuntoVenta.accdb";
const BATCH_SIZE: usize = 512;

static ODBC_ENV: OnceLock<Environment> = OnceLock::new();

struct CachedConn {
    db_path: PathBuf,
    conn: Connection<'static>,
}

thread_local! {
    static CACHED_CONN: RefCell<Option<CachedConn>> = const { RefCell::new(None) };
}

pub fn cerrar_conexion_cacheada() {
    CACHED_CONN.with(|cell| {
        cell.borrow_mut().take();
    });
}

fn con_conexion<T, F>(mut f: F) -> Result<T, String>
where
    F: FnMut(&Connection<'static>) -> Result<T, String>,
{
    let ruta = ruta_absoluta_accdb();
    let res = CACHED_CONN.with(|cell| {
        let mut slot = cell.borrow_mut();
        let needs_new = match slot.as_ref() {
            Some(c) => c.db_path != ruta,
            None => true,
        };
        if needs_new {
            *slot = None;
            let conn = abrir_conexion()?;
            *slot = Some(CachedConn {
                db_path: ruta.clone(),
                conn,
            });
        }
        let conn = &slot.as_ref().unwrap().conn;
        f(conn)
    });

    match res {
        Ok(v) => Ok(v),
        Err(first_err) => {
            // Reintentar solo si parece desconexión ODBC (SQLSTATE 08xxx), no en errores de clave/validación
            if first_err.contains("State: 08") {
                cerrar_conexion_cacheada();
                let conn = abrir_conexion()?;
                let out = f(&conn);
                if out.is_ok() {
                    CACHED_CONN.with(|cell| {
                        *cell.borrow_mut() = Some(CachedConn {
                            db_path: ruta,
                            conn,
                        });
                    });
                }
                out
            } else {
                Err(first_err)
            }
        }
    }
}

fn env() -> Result<&'static Environment, String> {
    if let Some(e) = ODBC_ENV.get() {
        return Ok(e);
    }
    let created = Environment::new().map_err(|e| format!("Error iniciando ODBC: {}", e))?;
    let _ = ODBC_ENV.set(created);
    Ok(ODBC_ENV.get().expect("ODBC_ENV inicializado"))
}

fn ruta_absoluta_accdb() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(ARCHIVO_ACCDB)
}

pub fn asegurar_archivo_accdb() -> Result<(), String> {
    let ruta = ruta_absoluta_accdb();
    if ruta.exists() {
        return Ok(());
    }
    // Crear archivo .accdb vacío usando Microsoft.ACE.OLEDB.12.0 (ADOX.Catalog) en Windows
    let ruta_esc = ruta.display().to_string().replace('\'', "''");
    let script = format!(
        "$cat = New-Object -ComObject ADOX.Catalog; $cat.Create('Provider=Microsoft.ACE.OLEDB.12.0;Data Source={}')",
        ruta_esc
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| format!("No se pudo invocar PowerShell para crear .accdb: {}", e))?;
    if !out.status.success() || !ruta.exists() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "No se pudo crear {}: {}",
            ARCHIVO_ACCDB,
            stderr.trim()
        ));
    }
    Ok(())
}

pub fn abrir_conexion() -> Result<Connection<'static>, String> {
    asegurar_archivo_accdb()?;
    let ruta = ruta_absoluta_accdb();
    let conn_str = format!(
        "Driver={{Microsoft Access Driver (*.mdb, *.accdb)}};DBQ={};",
        ruta.display()
    );
    env()?
        .connect_with_connection_string(&conn_str, ConnectionOptions::default())
        .map_err(|e| format!("Error conectando a Access ({}): {}", ARCHIVO_ACCDB, e))
}

fn tabla_existe(conn: &Connection<'_>, tabla: &str) -> bool {
    let sql = format!("SELECT COUNT(*) FROM {}", tabla);
    conn.execute(&sql, (), None).is_ok()
}

fn param_str(s: &str) -> VarWCharBox {
    if s.is_empty() {
        // Access ODBC rechaza ColumnSize = 0 (HY104); un buffer [0u16] con Indicator::Length(0) envía "" válido.
        VarWCharBox::from_buffer(Box::new([0u16]), Indicator::Length(0))
    } else {
        s.into_parameter()
    }
}

fn ejecutar_ddl(conn: &Connection<'_>, sql: &str) -> Result<(), String> {
    conn.execute(sql, (), None)
        .map(|_| ())
        .map_err(|e| format!("Error DDL Access: {} | SQL: {}", e, sql))
}

fn decodificar_bytes_odbc(bytes: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    // Windows-1252 (ANSI usado por el driver ODBC de Microsoft Access en Windows)
    const CP1252_80_9F: [char; 32] = [
        '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
        '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{FFFD}', '\u{017D}', '\u{FFFD}',
        '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
        '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{FFFD}', '\u{017E}', '\u{0178}',
    ];
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        let ch = if b < 0x80 {
            b as char
        } else if b < 0xA0 {
            CP1252_80_9F[(b - 0x80) as usize]
        } else {
            char::from(b)
        };
        out.push(ch);
    }
    out
}

fn consultar_filas(conn: &Connection<'_>, sql: &str) -> Result<Vec<Vec<String>>, String> {
    let mut filas = Vec::new();
    let Some(mut cursor) = conn
        .execute(sql, (), None)
        .map_err(|e| format!("Error SQL Access: {} | {}", e, sql))?
    else {
        return Ok(filas);
    };

    let num_cols = cursor
        .num_result_cols()
        .map_err(|e| format!("Error columnas ODBC: {}", e))? as usize;
    if num_cols == 0 {
        return Ok(filas);
    }

    let mut buffer = TextRowSet::for_cursor(BATCH_SIZE, &mut cursor, Some(4096))
        .map_err(|e| format!("Error creando buffer ODBC: {}", e))?;
    let mut row_set_cursor = cursor
        .bind_buffer(&mut buffer)
        .map_err(|e| format!("Error bind_buffer ODBC: {}", e))?;

    while let Some(batch) = row_set_cursor
        .fetch()
        .map_err(|e| format!("Error fetch ODBC: {}", e))?
    {
        for row_idx in 0..batch.num_rows() {
            let mut fila = Vec::with_capacity(num_cols);
            for col_idx in 0..num_cols {
                let val = batch
                    .at(col_idx, row_idx)
                    .map(decodificar_bytes_odbc)
                    .unwrap_or_default();
                fila.push(val);
            }
            filas.push(fila);
        }
    }
    Ok(filas)
}

pub struct SnapshotInicio {
    pub categorias: Vec<Categoria>,
    pub subcategorias: Vec<Subcategoria>,
    pub productos: Vec<Producto>,
    pub movimientos: Vec<MovimientoInventario>,
    pub ventas: Vec<Venta>,
    pub detalles_venta: Vec<DetalleVenta>,
    pub devoluciones: Vec<Devolucion>,
    pub usuarios: Vec<UsuarioPOS>,
    pub paleta_clave: String,
    pub nombre_tienda: String,
    pub fondo_caja_inicial: f64,
    pub comision_tarjeta_pct: f64,
    pub es_primera_ejecucion: bool,
}

pub struct TablasRecarga {
    pub categorias: Vec<Categoria>,
    pub subcategorias: Vec<Subcategoria>,
    pub productos: Vec<Producto>,
    pub movimientos: Vec<MovimientoInventario>,
    pub ventas: Vec<Venta>,
    pub detalles_venta: Vec<DetalleVenta>,
    pub devoluciones: Vec<Devolucion>,
    pub usuarios: Vec<UsuarioPOS>,
}

#[allow(dead_code)]
pub fn inicializar_base_datos() -> Result<(), String> {
    con_conexion(|conn| inicializar_base_datos_conn(conn))
}

fn inicializar_base_datos_conn(conn: &Connection<'_>) -> Result<(), String> {
    if !tabla_existe(conn, "Categorias") {
        ejecutar_ddl(
            &conn,
            "CREATE TABLE Categorias (
                IdCategoria TEXT(15) PRIMARY KEY,
                NombreCategoria TEXT(80),
                Descripcion TEXT(200),
                Pasillo TEXT(30),
                Estado TEXT(15)
            )",
        )?;
    }

    if !tabla_existe(conn, "Subcategorias") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE Subcategorias (
                IdSubcategoria TEXT(15) PRIMARY KEY,
                IdCategoria TEXT(15),
                NombreSubcategoria TEXT(80),
                Descripcion TEXT(200),
                Estado TEXT(15)
            )",
        )?;
    }

    if !tabla_existe(conn, "Productos") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE Productos (
                CodigoProducto TEXT(20) PRIMARY KEY,
                CodigoBarras TEXT(30),
                Nombre TEXT(120),
                Descripcion TEXT(220),
                IdCategoria TEXT(15),
                IdSubcategoria TEXT(15),
                UnidadMedida TEXT(25),
                PrecioCompra DOUBLE,
                PrecioVenta DOUBLE,
                TasaImpuesto DOUBLE,
                StockActual INTEGER,
                StockMinimo INTEGER,
                RutaImagen TEXT(200),
                Estado TEXT(15)
            )",
        )?;
    }

    if !tabla_existe(conn, "MovimientosInventario") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE MovimientosInventario (
                IdMovimiento TEXT(25) PRIMARY KEY,
                CodigoProducto TEXT(20),
                TipoMovimiento TEXT(20),
                Cantidad INTEGER,
                StockAnterior INTEGER,
                StockNuevo INTEGER,
                Motivo TEXT(200),
                Fecha TEXT(10),
                Hora TEXT(8),
                Responsable TEXT(80)
            )",
        )?;
    }

    if !tabla_existe(conn, "Ventas") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE Ventas (
                FolioVenta TEXT(25) PRIMARY KEY,
                Fecha TEXT(10),
                Hora TEXT(8),
                Cajero TEXT(80),
                Cliente TEXT(100),
                MetodoPago TEXT(30),
                Subtotal DOUBLE,
                Descuento DOUBLE,
                Impuestos DOUBLE,
                Total DOUBLE,
                PagoRecibido DOUBLE,
                Cambio DOUBLE,
                Estado TEXT(25)
            )",
        )?;
    }

    if !tabla_existe(conn, "DetalleVentas") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE DetalleVentas (
                IdDetalleVenta TEXT(30) PRIMARY KEY,
                FolioVenta TEXT(25),
                CodigoProducto TEXT(20),
                NombreProducto TEXT(120),
                Cantidad INTEGER,
                PrecioUnitario DOUBLE,
                DescuentoLinea DOUBLE,
                ImpuestoLinea DOUBLE,
                ImporteLinea DOUBLE,
                CantidadDevuelta INTEGER
            )",
        )?;
    }

    if !tabla_existe(conn, "Devoluciones") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE Devoluciones (
                FolioDevolucion TEXT(25) PRIMARY KEY,
                FolioVenta TEXT(25),
                Fecha TEXT(10),
                Hora TEXT(8),
                TipoDevolucion TEXT(20),
                Motivo TEXT(200),
                TotalReembolsado DOUBLE,
                AutorizadoPor TEXT(80),
                Estado TEXT(20)
            )",
        )?;
    }

    if !tabla_existe(conn, "DetalleDevoluciones") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE DetalleDevoluciones (
                IdDetalleDevolucion TEXT(30) PRIMARY KEY,
                FolioDevolucion TEXT(25),
                CodigoProducto TEXT(20),
                NombreProducto TEXT(120),
                CantidadDevuelta INTEGER,
                PrecioUnitario DOUBLE,
                MontoReembolsado DOUBLE
            )",
        )?;
    }

    if !tabla_existe(conn, "UsuariosPOS") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE UsuariosPOS (
                IdUsuario TEXT(15) PRIMARY KEY,
                Usuario TEXT(40),
                NombreCompleto TEXT(100),
                ClaveHash TEXT(100),
                Rol TEXT(25),
                PermVentas TEXT(5),
                PermDescuento TEXT(5),
                PermProductos TEXT(5),
                PermInventario TEXT(5),
                PermDevoluciones TEXT(5),
                PermReportes TEXT(5),
                PermIA TEXT(5),
                PermCorte TEXT(5),
                PermAdmin TEXT(5),
                PermBajaProductos TEXT(5),
                PermEditarFondoCaja TEXT(5),
                Estado TEXT(15)
            )",
        )?;
    } else {
        // Asegurar columnas granulares si la .accdb venía de una versión anterior
        let _ = conn.execute("SELECT PermBajaProductos FROM UsuariosPOS WHERE 1=0", (), None).map_err(|_| {
            let _ = conn.execute("ALTER TABLE UsuariosPOS ADD COLUMN PermBajaProductos TEXT(5)", (), None);
        });
        let _ = conn.execute("SELECT PermEditarFondoCaja FROM UsuariosPOS WHERE 1=0", (), None).map_err(|_| {
            let _ = conn.execute("ALTER TABLE UsuariosPOS ADD COLUMN PermEditarFondoCaja TEXT(5)", (), None);
        });
    }

    if !tabla_existe(conn, "ConfiguracionPOS") {
        ejecutar_ddl(
            conn,
            "CREATE TABLE ConfiguracionPOS (
                Clave TEXT(60) PRIMARY KEY,
                Valor TEXT(200)
            )",
        )?;
    }

    sembrar_categorias_y_subcategorias(conn)?;
    sembrar_configuracion_por_defecto(conn)?;
    Ok(())
}

fn cargar_config_mapa_res(conn: &Connection<'_>) -> Result<HashMap<String, String>, String> {
    let filas = consultar_filas(conn, "SELECT Clave, Valor FROM ConfiguracionPOS")?;
    let mut map = HashMap::with_capacity(filas.len());
    for r in filas {
        if r.len() >= 2 {
            map.insert(r[0].clone(), r[1].clone());
        }
    }
    Ok(map)
}

fn cargar_config_mapa_conn(conn: &Connection<'_>) -> HashMap<String, String> {
    cargar_config_mapa_res(conn).unwrap_or_default()
}

fn sembrar_configuracion_por_defecto(conn: &Connection<'_>) -> Result<(), String> {
    let existentes = cargar_config_mapa_conn(conn);
    let defaults = [
        ("PALETA_COLORES", "ELEVENTA_AZUL"),
        ("FONDO_CAJA_INICIAL", "500.00"),
        ("NOMBRE_NEGOCIO", "Minisúper y Abarrotes 'El Progreso'"),
        ("COMISION_TARJETA_PCT", "0.00"),
        ("CONFIGURACION_INICIAL_COMPLETADA", "0"),
    ];
    for (k, v) in defaults {
        if !existentes.contains_key(k) {
            conn.execute(
                "INSERT INTO ConfiguracionPOS (Clave, Valor) VALUES (?, ?)",
                (&param_str(k), &param_str(v)),
                None
            )
            .map_err(|e| format!("Error sembrando config {}: {}", k, e))?;
        }
    }
    Ok(())
}

fn sembrar_categorias_y_subcategorias(conn: &Connection<'_>) -> Result<(), String> {
    let filas = consultar_filas(conn, "SELECT COUNT(*) FROM Categorias")?;
    let count: i64 = filas
        .first()
        .and_then(|r| r.first())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }

    let categorias = [
        ("CAT-01", "Abarrotes y Despensa Básica", "Granos, semillas, aceites, pastas, harinas y azúcar de consumo diario", "Pasillo 1"),
        ("CAT-02", "Lácteos y Derivados", "Leches enteras, deslactosadas, evaporadas, quesos, cremas y yogures", "Refrigerador 1"),
        ("CAT-03", "Bebidas y Refrescos", "Refrescos carbonatados, aguas purificadas, jugos, néctares e isotónicos", "Refrigerador 2"),
        ("CAT-04", "Botanas y Frituras", "Papas fritas, frituras de maíz, cacahuates, semillas y palomitas", "Pasillo 2"),
        ("CAT-05", "Panadería y Galletas", "Pan de caja, bollería empacada, pastelitos y galletas dulces o saladas", "Pasillo 3"),
        ("CAT-06", "Enlatados y Conservas", "Atún, sardinas, chiles en escabeche, elotes, verduras y frijoles en lata", "Pasillo 4"),
        ("CAT-07", "Salchichonería y Carnes Frías", "Jamón, salchicha, tocino, chorizo, mortadela y embutidos refrigerados", "Refrigerador 3"),
        ("CAT-08", "Frutas y Verduras Frescas", "Frutas de temporada, verduras, hortalizas y hierbas frescas por kilo o pieza", "Área Frescos"),
        ("CAT-09", "Dulcería y Chocolates", "Chocolates en barra, bombones, caramelos, gomitas, paletas y dulces típicos", "Mostrador 1"),
        ("CAT-10", "Café, Té y Desayuno", "Café soluble y tostado, tés, cereales de caja, avena, miel y mermeladas", "Pasillo 5"),
        ("CAT-11", "Salsas, Condimentos y Especias", "Salsas picantes, cátsup, mayonesa, mostaza, vinagres, consomés y especias", "Pasillo 6"),
        ("CAT-12", "Limpieza del Hogar", "Detergentes en polvo y líquidos, suavizantes, cloro, multiusos y lavatrastes", "Pasillo 7"),
        ("CAT-13", "Papel e Higiene Doméstica", "Papel higiénico, servilletas, toallas de cocina, aluminio y desechables", "Pasillo 8"),
        ("CAT-14", "Higiene y Cuidado Personal", "Shampoo, jabón de tocador, desodorantes, pasta dental, rastrillos y cremas", "Pasillo 9"),
        ("CAT-15", "Bebés y Maternidad", "Pañales desechables, toallitas húmedas, fórmulas infantiles y papillas", "Pasillo 10"),
        ("CAT-16", "Mascotas", "Alimento seco y sobres húmedos para perro y gato, premios y arena sanitaria", "Pasillo 11"),
        ("CAT-17", "Congelados y Hielo", "Helados, paletas congeladas, vegetales congelados, pizzas y bolsas de hielo", "Congelador 1"),
        ("CAT-18", "Farmacia de Mostrador OTC", "Analgésicos de venta libre, antigripales, sueros orales y material de curación", "Mostrador 2"),
        ("CAT-19", "Hogar, Veladoras y Ferretería", "Pilas alcalinas, focos LED, encendedores, veladoras, escobas y jarciería", "Pasillo 12"),
        ("CAT-20", "Bebidas sin Alcohol y Mezcladores", "Cervezas sin alcohol, sangrías, agua mineral, tónicas, jarabes y energizantes", "Refrigerador 4"),
    ];

    for (id, nom, desc, pasillo) in categorias {
        conn.execute(
            "INSERT INTO Categorias (IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado) VALUES (?, ?, ?, ?, 'Activo')",
            (&param_str(id), &param_str(nom), &param_str(desc), &param_str(pasillo)),
            None
        )
        .map_err(|e| format!("Error insertando categoría {}: {}", id, e))?;
    }

    let subcategorias = [
        ("SUB-01", "CAT-01", "Granos, Arroz y Frijol", "Arroz, frijol, lenteja, garbanzo, maíz palomero y azúcar"),
        ("SUB-02", "CAT-01", "Aceites, Pastas y Harinas", "Aceites comestibles, pastas para sopa y harinas de trigo y maíz"),
        ("SUB-03", "CAT-02", "Leche Líquida y Evaporada", "Leche entera, deslactosada, light, saborizada y evaporada"),
        ("SUB-04", "CAT-02", "Quesos, Crema y Yogur", "Quesos frescos, manchego, crema ácida, mantequilla y yogur"),
        ("SUB-05", "CAT-03", "Refrescos Carbonatados", "Refrescos de cola y sabores en lata, vidrio y PET"),
        ("SUB-06", "CAT-03", "Aguas, Jugos e Isotónicos", "Agua natural, jugos de fruta, tés helados y bebidas deportivas"),
        ("SUB-07", "CAT-04", "Papas y Frituras de Maíz", "Papas fritas, totopos con queso y chile, chicharrones de harina"),
        ("SUB-08", "CAT-04", "Cacahuates, Semillas y Palomitas", "Cacahuates japoneses, enchilados, pepitas y palomitas microondas"),
        ("SUB-09", "CAT-05", "Pan Empacado y Pastelitos", "Pan blanco, integral, medias noches, donas y pastelitos dulces"),
        ("SUB-10", "CAT-05", "Galletas Dulces y Saladas", "Galletas marías, emperador, sándwich, chokis y saladas"),
        ("SUB-11", "CAT-06", "Atún, Sardinas y Pescados", "Atún en agua y aceite, ensaladas de atún y sardinas en tomate"),
        ("SUB-12", "CAT-06", "Chiles, Verduras y Frijoles Enlatados", "Chiles jalapeños, chipotles, elotes, chícharos y frijoles refritos"),
        ("SUB-13", "CAT-07", "Jamón, Salchicha y Tocino", "Jamón de pavo y pierna, salchichas viena y tocino ahumado"),
        ("SUB-14", "CAT-07", "Chorizo, Mortadela y Especialidades", "Chorizo ranchero, longaniza, mortadela, salami y queso de puerco"),
        ("SUB-15", "CAT-08", "Frutas de Temporada", "Plátano, manzana, naranja, limón, aguacate y frutas frescas"),
        ("SUB-16", "CAT-08", "Verduras, Hortalizas y Hierbas", "Tomate, cebolla, papa, chile serrano, zanahoria y lechuga"),
        ("SUB-17", "CAT-09", "Chocolates y Barras", "Barras de chocolate con leche, amargo, avellana y confitados"),
        ("SUB-18", "CAT-09", "Caramelos, Gomitas y Mazapanes", "Mazapanes, gomitas enchiladas, paletas, chicles y dulces de tamarindo"),
        ("SUB-19", "CAT-10", "Café Soluble, de Grano y Té", "Café soluble clásico, descafeinado, café molido, sustituto de crema y tés"),
        ("SUB-20", "CAT-10", "Cereales, Avena y Miel", "Cereales de maíz, trigo y arroz inflado, avena, miel y mermeladas"),
        ("SUB-21", "CAT-11", "Salsas Picantes, Cátsup y Mayonesa", "Salsas botaneras, caseras, cátsup, mayonesa y mostaza"),
        ("SUB-22", "CAT-11", "Especias, Consomés y Aderezos", "Caldo de pollo, vinagre, salsa inglesa, soya, pimienta y canela"),
        ("SUB-23", "CAT-12", "Detergentes y Suavizantes", "Detergentes en polvo, líquidos, jabón de barra para ropa y suavizantes"),
        ("SUB-24", "CAT-12", "Cloro, Multiusos y Lavatrastes", "Blanqueador de cloro, limpiadores de piso, desengrasantes y lavatrastes"),
        ("SUB-25", "CAT-13", "Papel Higiénico y Servilletas", "Papel higiénico de 4 y 12 rollos, servilletas, pañuelos y toallas de cocina"),
        ("SUB-26", "CAT-13", "Bolsas, Aluminio y Desechables", "Bolsas para basura, papel aluminio, plástico adherente y desechables"),
        ("SUB-27", "CAT-14", "Shampoo, Jabón y Desodorante", "Shampoo capilar, acondicionador, jabones de tocador y desodorantes"),
        ("SUB-28", "CAT-14", "Cuidado Bucal, Rasurado y Cremas", "Pasta dental, cepillos, enjuague bucal, rastrillos y cremas corporales"),
        ("SUB-29", "CAT-15", "Pañales y Toallitas Húmedas", "Pañales desechables por etapas, toallitas húmedas, talco y shampoo bebé"),
        ("SUB-30", "CAT-15", "Fórmulas Infantiles y Papillas", "Fórmulas de crecimiento, cereales infantiles, papillas y jugos bebé"),
        ("SUB-31", "CAT-16", "Alimento para Perro", "Croquetas para perro adulto y cachorro, sobres húmedos y premios"),
        ("SUB-32", "CAT-16", "Alimento y Arena para Gato", "Croquetas para gato, sobres de pescado/pollo y arena aglutinante"),
        ("SUB-33", "CAT-17", "Helados y Paletas", "Botes de helado familiar, conos, sándwiches y paletas heladas"),
        ("SUB-34", "CAT-17", "Alimentos Congelados y Hielo", "Bolsa de hielo, verduras congeladas, papas francesas, nuggets y pizzas"),
        ("SUB-35", "CAT-18", "Analgésicos y Antigripales OTC", "Medicamentos de libre venta en mostrador para dolor y resfriado"),
        ("SUB-36", "CAT-18", "Sueros Orales, Curación y Antiácidos", "Electrolitos orales, antiácidos efervescentes, alcohol, algodón y curitas"),
        ("SUB-37", "CAT-19", "Pilas, Focos y Encendedores", "Baterías alcalinas AA/AAA, focos ahorradores LED, cerillos y encendedores"),
        ("SUB-38", "CAT-19", "Veladoras, Escobas y Jarciería", "Veladoras de vaso, escobas, trapeadores, fibras, guantes y jergas"),
        ("SUB-39", "CAT-20", "Cerveza Cero y Sangrías", "Bebidas de malta 0.0% alcohol, sangrías preparadas y sidras sin alcohol"),
        ("SUB-40", "CAT-20", "Jarabes, Agua Mineral y Energizantes", "Agua mineralizada, clamato, mezcladores cítricos y bebidas energéticas"),
    ];

    for (id, id_cat, nom, desc) in subcategorias {
        conn.execute(
            "INSERT INTO Subcategorias (IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado) VALUES (?, ?, ?, ?, 'Activo')",
            (&param_str(id), &param_str(id_cat), &param_str(nom), &param_str(desc)),
            None
        )
        .map_err(|e| format!("Error insertando subcategoría {}: {}", id, e))?;
    }
    Ok(())
}

#[allow(dead_code)]
pub fn es_primera_ejecucion() -> bool {
    con_conexion(|conn| {
        let flag = obtener_configuracion_conn(conn, "CONFIGURACION_INICIAL_COMPLETADA", "0");
        if flag != "1" {
            return Ok(true);
        }
        let admins: i64 = consultar_filas(
            conn,
            "SELECT COUNT(*) FROM UsuariosPOS WHERE Rol='Administrador' AND Estado='Activo'",
        )
        .ok()
        .and_then(|f| f.first().and_then(|r| r.first()).and_then(|s| s.trim().parse().ok()))
        .unwrap_or(0);
        Ok(admins == 0)
    })
    .unwrap_or(true)
}

#[allow(dead_code)]
fn obtener_configuracion_conn(conn: &Connection<'_>, clave: &str, defecto: &str) -> String {
    let Ok(Some(mut cursor)) = conn.execute(
        "SELECT Valor FROM ConfiguracionPOS WHERE Clave = ?",
        &param_str(clave),
            None,
    ) else {
        return defecto.to_string();
    };
    let Ok(mut buf) = TextRowSet::for_cursor(1, &mut cursor, Some(512)) else {
        return defecto.to_string();
    };
    let Ok(mut rc) = cursor.bind_buffer(&mut buf) else {
        return defecto.to_string();
    };
    if let Ok(Some(batch)) = rc.fetch() {
        if batch.num_rows() > 0 {
            if let Some(bytes) = batch.at(0, 0) {
                return decodificar_bytes_odbc(bytes);
            }
        }
    }
    defecto.to_string()
}

#[allow(dead_code)]
pub fn obtener_configuracion(clave: &str, defecto: &str) -> String {
    con_conexion(|conn| Ok(obtener_configuracion_conn(conn, clave, defecto)))
        .unwrap_or_else(|_| defecto.to_string())
}

pub fn guardar_configuracion(clave: &str, valor: &str) -> Result<(), String> {
    con_conexion(|conn| {
        let existe = consultar_filas(
            conn,
            &format!("SELECT Clave FROM ConfiguracionPOS WHERE Clave = '{}'", clave.replace('\'', "''")),
        )?;
        if existe.is_empty() {
            conn.execute(
                "INSERT INTO ConfiguracionPOS (Clave, Valor) VALUES (?, ?)",
                (&param_str(clave), &param_str(valor)),
                None
            )
            .map_err(|e| format!("Error insertando config: {}", e))?;
        } else {
            conn.execute(
                "UPDATE ConfiguracionPOS SET Valor = ? WHERE Clave = ?",
                (&param_str(valor), &param_str(clave)),
                None
            )
            .map_err(|e| format!("Error actualizando config: {}", e))?;
        }
        Ok(())
    })
}

pub fn inicializar_y_cargar_inicio() -> SnapshotInicio {
    let Ok(snap) = con_conexion(|conn| {
        // Fast-path: si ConfiguracionPOS ya tiene las claves básicas y UsuariosPOS responde con columnas nuevas,
        // evitamos los 12 probes DDL/COUNT(*) de verificación en cada arranque.
        let mut cfg_opt = cargar_config_mapa_res(conn).ok();
        let mut usr_opt = cargar_usuarios_conn_res(conn).ok();
        let esquema_ok = cfg_opt
            .as_ref()
            .map(|m| m.contains_key("CONFIGURACION_INICIAL_COMPLETADA"))
            .unwrap_or(false)
            && usr_opt.is_some();

        if !esquema_ok {
            let _ = inicializar_base_datos_conn(conn);
            cfg_opt = Some(cargar_config_mapa_conn(conn));
            usr_opt = Some(cargar_usuarios_conn(conn));
        }

        let cfg = cfg_opt.unwrap_or_default();
        let usuarios = usr_opt.unwrap_or_default();
        let mut categorias = cargar_categorias_conn(conn);
        if categorias.is_empty() {
            let _ = sembrar_categorias_y_subcategorias(conn);
            categorias = cargar_categorias_conn(conn);
        }
        let subcategorias = cargar_subcategorias_conn(conn);
        let productos = cargar_productos_conn(conn);
        let movimientos = cargar_movimientos_conn(conn);
        let ventas = cargar_ventas_conn(conn);
        let detalles_venta = cargar_detalles_venta_conn(conn);
        let devoluciones = cargar_devoluciones_conn(conn);

        let paleta_clave = cfg
            .get("PALETA_COLORES")
            .cloned()
            .unwrap_or_else(|| "ELEVENTA_AZUL".to_string());
        let nombre_tienda = cfg
            .get("NOMBRE_NEGOCIO")
            .cloned()
            .unwrap_or_else(|| "Minisúper y Abarrotes 'El Progreso'".to_string());
        let fondo_caja_inicial = cfg
            .get("FONDO_CAJA_INICIAL")
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(500.0)
            .max(0.0);
        let comision_tarjeta_pct = cfg
            .get("COMISION_TARJETA_PCT")
            .and_then(|s| s.trim().parse::<f64>().ok())
            .unwrap_or(0.0)
            .max(0.0);
        let flag_ok = cfg
            .get("CONFIGURACION_INICIAL_COMPLETADA")
            .map(|s| s == "1")
            .unwrap_or(false);
        let tiene_admin = usuarios
            .iter()
            .any(|u| u.es_administrador() && u.esta_activo());

        Ok(SnapshotInicio {
            categorias,
            subcategorias,
            productos,
            movimientos,
            ventas,
            detalles_venta,
            devoluciones,
            usuarios,
            paleta_clave,
            nombre_tienda,
            fondo_caja_inicial,
            comision_tarjeta_pct,
            es_primera_ejecucion: !flag_ok || !tiene_admin,
        })
    }) else {
        return SnapshotInicio {
            categorias: vec![],
            subcategorias: vec![],
            productos: vec![],
            movimientos: vec![],
            ventas: vec![],
            detalles_venta: vec![],
            devoluciones: vec![],
            usuarios: vec![],
            paleta_clave: "ELEVENTA_AZUL".to_string(),
            nombre_tienda: "Minisúper y Abarrotes 'El Progreso'".to_string(),
            fondo_caja_inicial: 500.0,
            comision_tarjeta_pct: 0.0,
            es_primera_ejecucion: true,
        };
    };
    snap
}

pub fn cargar_tablas_recarga() -> Option<TablasRecarga> {
    con_conexion(|conn| {
        Ok(TablasRecarga {
            categorias: cargar_categorias_conn(conn),
            subcategorias: cargar_subcategorias_conn(conn),
            productos: cargar_productos_conn(conn),
            movimientos: cargar_movimientos_conn(conn),
            ventas: cargar_ventas_conn(conn),
            detalles_venta: cargar_detalles_venta_conn(conn),
            devoluciones: cargar_devoluciones_conn(conn),
            usuarios: cargar_usuarios_conn(conn),
        })
    })
    .ok()
}

pub fn cargar_productos_y_movimientos() -> Option<(Vec<Producto>, Vec<MovimientoInventario>)> {
    con_conexion(|conn| Ok((cargar_productos_conn(conn), cargar_movimientos_conn(conn)))).ok()
}

pub fn cargar_ventas_recarga() -> Option<(Vec<Venta>, Vec<DetalleVenta>, Vec<Producto>, Vec<MovimientoInventario>)> {
    con_conexion(|conn| {
        Ok((
            cargar_ventas_conn(conn),
            cargar_detalles_venta_conn(conn),
            cargar_productos_conn(conn),
            cargar_movimientos_conn(conn),
        ))
    })
    .ok()
}

pub fn cargar_devoluciones_recarga() -> Option<(Vec<Devolucion>, Vec<Venta>, Vec<DetalleVenta>, Vec<Producto>, Vec<MovimientoInventario>)> {
    con_conexion(|conn| {
        Ok((
            cargar_devoluciones_conn(conn),
            cargar_ventas_conn(conn),
            cargar_detalles_venta_conn(conn),
            cargar_productos_conn(conn),
            cargar_movimientos_conn(conn),
        ))
    })
    .ok()
}

pub fn cargar_categorias_y_subcategorias() -> Option<(Vec<Categoria>, Vec<Subcategoria>)> {
    con_conexion(|conn| Ok((cargar_categorias_conn(conn), cargar_subcategorias_conn(conn)))).ok()
}

#[allow(dead_code)]
pub fn cargar_categorias() -> Vec<Categoria> {
    con_conexion(|conn| Ok(cargar_categorias_conn(conn))).unwrap_or_default()
}

fn cargar_categorias_conn(conn: &Connection<'_>) -> Vec<Categoria> {
    let Ok(filas) = consultar_filas(conn, "SELECT IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado FROM Categorias ORDER BY IdCategoria") else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 5)
        .map(|r| Categoria {
            id_categoria: r[0].clone(),
            nombre_categoria: r[1].clone(),
            descripcion: r[2].clone(),
            pasillo: r[3].clone(),
            estado: r[4].clone(),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_subcategorias() -> Vec<Subcategoria> {
    con_conexion(|conn| Ok(cargar_subcategorias_conn(conn))).unwrap_or_default()
}

fn cargar_subcategorias_conn(conn: &Connection<'_>) -> Vec<Subcategoria> {
    let Ok(filas) = consultar_filas(conn, "SELECT IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado FROM Subcategorias ORDER BY IdSubcategoria") else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 5)
        .map(|r| Subcategoria {
            id_subcategoria: r[0].clone(),
            id_categoria: r[1].clone(),
            nombre_subcategoria: r[2].clone(),
            descripcion: r[3].clone(),
            estado: r[4].clone(),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_productos() -> Vec<Producto> {
    con_conexion(|conn| Ok(cargar_productos_conn(conn))).unwrap_or_default()
}

fn cargar_productos_conn(conn: &Connection<'_>) -> Vec<Producto> {
    let Ok(filas) = consultar_filas(
        conn,
        "SELECT CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria,
                UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado
         FROM Productos ORDER BY CodigoProducto",
    ) else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 14)
        .map(|r| Producto {
            codigo_producto: r[0].clone(),
            codigo_barras: r[1].clone(),
            nombre: r[2].clone(),
            descripcion: r[3].clone(),
            id_categoria: r[4].clone(),
            id_subcategoria: r[5].clone(),
            unidad_medida: r[6].clone(),
            precio_compra: r[7].trim().parse().unwrap_or(0.0),
            precio_venta: r[8].trim().parse().unwrap_or(0.0),
            tasa_impuesto: r[9].trim().parse().unwrap_or(0.0),
            stock_actual: r[10].trim().parse().unwrap_or(0),
            stock_minimo: r[11].trim().parse().unwrap_or(5),
            ruta_imagen: r[12].clone(),
            estado: r[13].clone(),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_movimientos() -> Vec<MovimientoInventario> {
    con_conexion(|conn| Ok(cargar_movimientos_conn(conn))).unwrap_or_default()
}

fn cargar_movimientos_conn(conn: &Connection<'_>) -> Vec<MovimientoInventario> {
    let Ok(filas) = consultar_filas(
        conn,
        "SELECT IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable
         FROM MovimientosInventario ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 10)
        .map(|r| MovimientoInventario {
            id_movimiento: r[0].clone(),
            codigo_producto: r[1].clone(),
            tipo_movimiento: r[2].clone(),
            cantidad: r[3].trim().parse().unwrap_or(0),
            stock_anterior: r[4].trim().parse().unwrap_or(0),
            stock_nuevo: r[5].trim().parse().unwrap_or(0),
            motivo: r[6].clone(),
            fecha: r[7].clone(),
            hora: r[8].clone(),
            responsable: r[9].clone(),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_ventas() -> Vec<Venta> {
    con_conexion(|conn| Ok(cargar_ventas_conn(conn))).unwrap_or_default()
}

fn cargar_ventas_conn(conn: &Connection<'_>) -> Vec<Venta> {
    let Ok(filas) = consultar_filas(
        conn,
        "SELECT FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado
         FROM Ventas ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 13)
        .map(|r| Venta {
            folio_venta: r[0].clone(),
            fecha: r[1].clone(),
            hora: r[2].clone(),
            cajero: r[3].clone(),
            cliente: r[4].clone(),
            metodo_pago: r[5].clone(),
            subtotal: r[6].trim().parse().unwrap_or(0.0),
            descuento: r[7].trim().parse().unwrap_or(0.0),
            impuestos: r[8].trim().parse().unwrap_or(0.0),
            total: r[9].trim().parse().unwrap_or(0.0),
            pago_recibido: r[10].trim().parse().unwrap_or(0.0),
            cambio: r[11].trim().parse().unwrap_or(0.0),
            estado: r[12].clone(),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_detalles_venta() -> Vec<DetalleVenta> {
    con_conexion(|conn| Ok(cargar_detalles_venta_conn(conn))).unwrap_or_default()
}

fn cargar_detalles_venta_conn(conn: &Connection<'_>) -> Vec<DetalleVenta> {
    let Ok(filas) = consultar_filas(
        conn,
        "SELECT IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta
         FROM DetalleVentas",
    ) else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 10)
        .map(|r| DetalleVenta {
            id_detalle_venta: r[0].clone(),
            folio_venta: r[1].clone(),
            codigo_producto: r[2].clone(),
            nombre_producto: r[3].clone(),
            cantidad: r[4].trim().parse().unwrap_or(0),
            precio_unitario: r[5].trim().parse().unwrap_or(0.0),
            descuento_linea: r[6].trim().parse().unwrap_or(0.0),
            impuesto_linea: r[7].trim().parse().unwrap_or(0.0),
            importe_linea: r[8].trim().parse().unwrap_or(0.0),
            cantidad_devuelta: r[9].trim().parse().unwrap_or(0),
        })
        .collect()
}

#[allow(dead_code)]
pub fn cargar_devoluciones() -> Vec<Devolucion> {
    con_conexion(|conn| Ok(cargar_devoluciones_conn(conn))).unwrap_or_default()
}

fn cargar_devoluciones_conn(conn: &Connection<'_>) -> Vec<Devolucion> {
    let Ok(filas) = consultar_filas(
        conn,
        "SELECT FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado
         FROM Devoluciones ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    filas
        .into_iter()
        .filter(|r| r.len() >= 9)
        .map(|r| Devolucion {
            folio_devolucion: r[0].clone(),
            folio_venta: r[1].clone(),
            fecha: r[2].clone(),
            hora: r[3].clone(),
            tipo_devolucion: r[4].clone(),
            motivo: r[5].clone(),
            total_reembolsado: r[6].trim().parse().unwrap_or(0.0),
            autorizado_por: r[7].clone(),
            estado: r[8].clone(),
        })
        .collect()
}

fn es_perm(s: &str) -> bool {
    let t = s.trim().to_lowercase();
    t == "1" || t == "true" || t == "si" || t == "sí"
}

fn perm_str(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

pub fn cargar_usuarios() -> Vec<UsuarioPOS> {
    con_conexion(|conn| Ok(cargar_usuarios_conn(conn))).unwrap_or_default()
}

fn cargar_usuarios_conn_res(conn: &Connection<'_>) -> Result<Vec<UsuarioPOS>, String> {
    let filas = consultar_filas(
        conn,
        "SELECT IdUsuario, Usuario, NombreCompleto, ClaveHash, Rol,
                PermVentas, PermDescuento, PermProductos, PermInventario,
                PermDevoluciones, PermReportes, PermIA, PermCorte, PermAdmin,
                PermBajaProductos, PermEditarFondoCaja, Estado
         FROM UsuariosPOS ORDER BY IdUsuario",
    )?;
    Ok(filas
        .into_iter()
        .filter(|r| r.len() >= 17)
        .map(|r| UsuarioPOS {
            id_usuario: r[0].clone(),
            usuario: r[1].clone(),
            nombre_completo: r[2].clone(),
            clave_hash: r[3].clone(),
            rol: r[4].clone(),
            perm_ventas: es_perm(&r[5]),
            perm_descuento: es_perm(&r[6]),
            perm_productos: es_perm(&r[7]),
            perm_inventario: es_perm(&r[8]),
            perm_devoluciones: es_perm(&r[9]),
            perm_reportes: es_perm(&r[10]),
            perm_ia: es_perm(&r[11]),
            perm_corte: es_perm(&r[12]),
            perm_admin: es_perm(&r[13]),
            perm_baja_productos: es_perm(&r[14]),
            perm_editar_fondo_caja: es_perm(&r[15]),
            estado: r[16].clone(),
        })
        .collect())
}

fn cargar_usuarios_conn(conn: &Connection<'_>) -> Vec<UsuarioPOS> {
    cargar_usuarios_conn_res(conn).unwrap_or_default()
}

pub fn guardar_setup_inicial(usuarios: &[UsuarioPOS]) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute("DELETE FROM UsuariosPOS", (), None)
            .map_err(|e| format!("Error limpiando UsuariosPOS: {}", e))?;
        for u in usuarios {
            insertar_usuario_conn(conn, u)?;
        }
        Ok(())
    })
}

fn insertar_usuario_conn(conn: &Connection<'_>, u: &UsuarioPOS) -> Result<(), String> {
    conn.execute(
        "INSERT INTO UsuariosPOS (
            IdUsuario, Usuario, NombreCompleto, ClaveHash, Rol,
            PermVentas, PermDescuento, PermProductos, PermInventario,
            PermDevoluciones, PermReportes, PermIA, PermCorte, PermAdmin,
            PermBajaProductos, PermEditarFondoCaja, Estado
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (
            &param_str(&u.id_usuario),
            &param_str(&u.usuario),
            &param_str(&u.nombre_completo),
            &param_str(&u.clave_hash),
            &param_str(&u.rol),
            &param_str(perm_str(u.perm_ventas)),
            &param_str(perm_str(u.perm_descuento)),
            &param_str(perm_str(u.perm_productos)),
            &param_str(perm_str(u.perm_inventario)),
            &param_str(perm_str(u.perm_devoluciones)),
            &param_str(perm_str(u.perm_reportes)),
            &param_str(perm_str(u.perm_ia)),
            &param_str(perm_str(u.perm_corte)),
            &param_str(perm_str(u.perm_admin)),
            &param_str(perm_str(u.perm_baja_productos)),
            &param_str(perm_str(u.perm_editar_fondo_caja)),
            &param_str(&u.estado),
        ),
            None,)
    .map(|_| ())
    .map_err(|e| format!("Error insertando usuario {}: {}", u.usuario, e))
}

pub fn insertar_usuario(u: &UsuarioPOS) -> Result<(), String> {
    con_conexion(|conn| insertar_usuario_conn(conn, u))
}

pub fn actualizar_usuario(u: &UsuarioPOS) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "UPDATE UsuariosPOS SET
                Usuario=?, NombreCompleto=?, ClaveHash=?, Rol=?,
                PermVentas=?, PermDescuento=?, PermProductos=?, PermInventario=?,
                PermDevoluciones=?, PermReportes=?, PermIA=?, PermCorte=?, PermAdmin=?,
                PermBajaProductos=?, PermEditarFondoCaja=?, Estado=?
             WHERE IdUsuario=?",
            (
                &param_str(&u.usuario),
                &param_str(&u.nombre_completo),
                &param_str(&u.clave_hash),
                &param_str(&u.rol),
                &param_str(perm_str(u.perm_ventas)),
                &param_str(perm_str(u.perm_descuento)),
                &param_str(perm_str(u.perm_productos)),
                &param_str(perm_str(u.perm_inventario)),
                &param_str(perm_str(u.perm_devoluciones)),
                &param_str(perm_str(u.perm_reportes)),
                &param_str(perm_str(u.perm_ia)),
                &param_str(perm_str(u.perm_corte)),
                &param_str(perm_str(u.perm_admin)),
                &param_str(perm_str(u.perm_baja_productos)),
                &param_str(perm_str(u.perm_editar_fondo_caja)),
                &param_str(&u.estado),
                &param_str(&u.id_usuario),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error actualizando usuario: {}", e))
    })
}

pub fn insertar_categoria(c: &Categoria) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "INSERT INTO Categorias (IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado) VALUES (?, ?, ?, ?, ?)",
            (
                &param_str(&c.id_categoria),
                &param_str(&c.nombre_categoria),
                &param_str(&c.descripcion),
                &param_str(&c.pasillo),
                &param_str(&c.estado),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error insertando categoría: {}", e))
    })
}

pub fn actualizar_categoria(c: &Categoria) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "UPDATE Categorias SET NombreCategoria=?, Descripcion=?, Pasillo=?, Estado=? WHERE IdCategoria=?",
            (
                &param_str(&c.nombre_categoria),
                &param_str(&c.descripcion),
                &param_str(&c.pasillo),
                &param_str(&c.estado),
                &param_str(&c.id_categoria),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error actualizando categoría: {}", e))
    })
}

pub fn insertar_subcategoria(s: &Subcategoria) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "INSERT INTO Subcategorias (IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado) VALUES (?, ?, ?, ?, ?)",
            (
                &param_str(&s.id_subcategoria),
                &param_str(&s.id_categoria),
                &param_str(&s.nombre_subcategoria),
                &param_str(&s.descripcion),
                &param_str(&s.estado),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error insertando subcategoría: {}", e))
    })
}

pub fn actualizar_subcategoria(s: &Subcategoria) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "UPDATE Subcategorias SET IdCategoria=?, NombreSubcategoria=?, Descripcion=?, Estado=? WHERE IdSubcategoria=?",
            (
                &param_str(&s.id_categoria),
                &param_str(&s.nombre_subcategoria),
                &param_str(&s.descripcion),
                &param_str(&s.estado),
                &param_str(&s.id_subcategoria),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error actualizando subcategoría: {}", e))
    })
}

pub fn insertar_producto(p: &Producto, mov: Option<&MovimientoInventario>) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "INSERT INTO Productos (
                CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria,
                UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (
                &param_str(&p.codigo_producto),
                &param_str(&p.codigo_barras),
                &param_str(&p.nombre),
                &param_str(&p.descripcion),
                &param_str(&p.id_categoria),
                &param_str(&p.id_subcategoria),
                &param_str(&p.unidad_medida),
                &p.precio_compra.into_parameter(),
                &p.precio_venta.into_parameter(),
                &p.tasa_impuesto.into_parameter(),
                &p.stock_actual.into_parameter(),
                &p.stock_minimo.into_parameter(),
                &param_str(&p.ruta_imagen),
                &param_str(&p.estado),
            ),
            None,
        )
        .map_err(|e| format!("Error insertando producto: {}", e))?;

        if let Some(m) = mov {
            insertar_movimiento_conn(conn, m)?;
        }
        Ok(())
    })
}

pub fn actualizar_producto(p: &Producto) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "UPDATE Productos SET
                CodigoBarras=?, Nombre=?, Descripcion=?, IdCategoria=?, IdSubcategoria=?,
                UnidadMedida=?, PrecioCompra=?, PrecioVenta=?, TasaImpuesto=?,
                StockActual=?, StockMinimo=?, RutaImagen=?, Estado=?
             WHERE CodigoProducto=?",
            (
                &param_str(&p.codigo_barras),
                &param_str(&p.nombre),
                &param_str(&p.descripcion),
                &param_str(&p.id_categoria),
                &param_str(&p.id_subcategoria),
                &param_str(&p.unidad_medida),
                &p.precio_compra.into_parameter(),
                &p.precio_venta.into_parameter(),
                &p.tasa_impuesto.into_parameter(),
                &p.stock_actual.into_parameter(),
                &p.stock_minimo.into_parameter(),
                &param_str(&p.ruta_imagen),
                &param_str(&p.estado),
                &param_str(&p.codigo_producto),
            ),
            None,
        )
        .map(|_| ())
        .map_err(|e| format!("Error actualizando producto: {}", e))
    })
}

pub fn registrar_movimiento_stock(codigo_producto: &str, nuevo_stock: i32, mov: &MovimientoInventario) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "UPDATE Productos SET StockActual = ? WHERE CodigoProducto = ?",
            (&nuevo_stock.into_parameter(), &param_str(codigo_producto)),
            None,
        )
        .map_err(|e| format!("Error actualizando stock: {}", e))?;
        insertar_movimiento_conn(conn, mov)
    })
}

fn insertar_movimiento_conn(conn: &Connection<'_>, m: &MovimientoInventario) -> Result<(), String> {
    conn.execute(
        "INSERT INTO MovimientosInventario (
            IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        (
            &param_str(&m.id_movimiento),
            &param_str(&m.codigo_producto),
            &param_str(&m.tipo_movimiento),
            &m.cantidad.into_parameter(),
            &m.stock_anterior.into_parameter(),
            &m.stock_nuevo.into_parameter(),
            &param_str(&m.motivo),
            &param_str(&m.fecha),
            &param_str(&m.hora),
            &param_str(&m.responsable),
        ),
            None,)
    .map(|_| ())
    .map_err(|e| format!("Error insertando movimiento: {}", e))
}

pub fn registrar_venta_completa(
    venta: &Venta,
    detalles: &[DetalleVenta],
    movimientos: &[MovimientoInventario],
) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "INSERT INTO Ventas (
                FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (
                &param_str(&venta.folio_venta),
                &param_str(&venta.fecha),
                &param_str(&venta.hora),
                &param_str(&venta.cajero),
                &param_str(&venta.cliente),
                &param_str(&venta.metodo_pago),
                &venta.subtotal.into_parameter(),
                &venta.descuento.into_parameter(),
                &venta.impuestos.into_parameter(),
                &venta.total.into_parameter(),
                &venta.pago_recibido.into_parameter(),
                &venta.cambio.into_parameter(),
                &param_str(&venta.estado),
            ),
            None,
        )
        .map_err(|e| format!("Error insertando venta: {}", e))?;

        for d in detalles {
            conn.execute(
                "INSERT INTO DetalleVentas (
                    IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta
                 ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                (
                    &param_str(&d.id_detalle_venta),
                    &param_str(&d.folio_venta),
                    &param_str(&d.codigo_producto),
                    &param_str(&d.nombre_producto),
                    &d.cantidad.into_parameter(),
                    &d.precio_unitario.into_parameter(),
                    &d.descuento_linea.into_parameter(),
                    &d.impuesto_linea.into_parameter(),
                    &d.importe_linea.into_parameter(),
                    &d.cantidad_devuelta.into_parameter(),
                ),
                None,
            )
            .map_err(|e| format!("Error insertando detalle venta: {}", e))?;

            conn.execute(
                "UPDATE Productos SET StockActual = IIF(StockActual - ? > 0, StockActual - ?, 0) WHERE CodigoProducto = ?",
                (&d.cantidad.into_parameter(), &d.cantidad.into_parameter(), &param_str(&d.codigo_producto)),
                None,
            )
            .map_err(|e| format!("Error descontando stock: {}", e))?;
        }

        for m in movimientos {
            insertar_movimiento_conn(conn, m)?;
        }
        Ok(())
    })
}

pub fn registrar_devolucion_completa(
    dev: &Devolucion,
    detalles_dev: &[DetalleDevolucion],
    movimientos: &[MovimientoInventario],
    nuevo_estado_venta: &str,
) -> Result<(), String> {
    con_conexion(|conn| {
        conn.execute(
            "INSERT INTO Devoluciones (
                FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (
                &param_str(&dev.folio_devolucion),
                &param_str(&dev.folio_venta),
                &param_str(&dev.fecha),
                &param_str(&dev.hora),
                &param_str(&dev.tipo_devolucion),
                &param_str(&dev.motivo),
                &dev.total_reembolsado.into_parameter(),
                &param_str(&dev.autorizado_por),
                &param_str(&dev.estado),
            ),
            None,
        )
        .map_err(|e| format!("Error insertando devolución: {}", e))?;

        for dd in detalles_dev {
            conn.execute(
                "INSERT INTO DetalleDevoluciones (
                    IdDetalleDevolucion, FolioDevolucion, CodigoProducto, NombreProducto, CantidadDevuelta, PrecioUnitario, MontoReembolsado
                 ) VALUES (?, ?, ?, ?, ?, ?, ?)",
                (
                    &param_str(&dd.id_detalle_devolucion),
                    &param_str(&dd.folio_devolucion),
                    &param_str(&dd.codigo_producto),
                    &param_str(&dd.nombre_producto),
                    &dd.cantidad_devuelta.into_parameter(),
                    &dd.precio_unitario.into_parameter(),
                    &dd.monto_reembolsado.into_parameter(),
                ),
                None,
            )
            .map_err(|e| format!("Error insertando detalle devolución: {}", e))?;

            conn.execute(
                "UPDATE DetalleVentas SET CantidadDevuelta = CantidadDevuelta + ? WHERE FolioVenta = ? AND CodigoProducto = ?",
                (&dd.cantidad_devuelta.into_parameter(), &param_str(&dev.folio_venta), &param_str(&dd.codigo_producto)),
                None,
            )
            .map_err(|e| format!("Error actualizando detalle venta: {}", e))?;

            conn.execute(
                "UPDATE Productos SET StockActual = StockActual + ? WHERE CodigoProducto = ?",
                (&dd.cantidad_devuelta.into_parameter(), &param_str(&dd.codigo_producto)),
                None,
            )
            .map_err(|e| format!("Error reponiendo stock: {}", e))?;
        }

        conn.execute(
            "UPDATE Ventas SET Estado = ? WHERE FolioVenta = ?",
            (&param_str(nuevo_estado_venta), &param_str(&dev.folio_venta)),
            None,
        )
        .map_err(|e| format!("Error actualizando estado venta: {}", e))?;

        for m in movimientos {
            insertar_movimiento_conn(conn, m)?;
        }
        Ok(())
    })
}

pub fn exportar_respaldo_productos_sql(productos: &[Producto]) -> std::io::Result<()> {
    let mut out = String::from("-- Respaldo automático de productos Navarro POS (Rust + Access)\n");
    for p in productos {
        let esc = |s: &str| s.replace('\'', "''");
        out.push_str(&format!(
            "INSERT INTO Productos (CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria, UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado) VALUES ('{}','{}','{}','{}','{}','{}','{}',{:.2},{:.2},{:.2},{},{},'{}','{}');\n",
            esc(&p.codigo_producto), esc(&p.codigo_barras), esc(&p.nombre), esc(&p.descripcion),
            esc(&p.id_categoria), esc(&p.id_subcategoria), esc(&p.unidad_medida),
            p.precio_compra, p.precio_venta, p.tasa_impuesto,
            p.stock_actual, p.stock_minimo, esc(&p.ruta_imagen), esc(&p.estado)
        ));
    }
    fs::write("ProductosEscaneadosPOS.sql", out)
}

pub fn crear_backup_local() -> std::io::Result<PathBuf> {
    cerrar_conexion_cacheada();
    let origen = Path::new(ARCHIVO_ACCDB);
    if !origen.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "No se encontró la base de datos local DatosPuntoVenta.accdb",
        ));
    }
    let dir = Path::new("backups");
    fs::create_dir_all(dir)?;
    let marca = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let destino = dir.join(format!("Backup_POS_{}.accdb", marca));
    fs::copy(origen, &destino)?;
    Ok(destino)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_accdb_creacion_esquema_config_y_backup() {
        let orig = std::env::current_dir().unwrap();
        let test_dir = orig.join("target").join("test_accdb");
        let _ = fs::remove_dir_all(&test_dir);
        fs::create_dir_all(&test_dir).unwrap();
        std::env::set_current_dir(&test_dir).unwrap();

        let res = (|| -> Result<(), String> {
            inicializar_base_datos()?;
            assert!(test_dir.join(ARCHIVO_ACCDB).exists());
            let cats = cargar_categorias();
            let subs = cargar_subcategorias();
            assert_eq!(cats.len(), 20);
            assert_eq!(subs.len(), 40);

            guardar_configuracion("COMISION_TARJETA_PCT", "2.50")?;
            assert_eq!(obtener_configuracion("COMISION_TARJETA_PCT", "0.00"), "2.50");

            let backup = crear_backup_local().map_err(|e| e.to_string())?;
            assert!(backup.exists());

            // Verificar decodificación UTF-8 y Windows-1252 (acentos y ñ de Access ODBC)
            assert_eq!(decodificar_bytes_odbc("LA PEQUEÑA".as_bytes()), "LA PEQUEÑA");
            assert_eq!(
                decodificar_bytes_odbc(&[b'L', b'A', b' ', b'P', b'E', b'Q', b'U', b'E', 0xD1, b'A']),
                "LA PEQUEÑA"
            );
            assert_eq!(
                decodificar_bytes_odbc(&[b'B', 0xE1, b's', b'i', b'c', b'a']),
                "Básica"
            );

            // Verificar roundtrip de escritura/lectura con acentos y ñ en Access
            let prod_acc = Producto {
                codigo_producto: "TEST-ACC".into(),
                codigo_barras: "7501234567890".into(),
                nombre: "Café Peñafiel Ñandú Árbol".into(),
                descripcion: "Presentación Especial 600 ml — Niño".into(),
                id_categoria: "CAT-03".into(),
                id_subcategoria: "SUB-05".into(),
                unidad_medida: "Botella".into(),
                precio_compra: 12.50,
                precio_venta: 18.50,
                tasa_impuesto: 0.0,
                stock_actual: 20,
                stock_minimo: 5,
                ruta_imagen: String::new(),
                estado: "Activo".into(),
            };
            insertar_producto(&prod_acc, None)?;
            let prods = cargar_productos();
            let p_leido = prods.iter().find(|p| p.codigo_producto == "TEST-ACC").ok_or("Producto no leído")?;
            assert_eq!(p_leido.nombre, "Café Peñafiel Ñandú Árbol");
            assert_eq!(p_leido.descripcion, "Presentación Especial 600 ml — Niño");
            assert_eq!(cats[0].nombre_categoria, "Abarrotes y Despensa Básica");
            assert_eq!(cats[1].nombre_categoria, "Lácteos y Derivados");

            // Probar venta completa + devolución parcial en Access
            let venta = Venta {
                folio_venta: "VTA-TEST-01".into(),
                fecha: "2026-12-02".into(),
                hora: "12:00:00".into(),
                cajero: "María López".into(),
                cliente: "Público en General".into(),
                metodo_pago: "Efectivo".into(),
                subtotal: 37.0,
                descuento: 0.0,
                impuestos: 0.0,
                total: 37.0,
                pago_recibido: 50.0,
                cambio: 13.0,
                estado: "Completada".into(),
            };
            let det = DetalleVenta {
                id_detalle_venta: "VTA-TEST-01-01".into(),
                folio_venta: "VTA-TEST-01".into(),
                codigo_producto: "TEST-ACC".into(),
                nombre_producto: "Café Peñafiel Ñandú Árbol".into(),
                cantidad: 2,
                precio_unitario: 18.50,
                descuento_linea: 0.0,
                impuesto_linea: 0.0,
                importe_linea: 37.0,
                cantidad_devuelta: 0,
            };
            let mov_v = MovimientoInventario {
                id_movimiento: "MOV-TEST-01".into(),
                codigo_producto: "TEST-ACC".into(),
                tipo_movimiento: "Salida".into(),
                cantidad: 2,
                stock_anterior: 20,
                stock_nuevo: 18,
                motivo: "Venta prueba".into(),
                fecha: "2026-12-02".into(),
                hora: "12:00:00".into(),
                responsable: "".into(), // Probar responsable vacío
            };
            registrar_venta_completa(&venta, &[det], &[mov_v])?;
            let prods2 = cargar_productos();
            let p2 = prods2.iter().find(|p| p.codigo_producto == "TEST-ACC").unwrap();
            assert_eq!(p2.stock_actual, 18);

            let dev = Devolucion {
                folio_devolucion: "DEV-TEST-01".into(),
                folio_venta: "VTA-TEST-01".into(),
                fecha: "2026-12-02".into(),
                hora: "12:05:00".into(),
                tipo_devolucion: "Parcial".into(),
                motivo: "".into(),
                total_reembolsado: 18.50,
                autorizado_por: "Admin".into(),
                estado: "Aplicada".into(),
            };
            let dd = DetalleDevolucion {
                id_detalle_devolucion: "DEV-TEST-01-01".into(),
                folio_devolucion: "DEV-TEST-01".into(),
                codigo_producto: "TEST-ACC".into(),
                nombre_producto: "Café Peñafiel Ñandú Árbol".into(),
                cantidad_devuelta: 1,
                precio_unitario: 18.50,
                monto_reembolsado: 18.50,
            };
            let mov_d = MovimientoInventario {
                id_movimiento: "MOV-TEST-02".into(),
                codigo_producto: "TEST-ACC".into(),
                tipo_movimiento: "Entrada".into(),
                cantidad: 1,
                stock_anterior: 18,
                stock_nuevo: 19,
                motivo: "Devolución prueba".into(),
                fecha: "2026-12-02".into(),
                hora: "12:05:00".into(),
                responsable: "Admin".into(),
            };
            registrar_devolucion_completa(&dev, &[dd], &[mov_d], "Devolución Parcial")?;
            let prods3 = cargar_productos();
            let p3 = prods3.iter().find(|p| p.codigo_producto == "TEST-ACC").unwrap();
            assert_eq!(p3.stock_actual, 19);

            let t0 = std::time::Instant::now();
            let _snap = inicializar_y_cargar_inicio();
            let dt_init = t0.elapsed();
            let t1 = std::time::Instant::now();
            let _rec = cargar_tablas_recarga();
            let dt_rec = t1.elapsed();
            eprintln!("BENCH: init={:?}, recarga={:?}", dt_init, dt_rec);
            Ok(())
        })();

        let _ = std::env::set_current_dir(&orig);
        let _ = fs::remove_dir_all(&test_dir);
        res.expect("Prueba de Access .accdb falló");
    }
}

