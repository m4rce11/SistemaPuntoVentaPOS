use crate::models::{
    Categoria, DetalleDevolucion, DetalleVenta, Devolucion, MovimientoInventario, Producto,
    Subcategoria, UsuarioPOS, Venta,
};
use chrono::Local;
use rusqlite::{params, Connection, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub const ARCHIVO_DB: &str = "DatosPuntoVenta.db";

pub fn abrir_conexion() -> Result<Connection> {
    let conn = Connection::open(ARCHIVO_DB)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(conn)
}

pub fn inicializar_base_datos() -> Result<()> {
    let conn = abrir_conexion()?;
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS Categorias (
            IdCategoria     TEXT PRIMARY KEY,
            NombreCategoria TEXT NOT NULL,
            Descripcion     TEXT NOT NULL,
            Pasillo         TEXT NOT NULL,
            Estado          TEXT NOT NULL DEFAULT 'Activo'
        );

        CREATE TABLE IF NOT EXISTS Subcategorias (
            IdSubcategoria     TEXT PRIMARY KEY,
            IdCategoria        TEXT NOT NULL,
            NombreSubcategoria TEXT NOT NULL,
            Descripcion        TEXT NOT NULL,
            Estado             TEXT NOT NULL DEFAULT 'Activo',
            FOREIGN KEY (IdCategoria) REFERENCES Categorias(IdCategoria)
        );

        CREATE TABLE IF NOT EXISTS Productos (
            CodigoProducto TEXT PRIMARY KEY,
            CodigoBarras   TEXT NOT NULL UNIQUE,
            Nombre         TEXT NOT NULL,
            Descripcion    TEXT NOT NULL,
            IdCategoria    TEXT NOT NULL,
            IdSubcategoria TEXT NOT NULL,
            UnidadMedida   TEXT NOT NULL,
            PrecioCompra   REAL NOT NULL,
            PrecioVenta    REAL NOT NULL,
            TasaImpuesto   REAL NOT NULL DEFAULT 0.0,
            StockActual    INTEGER NOT NULL DEFAULT 0,
            StockMinimo    INTEGER NOT NULL DEFAULT 5,
            RutaImagen     TEXT NOT NULL,
            Estado         TEXT NOT NULL DEFAULT 'Activo',
            FOREIGN KEY (IdCategoria) REFERENCES Categorias(IdCategoria),
            FOREIGN KEY (IdSubcategoria) REFERENCES Subcategorias(IdSubcategoria)
        );

        CREATE TABLE IF NOT EXISTS MovimientosInventario (
            IdMovimiento   TEXT PRIMARY KEY,
            CodigoProducto TEXT NOT NULL,
            TipoMovimiento TEXT NOT NULL,
            Cantidad       INTEGER NOT NULL,
            StockAnterior  INTEGER NOT NULL,
            StockNuevo     INTEGER NOT NULL,
            Motivo         TEXT NOT NULL,
            Fecha          TEXT NOT NULL,
            Hora           TEXT NOT NULL,
            Responsable    TEXT NOT NULL,
            FOREIGN KEY (CodigoProducto) REFERENCES Productos(CodigoProducto)
        );

        CREATE TABLE IF NOT EXISTS Ventas (
            FolioVenta   TEXT PRIMARY KEY,
            Fecha        TEXT NOT NULL,
            Hora         TEXT NOT NULL,
            Cajero       TEXT NOT NULL,
            Cliente      TEXT NOT NULL,
            MetodoPago   TEXT NOT NULL,
            Subtotal     REAL NOT NULL,
            Descuento    REAL NOT NULL,
            Impuestos    REAL NOT NULL,
            Total        REAL NOT NULL,
            PagoRecibido REAL NOT NULL,
            Cambio       REAL NOT NULL,
            Estado       TEXT NOT NULL DEFAULT 'Completada'
        );

        CREATE TABLE IF NOT EXISTS DetalleVentas (
            IdDetalleVenta   TEXT PRIMARY KEY,
            FolioVenta       TEXT NOT NULL,
            CodigoProducto   TEXT NOT NULL,
            NombreProducto   TEXT NOT NULL,
            Cantidad         INTEGER NOT NULL,
            PrecioUnitario   REAL NOT NULL,
            DescuentoLinea   REAL NOT NULL,
            ImpuestoLinea    REAL NOT NULL,
            ImporteLinea     REAL NOT NULL,
            CantidadDevuelta INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (FolioVenta) REFERENCES Ventas(FolioVenta),
            FOREIGN KEY (CodigoProducto) REFERENCES Productos(CodigoProducto)
        );

        CREATE TABLE IF NOT EXISTS Devoluciones (
            FolioDevolucion  TEXT PRIMARY KEY,
            FolioVenta       TEXT NOT NULL,
            Fecha            TEXT NOT NULL,
            Hora             TEXT NOT NULL,
            TipoDevolucion   TEXT NOT NULL,
            Motivo           TEXT NOT NULL,
            TotalReembolsado REAL NOT NULL,
            AutorizadoPor    TEXT NOT NULL,
            Estado           TEXT NOT NULL DEFAULT 'Aplicada',
            FOREIGN KEY (FolioVenta) REFERENCES Ventas(FolioVenta)
        );

        CREATE TABLE IF NOT EXISTS DetalleDevoluciones (
            IdDetalleDevolucion TEXT PRIMARY KEY,
            FolioDevolucion     TEXT NOT NULL,
            CodigoProducto      TEXT NOT NULL,
            NombreProducto      TEXT NOT NULL,
            CantidadDevuelta    INTEGER NOT NULL,
            PrecioUnitario      REAL NOT NULL,
            MontoReembolsado    REAL NOT NULL,
            FOREIGN KEY (FolioDevolucion) REFERENCES Devoluciones(FolioDevolucion),
            FOREIGN KEY (CodigoProducto) REFERENCES Productos(CodigoProducto)
        );

        CREATE TABLE IF NOT EXISTS UsuariosPOS (
            IdUsuario           TEXT PRIMARY KEY,
            Usuario             TEXT NOT NULL UNIQUE,
            NombreCompleto      TEXT NOT NULL,
            ClaveHash           TEXT NOT NULL,
            Rol                 TEXT NOT NULL,
            PermVentas          INTEGER NOT NULL DEFAULT 1,
            PermDescuento       INTEGER NOT NULL DEFAULT 0,
            PermProductos       INTEGER NOT NULL DEFAULT 0,
            PermInventario      INTEGER NOT NULL DEFAULT 0,
            PermDevoluciones    INTEGER NOT NULL DEFAULT 0,
            PermReportes        INTEGER NOT NULL DEFAULT 0,
            PermIA              INTEGER NOT NULL DEFAULT 1,
            PermCorte           INTEGER NOT NULL DEFAULT 0,
            PermAdmin           INTEGER NOT NULL DEFAULT 0,
            PermBajaProductos   INTEGER NOT NULL DEFAULT 0,
            PermEditarFondoCaja INTEGER NOT NULL DEFAULT 0,
            Estado              TEXT NOT NULL DEFAULT 'Activo'
        );

        CREATE TABLE IF NOT EXISTS ConfiguracionPOS (
            Clave TEXT PRIMARY KEY,
            Valor TEXT NOT NULL
        );
        "#,
    )?;

    sembrar_categorias_y_subcategorias(&conn)?;
    sembrar_configuracion_por_defecto(&conn)?;
    Ok(())
}

fn sembrar_configuracion_por_defecto(conn: &Connection) -> Result<()> {
    let defaults = [
        ("PALETA_COLORES", "ELEVENTA_AZUL"),
        ("FONDO_CAJA_INICIAL", "500.00"),
        ("NOMBRE_NEGOCIO", "Minisúper y Abarrotes 'El Progreso'"),
        ("COMISION_TARJETA_PCT", "0.00"),
        ("CONFIGURACION_INICIAL_COMPLETADA", "0"),
    ];
    for (k, v) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO ConfiguracionPOS (Clave, Valor) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }
    Ok(())
}

fn sembrar_categorias_y_subcategorias(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM Categorias", [], |r| r.get(0))?;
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
            "INSERT INTO Categorias (IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado) VALUES (?1, ?2, ?3, ?4, 'Activo')",
            params![id, nom, desc, pasillo],
        )?;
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
            "INSERT INTO Subcategorias (IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado) VALUES (?1, ?2, ?3, ?4, 'Activo')",
            params![id, id_cat, nom, desc],
        )?;
    }
    Ok(())
}

pub fn es_primera_ejecucion() -> bool {
    let Ok(conn) = abrir_conexion() else {
        return true;
    };
    let flag = obtener_configuracion_conn(&conn, "CONFIGURACION_INICIAL_COMPLETADA", "0");
    if flag != "1" {
        return true;
    }
    let admins: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM UsuariosPOS WHERE Rol='Administrador' AND Estado='Activo'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    admins == 0
}

fn obtener_configuracion_conn(conn: &Connection, clave: &str, defecto: &str) -> String {
    conn.query_row(
        "SELECT Valor FROM ConfiguracionPOS WHERE Clave = ?1",
        params![clave],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_else(|_| defecto.to_string())
}

pub fn obtener_configuracion(clave: &str, defecto: &str) -> String {
    match abrir_conexion() {
        Ok(conn) => obtener_configuracion_conn(&conn, clave, defecto),
        Err(_) => defecto.to_string(),
    }
}

pub fn guardar_configuracion(clave: &str, valor: &str) -> Result<()> {
    let conn = abrir_conexion()?;
    conn.execute(
        "INSERT INTO ConfiguracionPOS (Clave, Valor) VALUES (?1, ?2)
         ON CONFLICT(Clave) DO UPDATE SET Valor = excluded.Valor",
        params![clave, valor],
    )?;
    Ok(())
}

pub fn cargar_categorias() -> Vec<Categoria> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare("SELECT IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado FROM Categorias ORDER BY IdCategoria") else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(Categoria {
            id_categoria: r.get(0)?,
            nombre_categoria: r.get(1)?,
            descripcion: r.get(2)?,
            pasillo: r.get(3)?,
            estado: r.get(4)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_subcategorias() -> Vec<Subcategoria> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare("SELECT IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado FROM Subcategorias ORDER BY IdSubcategoria") else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(Subcategoria {
            id_subcategoria: r.get(0)?,
            id_categoria: r.get(1)?,
            nombre_subcategoria: r.get(2)?,
            descripcion: r.get(3)?,
            estado: r.get(4)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_productos() -> Vec<Producto> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria,
                UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado
         FROM Productos ORDER BY CodigoProducto",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(Producto {
            codigo_producto: r.get(0)?,
            codigo_barras: r.get(1)?,
            nombre: r.get(2)?,
            descripcion: r.get(3)?,
            id_categoria: r.get(4)?,
            id_subcategoria: r.get(5)?,
            unidad_medida: r.get(6)?,
            precio_compra: r.get(7)?,
            precio_venta: r.get(8)?,
            tasa_impuesto: r.get(9)?,
            stock_actual: r.get(10)?,
            stock_minimo: r.get(11)?,
            ruta_imagen: r.get(12)?,
            estado: r.get(13)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_movimientos() -> Vec<MovimientoInventario> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable
         FROM MovimientosInventario ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(MovimientoInventario {
            id_movimiento: r.get(0)?,
            codigo_producto: r.get(1)?,
            tipo_movimiento: r.get(2)?,
            cantidad: r.get(3)?,
            stock_anterior: r.get(4)?,
            stock_nuevo: r.get(5)?,
            motivo: r.get(6)?,
            fecha: r.get(7)?,
            hora: r.get(8)?,
            responsable: r.get(9)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_ventas() -> Vec<Venta> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado
         FROM Ventas ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(Venta {
            folio_venta: r.get(0)?,
            fecha: r.get(1)?,
            hora: r.get(2)?,
            cajero: r.get(3)?,
            cliente: r.get(4)?,
            metodo_pago: r.get(5)?,
            subtotal: r.get(6)?,
            descuento: r.get(7)?,
            impuestos: r.get(8)?,
            total: r.get(9)?,
            pago_recibido: r.get(10)?,
            cambio: r.get(11)?,
            estado: r.get(12)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_detalles_venta() -> Vec<DetalleVenta> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta
         FROM DetalleVentas",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(DetalleVenta {
            id_detalle_venta: r.get(0)?,
            folio_venta: r.get(1)?,
            codigo_producto: r.get(2)?,
            nombre_producto: r.get(3)?,
            cantidad: r.get(4)?,
            precio_unitario: r.get(5)?,
            descuento_linea: r.get(6)?,
            impuesto_linea: r.get(7)?,
            importe_linea: r.get(8)?,
            cantidad_devuelta: r.get(9)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_devoluciones() -> Vec<Devolucion> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado
         FROM Devoluciones ORDER BY Fecha DESC, Hora DESC",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(Devolucion {
            folio_devolucion: r.get(0)?,
            folio_venta: r.get(1)?,
            fecha: r.get(2)?,
            hora: r.get(3)?,
            tipo_devolucion: r.get(4)?,
            motivo: r.get(5)?,
            total_reembolsado: r.get(6)?,
            autorizado_por: r.get(7)?,
            estado: r.get(8)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn cargar_usuarios() -> Vec<UsuarioPOS> {
    let Ok(conn) = abrir_conexion() else { return vec![]; };
    let Ok(mut stmt) = conn.prepare(
        "SELECT IdUsuario, Usuario, NombreCompleto, ClaveHash, Rol,
                PermVentas, PermDescuento, PermProductos, PermInventario,
                PermDevoluciones, PermReportes, PermIA, PermCorte, PermAdmin,
                PermBajaProductos, PermEditarFondoCaja, Estado
         FROM UsuariosPOS ORDER BY IdUsuario",
    ) else { return vec![]; };
    let rows = stmt.query_map([], |r| {
        Ok(UsuarioPOS {
            id_usuario: r.get(0)?,
            usuario: r.get(1)?,
            nombre_completo: r.get(2)?,
            clave_hash: r.get(3)?,
            rol: r.get(4)?,
            perm_ventas: r.get::<_, i32>(5)? != 0,
            perm_descuento: r.get::<_, i32>(6)? != 0,
            perm_productos: r.get::<_, i32>(7)? != 0,
            perm_inventario: r.get::<_, i32>(8)? != 0,
            perm_devoluciones: r.get::<_, i32>(9)? != 0,
            perm_reportes: r.get::<_, i32>(10)? != 0,
            perm_ia: r.get::<_, i32>(11)? != 0,
            perm_corte: r.get::<_, i32>(12)? != 0,
            perm_admin: r.get::<_, i32>(13)? != 0,
            perm_baja_productos: r.get::<_, i32>(14)? != 0,
            perm_editar_fondo_caja: r.get::<_, i32>(15)? != 0,
            estado: r.get(16)?,
        })
    });
    rows.map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
}

pub fn guardar_setup_inicial(usuarios: &[UsuarioPOS]) -> Result<()> {
    let mut conn = abrir_conexion()?;
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM UsuariosPOS", [])?;
    for u in usuarios {
        insertar_usuario_tx(&tx, u)?;
    }
    tx.commit()?;
    Ok(())
}

fn insertar_usuario_tx(tx: &Connection, u: &UsuarioPOS) -> Result<()> {
    tx.execute(
        "INSERT INTO UsuariosPOS (
            IdUsuario, Usuario, NombreCompleto, ClaveHash, Rol,
            PermVentas, PermDescuento, PermProductos, PermInventario,
            PermDevoluciones, PermReportes, PermIA, PermCorte, PermAdmin,
            PermBajaProductos, PermEditarFondoCaja, Estado
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            u.id_usuario,
            u.usuario,
            u.nombre_completo,
            u.clave_hash,
            u.rol,
            u.perm_ventas as i32,
            u.perm_descuento as i32,
            u.perm_productos as i32,
            u.perm_inventario as i32,
            u.perm_devoluciones as i32,
            u.perm_reportes as i32,
            u.perm_ia as i32,
            u.perm_corte as i32,
            u.perm_admin as i32,
            u.perm_baja_productos as i32,
            u.perm_editar_fondo_caja as i32,
            u.estado,
        ],
    )?;
    Ok(())
}

pub fn insertar_usuario(u: &UsuarioPOS) -> Result<()> {
    let conn = abrir_conexion()?;
    insertar_usuario_tx(&conn, u)
}

pub fn actualizar_usuario(u: &UsuarioPOS) -> Result<()> {
    let conn = abrir_conexion()?;
    conn.execute(
        "UPDATE UsuariosPOS SET
            Usuario=?2, NombreCompleto=?3, ClaveHash=?4, Rol=?5,
            PermVentas=?6, PermDescuento=?7, PermProductos=?8, PermInventario=?9,
            PermDevoluciones=?10, PermReportes=?11, PermIA=?12, PermCorte=?13, PermAdmin=?14,
            PermBajaProductos=?15, PermEditarFondoCaja=?16, Estado=?17
         WHERE IdUsuario=?1",
        params![
            u.id_usuario,
            u.usuario,
            u.nombre_completo,
            u.clave_hash,
            u.rol,
            u.perm_ventas as i32,
            u.perm_descuento as i32,
            u.perm_productos as i32,
            u.perm_inventario as i32,
            u.perm_devoluciones as i32,
            u.perm_reportes as i32,
            u.perm_ia as i32,
            u.perm_corte as i32,
            u.perm_admin as i32,
            u.perm_baja_productos as i32,
            u.perm_editar_fondo_caja as i32,
            u.estado,
        ],
    )?;
    Ok(())
}

pub fn insertar_producto(p: &Producto, mov: Option<&MovimientoInventario>) -> Result<()> {
    let mut conn = abrir_conexion()?;
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO Productos (
            CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria,
            UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            p.codigo_producto, p.codigo_barras, p.nombre, p.descripcion,
            p.id_categoria, p.id_subcategoria, p.unidad_medida,
            p.precio_compra, p.precio_venta, p.tasa_impuesto,
            p.stock_actual, p.stock_minimo, p.ruta_imagen, p.estado
        ],
    )?;
    if let Some(m) = mov {
        insertar_movimiento_tx(&tx, m)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn actualizar_producto(p: &Producto) -> Result<()> {
    let conn = abrir_conexion()?;
    conn.execute(
        "UPDATE Productos SET
            CodigoBarras=?2, Nombre=?3, Descripcion=?4, IdCategoria=?5, IdSubcategoria=?6,
            UnidadMedida=?7, PrecioCompra=?8, PrecioVenta=?9, TasaImpuesto=?10,
            StockActual=?11, StockMinimo=?12, RutaImagen=?13, Estado=?14
         WHERE CodigoProducto=?1",
        params![
            p.codigo_producto, p.codigo_barras, p.nombre, p.descripcion,
            p.id_categoria, p.id_subcategoria, p.unidad_medida,
            p.precio_compra, p.precio_venta, p.tasa_impuesto,
            p.stock_actual, p.stock_minimo, p.ruta_imagen, p.estado
        ],
    )?;
    Ok(())
}

pub fn registrar_movimiento_stock(codigo_producto: &str, nuevo_stock: i32, mov: &MovimientoInventario) -> Result<()> {
    let mut conn = abrir_conexion()?;
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE Productos SET StockActual = ?2 WHERE CodigoProducto = ?1",
        params![codigo_producto, nuevo_stock],
    )?;
    insertar_movimiento_tx(&tx, mov)?;
    tx.commit()?;
    Ok(())
}

fn insertar_movimiento_tx(tx: &Connection, m: &MovimientoInventario) -> Result<()> {
    tx.execute(
        "INSERT INTO MovimientosInventario (
            IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            m.id_movimiento, m.codigo_producto, m.tipo_movimiento, m.cantidad,
            m.stock_anterior, m.stock_nuevo, m.motivo, m.fecha, m.hora, m.responsable
        ],
    )?;
    Ok(())
}

pub fn registrar_venta_completa(
    venta: &Venta,
    detalles: &[DetalleVenta],
    movimientos: &[MovimientoInventario],
) -> Result<()> {
    let mut conn = abrir_conexion()?;
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO Ventas (
            FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            venta.folio_venta, venta.fecha, venta.hora, venta.cajero, venta.cliente,
            venta.metodo_pago, venta.subtotal, venta.descuento, venta.impuestos,
            venta.total, venta.pago_recibido, venta.cambio, venta.estado
        ],
    )?;
    for d in detalles {
        tx.execute(
            "INSERT INTO DetalleVentas (
                IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                d.id_detalle_venta, d.folio_venta, d.codigo_producto, d.nombre_producto,
                d.cantidad, d.precio_unitario, d.descuento_linea, d.impuesto_linea,
                d.importe_linea, d.cantidad_devuelta
            ],
        )?;
        tx.execute(
            "UPDATE Productos SET StockActual = MAX(0, StockActual - ?2) WHERE CodigoProducto = ?1",
            params![d.codigo_producto, d.cantidad],
        )?;
    }
    for m in movimientos {
        insertar_movimiento_tx(&tx, m)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn registrar_devolucion_completa(
    dev: &Devolucion,
    detalles_dev: &[DetalleDevolucion],
    movimientos: &[MovimientoInventario],
    nuevo_estado_venta: &str,
) -> Result<()> {
    let mut conn = abrir_conexion()?;
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO Devoluciones (
            FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            dev.folio_devolucion, dev.folio_venta, dev.fecha, dev.hora,
            dev.tipo_devolucion, dev.motivo, dev.total_reembolsado,
            dev.autorizado_por, dev.estado
        ],
    )?;
    for dd in detalles_dev {
        tx.execute(
            "INSERT INTO DetalleDevoluciones (
                IdDetalleDevolucion, FolioDevolucion, CodigoProducto, NombreProducto, CantidadDevuelta, PrecioUnitario, MontoReembolsado
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                dd.id_detalle_devolucion, dd.folio_devolucion, dd.codigo_producto,
                dd.nombre_producto, dd.cantidad_devuelta, dd.precio_unitario, dd.monto_reembolsado
            ],
        )?;
        tx.execute(
            "UPDATE DetalleVentas SET CantidadDevuelta = CantidadDevuelta + ?3
             WHERE FolioVenta = ?1 AND CodigoProducto = ?2",
            params![dev.folio_venta, dd.codigo_producto, dd.cantidad_devuelta],
        )?;
        tx.execute(
            "UPDATE Productos SET StockActual = StockActual + ?2 WHERE CodigoProducto = ?1",
            params![dd.codigo_producto, dd.cantidad_devuelta],
        )?;
    }
    tx.execute(
        "UPDATE Ventas SET Estado = ?2 WHERE FolioVenta = ?1",
        params![dev.folio_venta, nuevo_estado_venta],
    )?;
    for m in movimientos {
        insertar_movimiento_tx(&tx, m)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn exportar_respaldo_productos_sql(productos: &[Producto]) -> std::io::Result<()> {
    let mut out = String::from("-- Respaldo automático de productos Navarro POS (Rust)\n");
    for p in productos {
        let esc = |s: &str| s.replace('\'', "''");
        out.push_str(&format!(
            "INSERT OR REPLACE INTO Productos (CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria, UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado) VALUES ('{}','{}','{}','{}','{}','{}','{}',{:.2},{:.2},{:.2},{},{},'{}','{}');\n",
            esc(&p.codigo_producto), esc(&p.codigo_barras), esc(&p.nombre), esc(&p.descripcion),
            esc(&p.id_categoria), esc(&p.id_subcategoria), esc(&p.unidad_medida),
            p.precio_compra, p.precio_venta, p.tasa_impuesto,
            p.stock_actual, p.stock_minimo, esc(&p.ruta_imagen), esc(&p.estado)
        ));
    }
    fs::write("ProductosEscaneadosPOS.sql", out)
}

pub fn crear_backup_local() -> std::io::Result<PathBuf> {
    let origen = Path::new(ARCHIVO_DB);
    if !origen.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "No se encontró la base de datos local DatosPuntoVenta.db",
        ));
    }
    let dir = Path::new("backups");
    fs::create_dir_all(dir)?;
    let marca = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let destino = dir.join(format!("Backup_POS_{}.db", marca));
    fs::copy(origen, &destino)?;
    Ok(destino)
}
