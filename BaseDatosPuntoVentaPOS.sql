-- =================================================================================================
-- PROYECTO INTEGRADOR FINAL - SISTEMA DE PUNTO DE VENTA INTELIGENTE (POS)
-- Negocio Real: Minisúper y Abarrotes "El Progreso"
-- Base de Datos SQL Relacional: PuntoVentaPOS
-- Motor compatible: Microsoft SQL Server (SQLEXPRESS / Developer / Standard)
-- Nota: Incluye las 20 Categorías y 40 Subcategorías precargadas.
--       Las tablas Productos, MovimientosInventario, Ventas y Devoluciones inician vacías (0 registros)
--       para registrar los productos directamente con el lector de códigos de barras desde el POS.
-- =================================================================================================

IF DB_ID('PuntoVentaPOS') IS NOT NULL
BEGIN
    ALTER DATABASE PuntoVentaPOS SET SINGLE_USER WITH ROLLBACK IMMEDIATE;
    DROP DATABASE PuntoVentaPOS;
END;
GO

CREATE DATABASE PuntoVentaPOS COLLATE Modern_Spanish_CI_AS;
GO

USE PuntoVentaPOS;
GO

-- =================================================================================================
-- 1. CREACIÓN DE TABLAS RELACIONALES
-- =================================================================================================

CREATE TABLE Categorias (
    IdCategoria      VARCHAR(15)   NOT NULL PRIMARY KEY,
    NombreCategoria  VARCHAR(80)   NOT NULL,
    Descripcion      VARCHAR(200)  NOT NULL,
    Pasillo          VARCHAR(30)   NOT NULL,
    Estado           VARCHAR(15)   NOT NULL DEFAULT 'Activo'
);
GO

CREATE TABLE Subcategorias (
    IdSubcategoria      VARCHAR(15)   NOT NULL PRIMARY KEY,
    IdCategoria         VARCHAR(15)   NOT NULL,
    NombreSubcategoria  VARCHAR(80)   NOT NULL,
    Descripcion         VARCHAR(200)  NOT NULL,
    Estado              VARCHAR(15)   NOT NULL DEFAULT 'Activo',
    CONSTRAINT FK_Subcategorias_Categorias FOREIGN KEY (IdCategoria)
        REFERENCES Categorias(IdCategoria)
);
GO

CREATE TABLE Productos (
    CodigoProducto   VARCHAR(20)    NOT NULL PRIMARY KEY,
    CodigoBarras     VARCHAR(30)    NOT NULL UNIQUE,
    Nombre           VARCHAR(120)   NOT NULL,
    Descripcion      VARCHAR(220)   NOT NULL,
    IdCategoria      VARCHAR(15)    NOT NULL,
    IdSubcategoria   VARCHAR(15)    NOT NULL,
    UnidadMedida     VARCHAR(25)    NOT NULL,
    PrecioCompra     DECIMAL(10,2)  NOT NULL,
    PrecioVenta      DECIMAL(10,2)  NOT NULL,
    TasaImpuesto     DECIMAL(5,2)   NOT NULL DEFAULT 16.00,
    StockActual      INT            NOT NULL DEFAULT 0,
    StockMinimo      INT            NOT NULL DEFAULT 5,
    RutaImagen       VARCHAR(200)   NOT NULL,
    Estado           VARCHAR(15)    NOT NULL DEFAULT 'Activo',
    CONSTRAINT FK_Productos_Categorias FOREIGN KEY (IdCategoria)
        REFERENCES Categorias(IdCategoria),
    CONSTRAINT FK_Productos_Subcategorias FOREIGN KEY (IdSubcategoria)
        REFERENCES Subcategorias(IdSubcategoria)
);
GO

CREATE TABLE MovimientosInventario (
    IdMovimiento     VARCHAR(25)    NOT NULL PRIMARY KEY,
    CodigoProducto   VARCHAR(20)    NOT NULL,
    TipoMovimiento   VARCHAR(20)    NOT NULL,
    Cantidad         INT            NOT NULL,
    StockAnterior    INT            NOT NULL,
    StockNuevo       INT            NOT NULL,
    Motivo           VARCHAR(200)   NOT NULL,
    Fecha            VARCHAR(10)    NOT NULL,
    Hora             VARCHAR(8)     NOT NULL,
    Responsable      VARCHAR(80)    NOT NULL,
    CONSTRAINT FK_Movimientos_Productos FOREIGN KEY (CodigoProducto)
        REFERENCES Productos(CodigoProducto)
);
GO

CREATE TABLE Ventas (
    FolioVenta       VARCHAR(25)    NOT NULL PRIMARY KEY,
    Fecha            VARCHAR(10)    NOT NULL,
    Hora             VARCHAR(8)     NOT NULL,
    Cajero           VARCHAR(80)    NOT NULL,
    Cliente          VARCHAR(100)   NOT NULL,
    MetodoPago       VARCHAR(30)    NOT NULL,
    Subtotal         DECIMAL(10,2)  NOT NULL,
    Descuento        DECIMAL(10,2)  NOT NULL,
    Impuestos        DECIMAL(10,2)  NOT NULL,
    Total            DECIMAL(10,2)  NOT NULL,
    PagoRecibido     DECIMAL(10,2)  NOT NULL,
    Cambio           DECIMAL(10,2)  NOT NULL,
    Estado           VARCHAR(25)    NOT NULL DEFAULT 'Completada'
);
GO

CREATE TABLE DetalleVentas (
    IdDetalleVenta    VARCHAR(30)    NOT NULL PRIMARY KEY,
    FolioVenta        VARCHAR(25)    NOT NULL,
    CodigoProducto    VARCHAR(20)    NOT NULL,
    NombreProducto    VARCHAR(120)   NOT NULL,
    Cantidad          INT            NOT NULL,
    PrecioUnitario    DECIMAL(10,2)  NOT NULL,
    DescuentoLinea    DECIMAL(10,2)  NOT NULL,
    ImpuestoLinea     DECIMAL(10,2)  NOT NULL,
    ImporteLinea      DECIMAL(10,2)  NOT NULL,
    CantidadDevuelta  INT            NOT NULL DEFAULT 0,
    CONSTRAINT FK_DetalleVentas_Ventas FOREIGN KEY (FolioVenta)
        REFERENCES Ventas(FolioVenta),
    CONSTRAINT FK_DetalleVentas_Productos FOREIGN KEY (CodigoProducto)
        REFERENCES Productos(CodigoProducto)
);
GO

CREATE TABLE Devoluciones (
    FolioDevolucion   VARCHAR(25)    NOT NULL PRIMARY KEY,
    FolioVenta        VARCHAR(25)    NOT NULL,
    Fecha             VARCHAR(10)    NOT NULL,
    Hora              VARCHAR(8)     NOT NULL,
    TipoDevolucion    VARCHAR(20)    NOT NULL,
    Motivo            VARCHAR(200)   NOT NULL,
    TotalReembolsado  DECIMAL(10,2)  NOT NULL,
    AutorizadoPor     VARCHAR(80)    NOT NULL,
    Estado            VARCHAR(20)    NOT NULL DEFAULT 'Aplicada',
    CONSTRAINT FK_Devoluciones_Ventas FOREIGN KEY (FolioVenta)
        REFERENCES Ventas(FolioVenta)
);
GO

CREATE TABLE DetalleDevoluciones (
    IdDetalleDevolucion  VARCHAR(30)    NOT NULL PRIMARY KEY,
    FolioDevolucion      VARCHAR(25)    NOT NULL,
    CodigoProducto       VARCHAR(20)    NOT NULL,
    NombreProducto       VARCHAR(120)   NOT NULL,
    CantidadDevuelta     INT            NOT NULL,
    PrecioUnitario       DECIMAL(10,2)  NOT NULL,
    MontoReembolsado     DECIMAL(10,2)  NOT NULL,
    CONSTRAINT FK_DetalleDev_Devoluciones FOREIGN KEY (FolioDevolucion)
        REFERENCES Devoluciones(FolioDevolucion),
    CONSTRAINT FK_DetalleDev_Productos FOREIGN KEY (CodigoProducto)
        REFERENCES Productos(CodigoProducto)
);
GO

CREATE TABLE UsuariosPOS (
    IdUsuario        VARCHAR(15)    NOT NULL PRIMARY KEY,
    Usuario          VARCHAR(40)    NOT NULL UNIQUE,
    NombreCompleto   VARCHAR(100)   NOT NULL,
    ClaveHash        VARCHAR(100)   NOT NULL,
    Rol              VARCHAR(25)    NOT NULL,
    PermVentas       VARCHAR(5)     NOT NULL DEFAULT '1',
    PermDescuento    VARCHAR(5)     NOT NULL DEFAULT '0',
    PermProductos    VARCHAR(5)     NOT NULL DEFAULT '0',
    PermInventario   VARCHAR(5)     NOT NULL DEFAULT '0',
    PermDevoluciones VARCHAR(5)     NOT NULL DEFAULT '0',
    PermReportes     VARCHAR(5)     NOT NULL DEFAULT '0',
    PermIA           VARCHAR(5)     NOT NULL DEFAULT '1',
    PermCorte        VARCHAR(5)     NOT NULL DEFAULT '0',
    PermAdmin        VARCHAR(5)     NOT NULL DEFAULT '0',
    PermBajaProductos   VARCHAR(5)  NOT NULL DEFAULT '0',
    PermEditarFondoCaja VARCHAR(5)  NOT NULL DEFAULT '0',
    Estado           VARCHAR(15)    NOT NULL DEFAULT 'Activo'
);
GO

CREATE TABLE ConfiguracionPOS (
    Clave            VARCHAR(60)    NOT NULL PRIMARY KEY,
    Valor            VARCHAR(200)   NOT NULL
);
GO

CREATE INDEX IX_Productos_Categoria ON Productos(IdCategoria, IdSubcategoria);
CREATE INDEX IX_Productos_CodigoBarras ON Productos(CodigoBarras);
CREATE INDEX IX_Productos_EstadoStock ON Productos(Estado, StockActual, StockMinimo);
CREATE INDEX IX_Ventas_Fecha ON Ventas(Fecha);
CREATE INDEX IX_Devoluciones_Fecha ON Devoluciones(Fecha);
GO

-- =================================================================================================
-- 2. INSERCIÓN DE LAS 20 CATEGORÍAS OFICIALES
-- =================================================================================================
INSERT INTO Categorias (IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado) VALUES
('CAT-01', 'Abarrotes y Despensa Básica', 'Granos, semillas, aceites, pastas, harinas y azúcar de consumo diario', 'Pasillo 1', 'Activo'),
('CAT-02', 'Lácteos y Derivados', 'Leches enteras, deslactosadas, evaporadas, quesos, cremas y yogures', 'Refrigerador 1', 'Activo'),
('CAT-03', 'Bebidas y Refrescos', 'Refrescos carbonatados, aguas purificadas, jugos, néctares e isotónicos', 'Refrigerador 2', 'Activo'),
('CAT-04', 'Botanas y Frituras', 'Papas fritas, frituras de maíz, cacahuates, semillas y palomitas', 'Pasillo 2', 'Activo'),
('CAT-05', 'Panadería y Galletas', 'Pan de caja, bollería empacada, pastelitos y galletas dulces o saladas', 'Pasillo 3', 'Activo'),
('CAT-06', 'Enlatados y Conservas', 'Atún, sardinas, chiles en escabeche, elotes, verduras y frijoles en lata', 'Pasillo 4', 'Activo'),
('CAT-07', 'Salchichonería y Carnes Frías', 'Jamón, salchicha, tocino, chorizo, mortadela y embutidos refrigerados', 'Refrigerador 3', 'Activo'),
('CAT-08', 'Frutas y Verduras Frescas', 'Frutas de temporada, verduras, hortalizas y hierbas frescas por kilo o pieza', 'Área Frescos', 'Activo'),
('CAT-09', 'Dulcería y Chocolates', 'Chocolates en barra, bombones, caramelos, gomitas, paletas y dulces típicos', 'Mostrador 1', 'Activo'),
('CAT-10', 'Café, Té y Desayuno', 'Café soluble y tostado, tés, cereales de caja, avena, miel y mermeladas', 'Pasillo 5', 'Activo'),
('CAT-11', 'Salsas, Condimentos y Especias', 'Salsas picantes, cátsup, mayonesa, mostaza, vinagres, consomés y especias', 'Pasillo 6', 'Activo'),
('CAT-12', 'Limpieza del Hogar', 'Detergentes en polvo y líquidos, suavizantes, cloro, multiusos y lavatrastes', 'Pasillo 7', 'Activo'),
('CAT-13', 'Papel e Higiene Doméstica', 'Papel higiénico, servilletas, toallas de cocina, aluminio y desechables', 'Pasillo 8', 'Activo'),
('CAT-14', 'Higiene y Cuidado Personal', 'Shampoo, jabón de tocador, desodorantes, pasta dental, rastrillos y cremas', 'Pasillo 9', 'Activo'),
('CAT-15', 'Bebés y Maternidad', 'Pañales desechables, toallitas húmedas, fórmulas infantiles y papillas', 'Pasillo 10', 'Activo'),
('CAT-16', 'Mascotas', 'Alimento seco y sobres húmedos para perro y gato, premios y arena sanitaria', 'Pasillo 11', 'Activo'),
('CAT-17', 'Congelados y Hielo', 'Helados, paletas congeladas, vegetales congelados, pizzas y bolsas de hielo', 'Congelador 1', 'Activo'),
('CAT-18', 'Farmacia de Mostrador OTC', 'Analgésicos de venta libre, antigripales, sueros orales y material de curación', 'Mostrador 2', 'Activo'),
('CAT-19', 'Hogar, Veladoras y Ferretería', 'Pilas alcalinas, focos LED, encendedores, veladoras, escobas y jarciería', 'Pasillo 12', 'Activo'),
('CAT-20', 'Bebidas sin Alcohol y Mezcladores', 'Cervezas sin alcohol, sangrías, agua mineral, tónicas, jarabes y energizantes', 'Refrigerador 4', 'Activo');
GO

-- =================================================================================================
-- 3. INSERCIÓN DE LAS 40 SUBCATEGORÍAS (2 POR CADA CATEGORÍA)
-- =================================================================================================
INSERT INTO Subcategorias (IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado) VALUES
('SUB-01', 'CAT-01', 'Granos, Arroz y Frijol', 'Arroz, frijol, lenteja, garbanzo, maíz palomero y azúcar', 'Activo'),
('SUB-02', 'CAT-01', 'Aceites, Pastas y Harinas', 'Aceites comestibles, pastas para sopa y harinas de trigo y maíz', 'Activo'),
('SUB-03', 'CAT-02', 'Leche Líquida y Evaporada', 'Leche entera, deslactosada, light, saborizada y evaporada', 'Activo'),
('SUB-04', 'CAT-02', 'Quesos, Crema y Yogur', 'Quesos frescos, manchego, crema ácida, mantequilla y yogur', 'Activo'),
('SUB-05', 'CAT-03', 'Refrescos Carbonatados', 'Refrescos de cola y sabores en lata, vidrio y PET', 'Activo'),
('SUB-06', 'CAT-03', 'Aguas, Jugos e Isotónicos', 'Agua natural, jugos de fruta, tés helados y bebidas deportivas', 'Activo'),
('SUB-07', 'CAT-04', 'Papas y Frituras de Maíz', 'Papas fritas, totopos con queso y chile, chicharrones de harina', 'Activo'),
('SUB-08', 'CAT-04', 'Cacahuates, Semillas y Palomitas', 'Cacahuates japoneses, enchilados, pepitas y palomitas microondas', 'Activo'),
('SUB-09', 'CAT-05', 'Pan Empacado y Pastelitos', 'Pan blanco, integral, medias noches, donas y pastelitos dulces', 'Activo'),
('SUB-10', 'CAT-05', 'Galletas Dulces y Saladas', 'Galletas marías, emperador, sándwich, chokis y saladas', 'Activo'),
('SUB-11', 'CAT-06', 'Atún, Sardinas y Pescados', 'Atún en agua y aceite, ensaladas de atún y sardinas en tomate', 'Activo'),
('SUB-12', 'CAT-06', 'Chiles, Verduras y Frijoles Enlatados', 'Chiles jalapeños, chipotles, elotes, chícharos y frijoles refritos', 'Activo'),
('SUB-13', 'CAT-07', 'Jamón, Salchicha y Tocino', 'Jamón de pavo y pierna, salchichas viena y tocino ahumado', 'Activo'),
('SUB-14', 'CAT-07', 'Chorizo, Mortadela y Especialidades', 'Chorizo ranchero, longaniza, mortadela, salami y queso de puerco', 'Activo'),
('SUB-15', 'CAT-08', 'Frutas de Temporada', 'Plátano, manzana, naranja, limón, aguacate y frutas frescas', 'Activo'),
('SUB-16', 'CAT-08', 'Verduras, Hortalizas y Hierbas', 'Tomate, cebolla, papa, chile serrano, zanahoria y lechuga', 'Activo'),
('SUB-17', 'CAT-09', 'Chocolates y Barras', 'Barras de chocolate con leche, amargo, avellana y confitados', 'Activo'),
('SUB-18', 'CAT-09', 'Caramelos, Gomitas y Mazapanes', 'Mazapanes, gomitas enchiladas, paletas, chicles y dulces de tamarindo', 'Activo'),
('SUB-19', 'CAT-10', 'Café Soluble, de Grano y Té', 'Café soluble clásico, descafeinado, café molido, sustituto de crema y tés', 'Activo'),
('SUB-20', 'CAT-10', 'Cereales, Avena y Miel', 'Cereales de maíz, trigo y arroz inflado, avena, miel y mermeladas', 'Activo'),
('SUB-21', 'CAT-11', 'Salsas Picantes, Cátsup y Mayonesa', 'Salsas botaneras, caseras, cátsup, mayonesa y mostaza', 'Activo'),
('SUB-22', 'CAT-11', 'Especias, Consomés y Aderezos', 'Caldo de pollo, vinagre, salsa inglesa, soya, pimienta y canela', 'Activo'),
('SUB-23', 'CAT-12', 'Detergentes y Suavizantes', 'Detergentes en polvo, líquidos, jabón de barra para ropa y suavizantes', 'Activo'),
('SUB-24', 'CAT-12', 'Cloro, Multiusos y Lavatrastes', 'Blanqueador de cloro, limpiadores de piso, desengrasantes y lavatrastes', 'Activo'),
('SUB-25', 'CAT-13', 'Papel Higiénico y Servilletas', 'Papel higiénico de 4 y 12 rollos, servilletas, pañuelos y toallas de cocina', 'Activo'),
('SUB-26', 'CAT-13', 'Bolsas, Aluminio y Desechables', 'Bolsas para basura, papel aluminio, plástico adherente y desechables', 'Activo'),
('SUB-27', 'CAT-14', 'Shampoo, Jabón y Desodorante', 'Shampoo capilar, acondicionador, jabones de tocador y desodorantes', 'Activo'),
('SUB-28', 'CAT-14', 'Cuidado Bucal, Rasurado y Cremas', 'Pasta dental, cepillos, enjuague bucal, rastrillos y cremas corporales', 'Activo'),
('SUB-29', 'CAT-15', 'Pañales y Toallitas Húmedas', 'Pañales desechables por etapas, toallitas húmedas, talco y shampoo bebé', 'Activo'),
('SUB-30', 'CAT-15', 'Fórmulas Infantiles y Papillas', 'Fórmulas de crecimiento, cereales infantiles, papillas y jugos bebé', 'Activo'),
('SUB-31', 'CAT-16', 'Alimento para Perro', 'Croquetas para perro adulto y cachorro, sobres húmedos y premios', 'Activo'),
('SUB-32', 'CAT-16', 'Alimento y Arena para Gato', 'Croquetas para gato, sobres de pescado/pollo y arena aglutinante', 'Activo'),
('SUB-33', 'CAT-17', 'Helados y Paletas', 'Botes de helado familiar, conos, sándwiches y paletas heladas', 'Activo'),
('SUB-34', 'CAT-17', 'Alimentos Congelados y Hielo', 'Bolsa de hielo, verduras congeladas, papas francesas, nuggets y pizzas', 'Activo'),
('SUB-35', 'CAT-18', 'Analgésicos y Antigripales OTC', 'Medicamentos de libre venta en mostrador para dolor y resfriado', 'Activo'),
('SUB-36', 'CAT-18', 'Sueros Orales, Curación y Antiácidos', 'Electrolitos orales, antiácidos efervescentes, alcohol, algodón y curitas', 'Activo'),
('SUB-37', 'CAT-19', 'Pilas, Focos y Encendedores', 'Baterías alcalinas AA/AAA, focos ahorradores LED, cerillos y encendedores', 'Activo'),
('SUB-38', 'CAT-19', 'Veladoras, Escobas y Jarciería', 'Veladoras de vaso, escobas, trapeadores, fibras, guantes y jergas', 'Activo'),
('SUB-39', 'CAT-20', 'Cerveza Cero y Sangrías', 'Bebidas de malta 0.0% alcohol, sangrías preparadas y sidras sin alcohol', 'Activo'),
('SUB-40', 'CAT-20', 'Jarabes, Agua Mineral y Energizantes', 'Agua mineralizada, clamato, mezcladores cítricos y bebidas energéticas', 'Activo');
GO

-- =================================================================================================
-- 4. VISTAS BASE (MISMO PATRÓN QUE LOS PROYECTOS DE REFERENCIA)
-- =================================================================================================

CREATE VIEW ConsultaCategorias AS
SELECT IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado
FROM Categorias;
GO

CREATE VIEW ConsultaSubcategorias AS
SELECT s.IdSubcategoria, s.IdCategoria, c.NombreCategoria, s.NombreSubcategoria, s.Descripcion, s.Estado
FROM Subcategorias s
INNER JOIN Categorias c ON s.IdCategoria = c.IdCategoria;
GO

CREATE VIEW ConsultaProductos AS
SELECT
    p.CodigoProducto,
    p.CodigoBarras,
    p.Nombre,
    p.Descripcion,
    p.IdCategoria,
    c.NombreCategoria,
    p.IdSubcategoria,
    s.NombreSubcategoria,
    p.UnidadMedida,
    p.PrecioCompra,
    p.PrecioVenta,
    p.TasaImpuesto,
    p.StockActual,
    p.StockMinimo,
    CAST(p.StockActual * p.PrecioVenta AS DECIMAL(12,2)) AS ValorInventarioVenta,
    p.RutaImagen,
    p.Estado
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
INNER JOIN Subcategorias s ON p.IdSubcategoria = s.IdSubcategoria;
GO

CREATE VIEW ConsultaMovimientos AS
SELECT
    m.IdMovimiento,
    m.CodigoProducto,
    p.Nombre AS NombreProducto,
    c.NombreCategoria,
    m.TipoMovimiento,
    m.Cantidad,
    m.StockAnterior,
    m.StockNuevo,
    m.Motivo,
    m.Fecha,
    m.Hora,
    m.Responsable
FROM MovimientosInventario m
INNER JOIN Productos p ON m.CodigoProducto = p.CodigoProducto
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria;
GO

CREATE VIEW ConsultaVentas AS
SELECT FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado
FROM Ventas;
GO

CREATE VIEW ConsultaDetalleVentas AS
SELECT IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta
FROM DetalleVentas;
GO

CREATE VIEW ConsultaDevoluciones AS
SELECT FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado
FROM Devoluciones;
GO

CREATE VIEW ConsultaDetalleDevoluciones AS
SELECT IdDetalleDevolucion, FolioDevolucion, CodigoProducto, NombreProducto, CantidadDevuelta, PrecioUnitario, MontoReembolsado
FROM DetalleDevoluciones;
GO

-- =================================================================================================
-- 5. VISTAS ANALÍTICAS Y DE SOPORTE PARA LOS 13 REPORTES DE JASPERREPORTS (COMPATIBLES CON 0 FILAS)
-- =================================================================================================

CREATE VIEW VistaInventarioGeneral AS
SELECT
    p.CodigoProducto,
    p.CodigoBarras,
    p.Nombre,
    c.IdCategoria,
    c.NombreCategoria,
    s.IdSubcategoria,
    s.NombreSubcategoria,
    p.UnidadMedida,
    p.PrecioCompra,
    p.PrecioVenta,
    p.StockActual,
    p.StockMinimo,
    CAST(p.StockActual * p.PrecioCompra AS DECIMAL(12,2)) AS CostoInventario,
    CAST(p.StockActual * p.PrecioVenta AS DECIMAL(12,2)) AS ValorVentaInventario,
    p.Estado
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
INNER JOIN Subcategorias s ON p.IdSubcategoria = s.IdSubcategoria;
GO

CREATE VIEW VistaInventarioPorCategoria AS
SELECT
    c.IdCategoria,
    c.NombreCategoria,
    c.Pasillo,
    COUNT(p.CodigoProducto) AS TotalProductos,
    COALESCE(SUM(p.StockActual), 0) AS UnidadesTotales,
    COALESCE(SUM(CASE WHEN p.StockActual <= p.StockMinimo AND p.Estado = 'Activo' THEN 1 ELSE 0 END), 0) AS ProductosBajoStock,
    CAST(COALESCE(SUM(p.StockActual * p.PrecioCompra), 0.00) AS DECIMAL(12,2)) AS CostoTotalCategoria,
    CAST(COALESCE(SUM(p.StockActual * p.PrecioVenta), 0.00) AS DECIMAL(12,2)) AS ValorVentaCategoria
FROM Categorias c
LEFT JOIN Productos p ON c.IdCategoria = p.IdCategoria
GROUP BY c.IdCategoria, c.NombreCategoria, c.Pasillo;
GO

CREATE VIEW VistaInventarioPorSubcategoria AS
SELECT
    c.NombreCategoria,
    s.IdSubcategoria,
    s.NombreSubcategoria,
    COUNT(p.CodigoProducto) AS TotalProductos,
    COALESCE(SUM(p.StockActual), 0) AS UnidadesTotales,
    CAST(COALESCE(SUM(p.StockActual * p.PrecioCompra), 0.00) AS DECIMAL(12,2)) AS CostoSubcategoria,
    CAST(COALESCE(SUM(p.StockActual * p.PrecioVenta), 0.00) AS DECIMAL(12,2)) AS ValorVentaSubcategoria
FROM Subcategorias s
INNER JOIN Categorias c ON s.IdCategoria = c.IdCategoria
LEFT JOIN Productos p ON s.IdSubcategoria = p.IdSubcategoria
GROUP BY c.NombreCategoria, s.IdSubcategoria, s.NombreSubcategoria;
GO

CREATE VIEW VistaProductosBajoStock AS
SELECT
    p.CodigoProducto,
    p.CodigoBarras,
    p.Nombre,
    c.NombreCategoria,
    s.NombreSubcategoria,
    p.StockActual,
    p.StockMinimo,
    (p.StockMinimo - p.StockActual) AS DeficitActual,
    (p.StockMinimo * 2 - p.StockActual) AS CantidadSugeridaCompra,
    p.PrecioCompra,
    CAST((p.StockMinimo * 2 - p.StockActual) * p.PrecioCompra AS DECIMAL(12,2)) AS CostoReposicionEstimado
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
INNER JOIN Subcategorias s ON p.IdSubcategoria = s.IdSubcategoria
WHERE p.Estado = 'Activo' AND p.StockActual <= p.StockMinimo;
GO

CREATE VIEW VistaVentasDiarias AS
SELECT
    v.Fecha,
    COUNT(v.FolioVenta) AS NumeroTickets,
    CAST(COALESCE(SUM(v.Subtotal), 0.00) AS DECIMAL(12,2)) AS SubtotalDia,
    CAST(COALESCE(SUM(v.Descuento), 0.00) AS DECIMAL(12,2)) AS DescuentoDia,
    CAST(COALESCE(SUM(v.Impuestos), 0.00) AS DECIMAL(12,2)) AS ImpuestosDia,
    CAST(COALESCE(SUM(v.Total), 0.00) AS DECIMAL(12,2)) AS TotalVendidoDia
FROM Ventas v
GROUP BY v.Fecha;
GO

CREATE VIEW VistaVentasPorCategoria AS
SELECT
    c.IdCategoria,
    c.NombreCategoria,
    COUNT(DISTINCT dv.FolioVenta) AS TicketsConCategoria,
    COALESCE(SUM(dv.Cantidad), 0) AS UnidadesVendidas,
    CAST(COALESCE(SUM(dv.Cantidad * dv.PrecioUnitario - dv.DescuentoLinea), 0.00) AS DECIMAL(12,2)) AS SubtotalNeto,
    CAST(COALESCE(SUM(dv.ImpuestoLinea), 0.00) AS DECIMAL(12,2)) AS ImpuestosGenerados,
    CAST(COALESCE(SUM(dv.ImporteLinea), 0.00) AS DECIMAL(12,2)) AS IngresoTotalCategoria
FROM Categorias c
LEFT JOIN Productos p ON c.IdCategoria = p.IdCategoria
LEFT JOIN DetalleVentas dv ON p.CodigoProducto = dv.CodigoProducto
GROUP BY c.IdCategoria, c.NombreCategoria;
GO

CREATE VIEW VistaProductosMasVendidos AS
SELECT
    p.CodigoProducto,
    p.CodigoBarras,
    p.Nombre,
    c.NombreCategoria,
    s.NombreSubcategoria,
    COALESCE(SUM(dv.Cantidad), 0) AS TotalUnidadesVendidas,
    COALESCE(SUM(dv.CantidadDevuelta), 0) AS UnidadesDevueltas,
    CAST(COALESCE(SUM(dv.ImporteLinea), 0.00) AS DECIMAL(12,2)) AS IngresoBrutoGenerado,
    p.StockActual
FROM DetalleVentas dv
INNER JOIN Productos p ON dv.CodigoProducto = p.CodigoProducto
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
INNER JOIN Subcategorias s ON p.IdSubcategoria = s.IdSubcategoria
GROUP BY p.CodigoProducto, p.CodigoBarras, p.Nombre, c.NombreCategoria, s.NombreSubcategoria, p.StockActual;
GO

CREATE VIEW VistaProductosDevueltos AS
SELECT
    p.CodigoProducto,
    p.Nombre AS NombreProducto,
    c.NombreCategoria,
    COUNT(dd.IdDetalleDevolucion) AS EventosDevolucion,
    COALESCE(SUM(dd.CantidadDevuelta), 0) AS TotalUnidadesDevueltas,
    CAST(COALESCE(SUM(dd.MontoReembolsado), 0.00) AS DECIMAL(12,2)) AS MontoTotalReembolsado
FROM DetalleDevoluciones dd
INNER JOIN Productos p ON dd.CodigoProducto = p.CodigoProducto
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
GROUP BY p.CodigoProducto, p.Nombre, c.NombreCategoria;
GO

CREATE VIEW VistaIngresosNetos AS
SELECT
    v.Fecha,
    COUNT(v.FolioVenta) AS TotalTickets,
    CAST(COALESCE(SUM(v.Subtotal), 0.00) AS DECIMAL(12,2)) AS SubtotalVentas,
    CAST(COALESCE(SUM(v.Descuento), 0.00) AS DECIMAL(12,2)) AS DescuentosOtorgados,
    CAST(COALESCE(SUM(v.Impuestos), 0.00) AS DECIMAL(12,2)) AS ImpuestosRecaudados,
    CAST(COALESCE(SUM(v.Total), 0.00) AS DECIMAL(12,2)) AS IngresoBruto,
    CAST(COALESCE((SELECT SUM(d.TotalReembolsado) FROM Devoluciones d WHERE d.Fecha = v.Fecha), 0.00) AS DECIMAL(12,2)) AS TotalDevoluciones,
    CAST(COALESCE(SUM(v.Total), 0.00) - COALESCE((SELECT SUM(d.TotalReembolsado) FROM Devoluciones d WHERE d.Fecha = v.Fecha), 0.00) AS DECIMAL(12,2)) AS IngresoNetoReal
FROM Ventas v
GROUP BY v.Fecha;
GO

CREATE VIEW VistaComparativoMensual AS
SELECT
    SUBSTRING(v.Fecha, 1, 7) AS MesAnio,
    COUNT(v.FolioVenta) AS CantidadVentas,
    CAST(COALESCE(AVG(v.Total), 0.00) AS DECIMAL(12,2)) AS TicketPromedio,
    CAST(COALESCE(SUM(v.Subtotal), 0.00) AS DECIMAL(12,2)) AS SubtotalMensual,
    CAST(COALESCE(SUM(v.Descuento), 0.00) AS DECIMAL(12,2)) AS DescuentosMensuales,
    CAST(COALESCE(SUM(v.Impuestos), 0.00) AS DECIMAL(12,2)) AS ImpuestosMensuales,
    CAST(COALESCE(SUM(v.Total), 0.00) AS DECIMAL(12,2)) AS IngresoBrutoMensual,
    CAST(COALESCE((SELECT SUM(d.TotalReembolsado) FROM Devoluciones d WHERE SUBSTRING(d.Fecha, 1, 7) = SUBSTRING(v.Fecha, 1, 7)), 0.00) AS DECIMAL(12,2)) AS DevolucionesMensuales,
    CAST(COALESCE(SUM(v.Total), 0.00) - COALESCE((SELECT SUM(d.TotalReembolsado) FROM Devoluciones d WHERE SUBSTRING(d.Fecha, 1, 7) = SUBSTRING(v.Fecha, 1, 7)), 0.00) AS DECIMAL(12,2)) AS IngresoNetoMensual
FROM Ventas v
GROUP BY SUBSTRING(v.Fecha, 1, 7);
GO

CREATE VIEW VistaEstadisticasGenerales AS
SELECT
    (SELECT COUNT(*) FROM Categorias WHERE Estado = 'Activo') AS CategoriasActivas,
    (SELECT COUNT(*) FROM Subcategorias WHERE Estado = 'Activo') AS SubcategoriasActivas,
    (SELECT COUNT(*) FROM Productos WHERE Estado = 'Activo') AS ProductosActivos,
    (SELECT COUNT(*) FROM Productos WHERE Estado = 'Inactivo') AS ProductosBajaLogica,
    (SELECT COUNT(*) FROM Productos WHERE Estado = 'Activo' AND StockActual <= StockMinimo) AS AlertasBajoStock,
    (SELECT CAST(COALESCE(SUM(StockActual * PrecioCompra), 0.00) AS DECIMAL(14,2)) FROM Productos WHERE Estado = 'Activo') AS ValorInventarioCosto,
    (SELECT CAST(COALESCE(SUM(StockActual * PrecioVenta), 0.00) AS DECIMAL(14,2)) FROM Productos WHERE Estado = 'Activo') AS ValorInventarioPrecioVenta,
    (SELECT COUNT(*) FROM Ventas) AS TotalTicketsEmitidos,
    (SELECT CAST(COALESCE(AVG(Total), 0.00) AS DECIMAL(12,2)) FROM Ventas) AS TicketPromedioGeneral,
    (SELECT CAST(COALESCE(SUM(Total), 0.00) AS DECIMAL(14,2)) FROM Ventas) AS VentasBrutasAcumuladas,
    (SELECT COUNT(*) FROM Devoluciones) AS TotalDevolucionesAplicadas,
    (SELECT CAST(COALESCE(SUM(TotalReembolsado), 0.00) AS DECIMAL(14,2)) FROM Devoluciones) AS MontoTotalDevuelto,
    (SELECT CAST(COALESCE(SUM(Total), 0.00) - COALESCE((SELECT SUM(TotalReembolsado) FROM Devoluciones), 0.00) AS DECIMAL(14,2)) FROM Ventas) AS IngresosNetosAcumulados;
GO
