package Principal.SistemaPuntoVentaPOS.Modelo;

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.sql.Connection;
import java.sql.DatabaseMetaData;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;

import Principal.SistemaPuntoVentaPOS.Librerias.ListCrud;

public class GestorBaseDatosPOS {

    public static final String SERVIDOR_SQL = "localhost:1433";
    public static final String NOMBRE_BD_SQL = "PuntoVentaPOS";
    public static final String USUARIO_SQL = "sa";
    public static final String PASSWORD_SQL = "12345";
    public static final String ARCHIVO_ACCDB = "DatosPuntoVenta.accdb";
    private static String ultimoEstadoConexion = "● Sin conexión a BD";
    private static boolean tablasExtendidasVerificadas = false;

    public static ConexionBD abrirConexion() {
        inicializarBaseLocalSiNoExiste();
        ConexionBD con = new Conexion_SQL(SERVIDOR_SQL, NOMBRE_BD_SQL, USUARIO_SQL, PASSWORD_SQL);
        actualizarEstadoConexion(con);
        if (!tablasExtendidasVerificadas && con.getConexion() != null) {
            asegurarTablasUsuariosYConfig(con.getConexion());
            tablasExtendidasVerificadas = true;
        }
        return con;
    }

    public static void asegurarTablasUsuariosYConfig(Connection con) {
        if (con == null) return;
        try {
            boolean esSqlServer = false;
            try {
                String prod = con.getMetaData().getDatabaseProductName();
                esSqlServer = prod != null && prod.toLowerCase().contains("sql server");
            } catch (Exception ignore) {
            }

            if (!existeTabla(con, "UsuariosPOS")) {
                try (Statement st = con.createStatement()) {
                    if (esSqlServer) {
                        st.execute("CREATE TABLE UsuariosPOS ("
                                + "IdUsuario VARCHAR(15) NOT NULL PRIMARY KEY, "
                                + "Usuario VARCHAR(40) NOT NULL, "
                                + "NombreCompleto VARCHAR(100) NOT NULL, "
                                + "ClaveHash VARCHAR(100) NOT NULL, "
                                + "Rol VARCHAR(25) NOT NULL, "
                                + "PermVentas VARCHAR(5) NOT NULL, "
                                + "PermDescuento VARCHAR(5) NOT NULL, "
                                + "PermProductos VARCHAR(5) NOT NULL, "
                                + "PermInventario VARCHAR(5) NOT NULL, "
                                + "PermDevoluciones VARCHAR(5) NOT NULL, "
                                + "PermReportes VARCHAR(5) NOT NULL, "
                                + "PermIA VARCHAR(5) NOT NULL, "
                                + "PermCorte VARCHAR(5) NOT NULL, "
                                + "PermAdmin VARCHAR(5) NOT NULL, "
                                + "PermBajaProductos VARCHAR(5) NOT NULL, "
                                + "PermEditarFondoCaja VARCHAR(5) NOT NULL, "
                                + "Estado VARCHAR(15) NOT NULL)");
                    } else {
                        st.execute("CREATE TABLE UsuariosPOS ("
                                + "IdUsuario TEXT(15) PRIMARY KEY, "
                                + "Usuario TEXT(40), "
                                + "NombreCompleto TEXT(100), "
                                + "ClaveHash TEXT(100), "
                                + "Rol TEXT(25), "
                                + "PermVentas TEXT(5), "
                                + "PermDescuento TEXT(5), "
                                + "PermProductos TEXT(5), "
                                + "PermInventario TEXT(5), "
                                + "PermDevoluciones TEXT(5), "
                                + "PermReportes TEXT(5), "
                                + "PermIA TEXT(5), "
                                + "PermCorte TEXT(5), "
                                + "PermAdmin TEXT(5), "
                                + "PermBajaProductos TEXT(5), "
                                + "PermEditarFondoCaja TEXT(5), "
                                + "Estado TEXT(15))");
                    }
                }
            } else {
                asegurarColumnaUsuarios(con, "PermBajaProductos", esSqlServer ? "VARCHAR(5)" : "TEXT(5)");
                asegurarColumnaUsuarios(con, "PermEditarFondoCaja", esSqlServer ? "VARCHAR(5)" : "TEXT(5)");
                try (Statement st = con.createStatement()) {
                    st.executeUpdate("UPDATE UsuariosPOS SET PermBajaProductos = '1', PermEditarFondoCaja = '1' WHERE Rol = 'Administrador' AND (PermBajaProductos IS NULL OR PermBajaProductos = '')");
                    st.executeUpdate("UPDATE UsuariosPOS SET PermBajaProductos = '0' WHERE PermBajaProductos IS NULL OR PermBajaProductos = ''");
                    st.executeUpdate("UPDATE UsuariosPOS SET PermEditarFondoCaja = '0' WHERE PermEditarFondoCaja IS NULL OR PermEditarFondoCaja = ''");
                }
            }

            if (!existeTabla(con, "ConfiguracionPOS")) {
                try (Statement st = con.createStatement()) {
                    if (esSqlServer) {
                        st.execute("CREATE TABLE ConfiguracionPOS ("
                                + "Clave VARCHAR(60) NOT NULL PRIMARY KEY, "
                                + "Valor VARCHAR(200) NOT NULL)");
                    } else {
                        st.execute("CREATE TABLE ConfiguracionPOS ("
                                + "Clave TEXT(60) PRIMARY KEY, "
                                + "Valor TEXT(200))");
                    }
                }
            }

            BaseDatos bd = new BaseDatos(con);
            if (bd.consultar("UsuariosPOS", "IdUsuario", "").isEmpty()) {
                UsuarioPOS admin = new UsuarioPOS(
                        "USR-01", "admin", "Administrador General",
                        UsuarioPOS.hashClave("1234"), "Administrador",
                        "1", "1", "1", "1", "1", "1", "1", "1", "1", "1", "1", "Activo"
                );
                UsuarioPOS cajero = new UsuarioPOS(
                        "USR-02", "cajero", "Cajero Turno 1",
                        UsuarioPOS.hashClave("0000"), "Cajero",
                        "1", "1", "1", "1", "1", "1", "1", "1", "0", "0", "0", "Activo"
                );
                String cols = "IdUsuario, Usuario, NombreCompleto, ClaveHash, Rol, "
                        + "PermVentas, PermDescuento, PermProductos, PermInventario, "
                        + "PermDevoluciones, PermReportes, PermIA, PermCorte, PermAdmin, "
                        + "PermBajaProductos, PermEditarFondoCaja, Estado";
                bd.insertar("UsuariosPOS", cols, admin.aArregloSQL());
                bd.insertar("UsuariosPOS", cols, cajero.aArregloSQL());
            }

            if (!bd.existe("ConfiguracionPOS", "Clave = 'PALETA_COLORES'")) {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {"PALETA_COLORES", "ELEVENTA_AZUL"});
            }
            if (!bd.existe("ConfiguracionPOS", "Clave = 'FONDO_CAJA_INICIAL'")) {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {"FONDO_CAJA_INICIAL", "500.00"});
            }
            if (!bd.existe("ConfiguracionPOS", "Clave = 'NOMBRE_NEGOCIO'")) {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {"NOMBRE_NEGOCIO", "Minisúper y Abarrotes 'El Progreso'"});
            }
            if (!bd.existe("ConfiguracionPOS", "Clave = 'CONFIGURACION_INICIAL_COMPLETADA'")) {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {"CONFIGURACION_INICIAL_COMPLETADA", "0"});
            }
            if (!bd.existe("ConfiguracionPOS", "Clave = 'COMISION_TARJETA_PCT'")) {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {"COMISION_TARJETA_PCT", "0.00"});
            }
        } catch (Exception e) {
            System.err.println("Error al verificar tablas UsuariosPOS/ConfiguracionPOS: " + e.getMessage());
        }
    }

    public static boolean esPrimeraEjecucion() {
        return !"1".equals(obtenerConfiguracion("CONFIGURACION_INICIAL_COMPLETADA", "0").trim());
    }

    private static void asegurarColumnaUsuarios(Connection con, String columna, String tipoSql) {
        try {
            DatabaseMetaData meta = con.getMetaData();
            boolean existe = false;
            try (ResultSet rs = meta.getColumns(null, null, null, null)) {
                while (rs.next()) {
                    String t = rs.getString("TABLE_NAME");
                    String c = rs.getString("COLUMN_NAME");
                    if (t != null && c != null && t.equalsIgnoreCase("UsuariosPOS") && c.equalsIgnoreCase(columna)) {
                        existe = true;
                        break;
                    }
                }
            }
            if (!existe) {
                try (Statement st = con.createStatement()) {
                    st.execute("ALTER TABLE UsuariosPOS ADD COLUMN " + columna + " " + tipoSql);
                }
            }
        } catch (Exception ignore) {
        }
    }

    private static boolean existeTabla(Connection con, String nombreTabla) {
        try {
            DatabaseMetaData meta = con.getMetaData();
            try (ResultSet rs = meta.getTables(null, null, null, new String[] {"TABLE"})) {
                while (rs.next()) {
                    String t = rs.getString("TABLE_NAME");
                    if (t != null && t.equalsIgnoreCase(nombreTabla)) {
                        return true;
                    }
                }
            }
        } catch (Exception ignore) {
        }
        return false;
    }

    public static String obtenerConfiguracion(String clave, String valorPorDefecto) {
        ConexionBD con = abrirConexion();
        try {
            if (con.getConexion() == null) return valorPorDefecto;
            try (PreparedStatement ps = con.getConexion().prepareStatement("SELECT Valor FROM ConfiguracionPOS WHERE Clave = ?")) {
                ps.setString(1, clave);
                try (ResultSet rs = ps.executeQuery()) {
                    if (rs.next()) {
                        String val = rs.getString(1);
                        if (val != null && !val.isBlank()) return val;
                    }
                }
            }
        } catch (Exception ignore) {
        } finally {
            con.cerrarConexion();
        }
        return valorPorDefecto;
    }

    public static void guardarConfiguracion(String clave, String valor) {
        ConexionBD con = abrirConexion();
        try {
            if (con.getConexion() == null) return;
            BaseDatos bd = new BaseDatos(con.getConexion());
            String escClave = clave.replace("'", "''");
            if (bd.existe("ConfiguracionPOS", "Clave = '" + escClave + "'")) {
                bd.modificar("ConfiguracionPOS", "Valor", valor, "Clave = '" + escClave + "'");
            } else {
                bd.insertar("ConfiguracionPOS", "Clave, Valor", new String[] {clave, valor});
            }
        } catch (Exception ignore) {
        } finally {
            con.cerrarConexion();
        }
    }

    public static String getUltimoEstadoConexion() {
        return ultimoEstadoConexion;
    }

    private static void actualizarEstadoConexion(ConexionBD con) {
        if (con == null || con.getConexion() == null) {
            ultimoEstadoConexion = "● Base de Datos Desconectada";
            return;
        }
        try {
            String prod = con.getConexion().getMetaData().getDatabaseProductName();
            if (prod != null && prod.toLowerCase().contains("sql server")) {
                ultimoEstadoConexion = "● SQL Server Conectado";
            } else {
                ultimoEstadoConexion = "● BD Local Conectada (" + ARCHIVO_ACCDB + ")";
            }
        } catch (Exception e) {
            ultimoEstadoConexion = "● Base de Datos Conectada";
        }
    }

    public static void inicializarBaseLocalSiNoExiste() {
        File archivo = new File(ARCHIVO_ACCDB);
        if (archivo.exists()) {
            return;
        }
        try {
            Class.forName("net.ucanaccess.jdbc.UcanaccessDriver");
            try (Connection con = DriverManager.getConnection(
                    "jdbc:ucanaccess://" + ARCHIVO_ACCDB + ";newDatabaseVersion=V2010", "", "");
                 Statement st = con.createStatement()) {

                st.execute("CREATE TABLE Categorias ("
                        + "IdCategoria TEXT(15) PRIMARY KEY, "
                        + "NombreCategoria TEXT(80), "
                        + "Descripcion TEXT(200), "
                        + "Pasillo TEXT(30), "
                        + "Estado TEXT(15))");

                st.execute("CREATE TABLE Subcategorias ("
                        + "IdSubcategoria TEXT(15) PRIMARY KEY, "
                        + "IdCategoria TEXT(15), "
                        + "NombreSubcategoria TEXT(80), "
                        + "Descripcion TEXT(200), "
                        + "Estado TEXT(15))");

                st.execute("CREATE TABLE Productos ("
                        + "CodigoProducto TEXT(20) PRIMARY KEY, "
                        + "CodigoBarras TEXT(30), "
                        + "Nombre TEXT(120), "
                        + "Descripcion TEXT(220), "
                        + "IdCategoria TEXT(15), "
                        + "IdSubcategoria TEXT(15), "
                        + "UnidadMedida TEXT(25), "
                        + "PrecioCompra DOUBLE, "
                        + "PrecioVenta DOUBLE, "
                        + "TasaImpuesto DOUBLE, "
                        + "StockActual INTEGER, "
                        + "StockMinimo INTEGER, "
                        + "RutaImagen TEXT(200), "
                        + "Estado TEXT(15))");

                st.execute("CREATE TABLE MovimientosInventario ("
                        + "IdMovimiento TEXT(25) PRIMARY KEY, "
                        + "CodigoProducto TEXT(20), "
                        + "TipoMovimiento TEXT(20), "
                        + "Cantidad INTEGER, "
                        + "StockAnterior INTEGER, "
                        + "StockNuevo INTEGER, "
                        + "Motivo TEXT(200), "
                        + "Fecha TEXT(10), "
                        + "Hora TEXT(8), "
                        + "Responsable TEXT(80))");

                st.execute("CREATE TABLE Ventas ("
                        + "FolioVenta TEXT(25) PRIMARY KEY, "
                        + "Fecha TEXT(10), "
                        + "Hora TEXT(8), "
                        + "Cajero TEXT(80), "
                        + "Cliente TEXT(100), "
                        + "MetodoPago TEXT(30), "
                        + "Subtotal DOUBLE, "
                        + "Descuento DOUBLE, "
                        + "Impuestos DOUBLE, "
                        + "Total DOUBLE, "
                        + "PagoRecibido DOUBLE, "
                        + "Cambio DOUBLE, "
                        + "Estado TEXT(25))");

                st.execute("CREATE TABLE DetalleVentas ("
                        + "IdDetalleVenta TEXT(30) PRIMARY KEY, "
                        + "FolioVenta TEXT(25), "
                        + "CodigoProducto TEXT(20), "
                        + "NombreProducto TEXT(120), "
                        + "Cantidad INTEGER, "
                        + "PrecioUnitario DOUBLE, "
                        + "DescuentoLinea DOUBLE, "
                        + "ImpuestoLinea DOUBLE, "
                        + "ImporteLinea DOUBLE, "
                        + "CantidadDevuelta INTEGER)");

                st.execute("CREATE TABLE Devoluciones ("
                        + "FolioDevolucion TEXT(25) PRIMARY KEY, "
                        + "FolioVenta TEXT(25), "
                        + "Fecha TEXT(10), "
                        + "Hora TEXT(8), "
                        + "TipoDevolucion TEXT(20), "
                        + "Motivo TEXT(200), "
                        + "TotalReembolsado DOUBLE, "
                        + "AutorizadoPor TEXT(80), "
                        + "Estado TEXT(20))");

                st.execute("CREATE TABLE DetalleDevoluciones ("
                        + "IdDetalleDevolucion TEXT(30) PRIMARY KEY, "
                        + "FolioDevolucion TEXT(25), "
                        + "CodigoProducto TEXT(20), "
                        + "NombreProducto TEXT(120), "
                        + "CantidadDevuelta INTEGER, "
                        + "PrecioUnitario DOUBLE, "
                        + "MontoReembolsado DOUBLE)");

                BaseDatos bd = new BaseDatos(con);

                String[][] categoriasIniciales = {
                    {"CAT-01", "Abarrotes y Despensa Básica", "Granos, semillas, aceites, pastas, harinas y azúcar de consumo diario", "Pasillo 1", "Activo"},
                    {"CAT-02", "Lácteos y Derivados", "Leches enteras, deslactosadas, evaporadas, quesos, cremas y yogures", "Refrigerador 1", "Activo"},
                    {"CAT-03", "Bebidas y Refrescos", "Refrescos carbonatados, aguas purificadas, jugos, néctares e isotónicos", "Refrigerador 2", "Activo"},
                    {"CAT-04", "Botanas y Frituras", "Papas fritas, frituras de maíz, cacahuates, semillas y palomitas", "Pasillo 2", "Activo"},
                    {"CAT-05", "Panadería y Galletas", "Pan de caja, bollería empacada, pastelitos y galletas dulces o saladas", "Pasillo 3", "Activo"},
                    {"CAT-06", "Enlatados y Conservas", "Atún, sardinas, chiles en escabeche, elotes, verduras y frijoles en lata", "Pasillo 4", "Activo"},
                    {"CAT-07", "Salchichonería y Carnes Frías", "Jamón, salchicha, tocino, chorizo, mortadela y embutidos refrigerados", "Refrigerador 3", "Activo"},
                    {"CAT-08", "Frutas y Verduras Frescas", "Frutas de temporada, verduras, hortalizas y hierbas frescas por kilo o pieza", "Área Frescos", "Activo"},
                    {"CAT-09", "Dulcería y Chocolates", "Chocolates en barra, bombones, caramelos, gomitas, paletas y dulces típicos", "Mostrador 1", "Activo"},
                    {"CAT-10", "Café, Té y Desayuno", "Café soluble y tostado, tés, cereales de caja, avena, miel y mermeladas", "Pasillo 5", "Activo"},
                    {"CAT-11", "Salsas, Condimentos y Especias", "Salsas picantes, cátsup, mayonesa, mostaza, vinagres, consomés y especias", "Pasillo 6", "Activo"},
                    {"CAT-12", "Limpieza del Hogar", "Detergentes en polvo y líquidos, suavizantes, cloro, multiusos y lavatrastes", "Pasillo 7", "Activo"},
                    {"CAT-13", "Papel e Higiene Doméstica", "Papel higiénico, servilletas, toallas de cocina, aluminio y desechables", "Pasillo 8", "Activo"},
                    {"CAT-14", "Higiene y Cuidado Personal", "Shampoo, jabón de tocador, desodorantes, pasta dental, rastrillos y cremas", "Pasillo 9", "Activo"},
                    {"CAT-15", "Bebés y Maternidad", "Pañales desechables, toallitas húmedas, fórmulas infantiles y papillas", "Pasillo 10", "Activo"},
                    {"CAT-16", "Mascotas", "Alimento seco y sobres húmedos para perro y gato, premios y arena sanitaria", "Pasillo 11", "Activo"},
                    {"CAT-17", "Congelados y Hielo", "Helados, paletas congeladas, vegetales congelados, pizzas y bolsas de hielo", "Congelador 1", "Activo"},
                    {"CAT-18", "Farmacia de Mostrador OTC", "Analgésicos de venta libre, antigripales, sueros orales y material de curación", "Mostrador 2", "Activo"},
                    {"CAT-19", "Hogar, Veladoras y Ferretería", "Pilas alcalinas, focos LED, encendedores, veladoras, escobas y jarciería", "Pasillo 12", "Activo"},
                    {"CAT-20", "Bebidas sin Alcohol y Mezcladores", "Cervezas sin alcohol, sangrías, agua mineral, tónicas, jarabes y energizantes", "Refrigerador 4", "Activo"}
                };
                for (String[] c : categoriasIniciales) {
                    bd.insertar("Categorias", "IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado", c);
                }

                String[][] subcategoriasIniciales = {
                    {"SUB-01", "CAT-01", "Granos, Arroz y Frijol", "Arroz, frijol, lenteja, garbanzo, maíz palomero y azúcar", "Activo"},
                    {"SUB-02", "CAT-01", "Aceites, Pastas y Harinas", "Aceites comestibles, pastas para sopa y harinas de trigo y maíz", "Activo"},
                    {"SUB-03", "CAT-02", "Leche Líquida y Evaporada", "Leche entera, deslactosada, light, saborizada y evaporada", "Activo"},
                    {"SUB-04", "CAT-02", "Quesos, Crema y Yogur", "Quesos frescos, manchego, crema ácida, mantequilla y yogur", "Activo"},
                    {"SUB-05", "CAT-03", "Refrescos Carbonatados", "Refrescos de cola y sabores en lata, vidrio y PET", "Activo"},
                    {"SUB-06", "CAT-03", "Aguas, Jugos e Isotónicos", "Agua natural, jugos de fruta, tés helados y bebidas deportivas", "Activo"},
                    {"SUB-07", "CAT-04", "Papas y Frituras de Maíz", "Papas fritas, totopos con queso y chile, chicharrones de harina", "Activo"},
                    {"SUB-08", "CAT-04", "Cacahuates, Semillas y Palomitas", "Cacahuates japoneses, enchilados, pepitas y palomitas microondas", "Activo"},
                    {"SUB-09", "CAT-05", "Pan Empacado y Pastelitos", "Pan blanco, integral, medias noches, donas y pastelitos dulces", "Activo"},
                    {"SUB-10", "CAT-05", "Galletas Dulces y Saladas", "Galletas marías, emperador, sándwich, chokis y saladas", "Activo"},
                    {"SUB-11", "CAT-06", "Atún, Sardinas y Pescados", "Atún en agua y aceite, ensaladas de atún y sardinas en tomate", "Activo"},
                    {"SUB-12", "CAT-06", "Chiles, Verduras y Frijoles Enlatados", "Chiles jalapeños, chipotles, elotes, chícharos y frijoles refritos", "Activo"},
                    {"SUB-13", "CAT-07", "Jamón, Salchicha y Tocino", "Jamón de pavo y pierna, salchichas viena y tocino ahumado", "Activo"},
                    {"SUB-14", "CAT-07", "Chorizo, Mortadela y Especialidades", "Chorizo ranchero, longaniza, mortadela, salami y queso de puerco", "Activo"},
                    {"SUB-15", "CAT-08", "Frutas de Temporada", "Plátano, manzana, naranja, limón, aguacate y frutas frescas", "Activo"},
                    {"SUB-16", "CAT-08", "Verduras, Hortalizas y Hierbas", "Tomate, cebolla, papa, chile serrano, zanahoria y lechuga", "Activo"},
                    {"SUB-17", "CAT-09", "Chocolates y Barras", "Barras de chocolate con leche, amargo, avellana y confitados", "Activo"},
                    {"SUB-18", "CAT-09", "Caramelos, Gomitas y Mazapanes", "Mazapanes, gomitas enchiladas, paletas, chicles y dulces de tamarindo", "Activo"},
                    {"SUB-19", "CAT-10", "Café Soluble, de Grano y Té", "Café soluble clásico, descafeinado, café molido, sustituto de crema y tés", "Activo"},
                    {"SUB-20", "CAT-10", "Cereales, Avena y Miel", "Cereales de maíz, trigo y arroz inflado, avena, miel y mermeladas", "Activo"},
                    {"SUB-21", "CAT-11", "Salsas Picantes, Cátsup y Mayonesa", "Salsas botaneras, caseras, cátsup, mayonesa y mostaza", "Activo"},
                    {"SUB-22", "CAT-11", "Especias, Consomés y Aderezos", "Caldo de pollo, vinagre, salsa inglesa, soya, pimienta y canela", "Activo"},
                    {"SUB-23", "CAT-12", "Detergentes y Suavizantes", "Detergentes en polvo, líquidos, jabón de barra para ropa y suavizantes", "Activo"},
                    {"SUB-24", "CAT-12", "Cloro, Multiusos y Lavatrastes", "Blanqueador de cloro, limpiadores de piso, desengrasantes y lavatrastes", "Activo"},
                    {"SUB-25", "CAT-13", "Papel Higiénico y Servilletas", "Papel higiénico de 4 y 12 rollos, servilletas, pañuelos y toallas de cocina", "Activo"},
                    {"SUB-26", "CAT-13", "Bolsas, Aluminio y Desechables", "Bolsas para basura, papel aluminio, plástico adherente y desechables", "Activo"},
                    {"SUB-27", "CAT-14", "Shampoo, Jabón y Desodorante", "Shampoo capilar, acondicionador, jabones de tocador y desodorantes", "Activo"},
                    {"SUB-28", "CAT-14", "Cuidado Bucal, Rasurado y Cremas", "Pasta dental, cepillos, enjuague bucal, rastrillos y cremas corporales", "Activo"},
                    {"SUB-29", "CAT-15", "Pañales y Toallitas Húmedas", "Pañales desechables por etapas, toallitas húmedas, talco y shampoo bebé", "Activo"},
                    {"SUB-30", "CAT-15", "Fórmulas Infantiles y Papillas", "Fórmulas de crecimiento, cereales infantiles, papillas y jugos bebé", "Activo"},
                    {"SUB-31", "CAT-16", "Alimento para Perro", "Croquetas para perro adulto y cachorro, sobres húmedos y premios", "Activo"},
                    {"SUB-32", "CAT-16", "Alimento y Arena para Gato", "Croquetas para gato, sobres de pescado/pollo y arena aglutinante", "Activo"},
                    {"SUB-33", "CAT-17", "Helados y Paletas", "Botes de helado familiar, conos, sándwiches y paletas heladas", "Activo"},
                    {"SUB-34", "CAT-17", "Alimentos Congelados y Hielo", "Bolsa de hielo, verduras congeladas, papas francesas, nuggets y pizzas", "Activo"},
                    {"SUB-35", "CAT-18", "Analgésicos y Antigripales OTC", "Medicamentos de libre venta en mostrador para dolor y resfriado", "Activo"},
                    {"SUB-36", "CAT-18", "Sueros Orales, Curación y Antiácidos", "Electrolitos orales, antiácidos efervescentes, alcohol, algodón y curitas", "Activo"},
                    {"SUB-37", "CAT-19", "Pilas, Focos y Encendedores", "Baterías alcalinas AA/AAA, focos ahorradores LED, cerillos y encendedores", "Activo"},
                    {"SUB-38", "CAT-19", "Veladoras, Escobas y Jarciería", "Veladoras de vaso, escobas, trapeadores, fibras, guantes y jergas", "Activo"},
                    {"SUB-39", "CAT-20", "Cerveza Cero y Sangrías", "Bebidas de malta 0.0% alcohol, sangrías preparadas y sidras sin alcohol", "Activo"},
                    {"SUB-40", "CAT-20", "Jarabes, Agua Mineral y Energizantes", "Agua mineralizada, clamato, mezcladores cítricos y bebidas energéticas", "Activo"}
                };
                for (String[] s : subcategoriasIniciales) {
                    bd.insertar("Subcategorias", "IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado", s);
                }
            }
        } catch (Exception e) {
            System.err.println("Error al inicializar BD local .accdb: " + e.getMessage());
        }
    }

    /**
     * Genera automáticamente un script SQL actualizado con los productos capturados por escáner
     * para poder sincronizarlos o respaldarlos fácilmente en SQL Server Management Studio.
     */
    public static void exportarRespaldoProductosSQL(ListCrud<Producto> listaProductos) {
        try (PrintWriter pw = new PrintWriter(new FileWriter("ProductosEscaneadosPOS.sql", StandardCharsets.UTF_8))) {
            pw.println("-- Respaldo SQL automático de productos registrados con lector de códigos de barras");
            pw.println("USE PuntoVentaPOS;");
            pw.println("GO");
            for (Producto p : listaProductos.obtenerTodos()) {
                pw.printf(
                    "IF NOT EXISTS (SELECT 1 FROM Productos WHERE CodigoProducto = '%s') "
                    + "INSERT INTO Productos (CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria, "
                    + "UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado) "
                    + "VALUES ('%s', '%s', '%s', '%s', '%s', '%s', '%s', %s, %s, %s, %s, %s, '%s', '%s');%n",
                    esc(p.getCodigoProducto()),
                    esc(p.getCodigoProducto()), esc(p.getCodigoBarras()), esc(p.getNombre()), esc(p.getDescripcion()),
                    esc(p.getIdCategoria()), esc(p.getIdSubcategoria()), esc(p.getUnidadMedida()),
                    p.getPrecioCompra(), p.getPrecioVenta(), p.getTasaImpuesto(),
                    p.getStockActual(), p.getStockMinimo(), esc(p.getRutaImagen()), esc(p.getEstado())
                );
            }
            pw.println("GO");
        } catch (Exception ignore) {
        }
    }

    private static String esc(String s) {
        return s == null ? "" : s.replace("'", "''");
    }

    public static File crearBackupLocal() throws Exception {
        File origen = new File(ARCHIVO_ACCDB);
        if (!origen.exists()) {
            throw new IllegalStateException("No se encontró la base de datos local: " + origen.getAbsolutePath());
        }
        File carpetaBackups = new File("backups");
        if (!carpetaBackups.exists() && !carpetaBackups.mkdirs()) {
            throw new IllegalStateException("No se pudo crear la carpeta de respaldos: " + carpetaBackups.getAbsolutePath());
        }
        String marcaTiempo = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMdd_HHmmss"));
        File destino = new File(carpetaBackups, "Backup_POS_" + marcaTiempo + ".accdb");
        Files.copy(origen.toPath(), destino.toPath(), StandardCopyOption.REPLACE_EXISTING);
        return destino;
    }
}
