-- =================================================================================================
-- PROYECTO INTEGRADOR FINAL - CATÁLOGO COMPLETO DE CONSULTAS SQL DEL SISTEMA POS
-- Negocio Real: Minisúper y Abarrotes "El Progreso"
-- Base de Datos: PuntoVentaPOS
-- Este archivo contiene todas las consultas operativas, de validación y las 13 consultas oficiales
-- empleadas por los reportes de JasperReports y el módulo de Inteligencia Artificial.
-- =================================================================================================

USE PuntoVentaPOS;
GO

-- =================================================================================================
-- SECCIÓN 1: VALIDACIÓN DE REQUISITOS MÍNIMOS DEL CATÁLOGO (400 PRODUCTOS, 20 CATEGORÍAS, IMÁGENES)
-- =================================================================================================

-- 1.1 Verificación de conteos obligatorios de la rúbrica
SELECT
    (SELECT COUNT(*) FROM Categorias) AS TotalCategorias,
    (SELECT COUNT(*) FROM Subcategorias) AS TotalSubcategorias,
    (SELECT MIN(Conteo) FROM (SELECT COUNT(*) AS Conteo FROM Subcategorias GROUP BY IdCategoria) t) AS MinSubcategoriasPorCategoria,
    (SELECT COUNT(*) FROM Productos) AS TotalProductos,
    (SELECT COUNT(*) FROM Productos WHERE RutaImagen IS NOT NULL AND RutaImagen <> '') AS ProductosConImagen;
GO

-- 1.2 Búsqueda multicriterio de productos activos (por código, EAN-13, nombre o categoría)
DECLARE @TextoBusqueda VARCHAR(80) = 'Leche';
SELECT
    CodigoProducto, CodigoBarras, Nombre, NombreCategoria, NombreSubcategoria,
    UnidadMedida, PrecioVenta, StockActual, StockMinimo, RutaImagen, Estado
FROM ConsultaProductos
WHERE Estado = 'Activo'
  AND (CodigoProducto LIKE '%' + @TextoBusqueda + '%'
    OR CodigoBarras LIKE '%' + @TextoBusqueda + '%'
    OR Nombre LIKE '%' + @TextoBusqueda + '%'
    OR NombreCategoria LIKE '%' + @TextoBusqueda + '%')
ORDER BY Nombre;
GO

-- 1.3 Consulta de productos dados de Baja Lógica (Estado = 'Inactivo')
SELECT CodigoProducto, CodigoBarras, Nombre, NombreCategoria, PrecioVenta, StockActual, Estado
FROM ConsultaProductos
WHERE Estado = 'Inactivo'
ORDER BY CodigoProducto;
GO

-- =================================================================================================
-- SECCIÓN 2: GESTIÓN DE INVENTARIO (ENTRADAS, SALIDAS, AJUSTES Y ALERTAS DE STOCK BAJO)
-- =================================================================================================

-- 2.1 Historial de movimientos por tipo (Entrada, Salida, Ajuste)
SELECT
    IdMovimiento, Fecha, Hora, CodigoProducto, NombreProducto,
    TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Responsable
FROM ConsultaMovimientos
ORDER BY Fecha DESC, Hora DESC;
GO

-- 2.2 Resumen de unidades movidas por tipo de movimiento
SELECT
    TipoMovimiento,
    COUNT(*) AS NumeroOperaciones,
    SUM(Cantidad) AS TotalUnidadesMovidas
FROM MovimientosInventario
GROUP BY TipoMovimiento;
GO

-- =================================================================================================
-- SECCIÓN 3: GESTIÓN DE VENTAS Y EMISIÓN DE TICKET DE COMPRA
-- =================================================================================================

-- 3.1 Consulta de cabecera y renglones para impresión de Ticket de Venta
DECLARE @FolioTicket VARCHAR(25) = 'VTA-2026-0080';

SELECT
    v.FolioVenta, v.Fecha, v.Hora, v.Cajero, v.Cliente, v.MetodoPago,
    dv.CodigoProducto, dv.NombreProducto, dv.Cantidad, dv.PrecioUnitario,
    dv.DescuentoLinea, dv.ImpuestoLinea, dv.ImporteLinea,
    v.Subtotal, v.Descuento, v.Impuestos, v.Total, v.PagoRecibido, v.Cambio
FROM Ventas v
INNER JOIN DetalleVentas dv ON v.FolioVenta = dv.FolioVenta
WHERE v.FolioVenta = @FolioTicket;
GO

-- 3.2 Corte de caja agrupado por Método de Pago (Efectivo, Tarjeta, Transferencia)
SELECT
    MetodoPago,
    COUNT(*) AS NumeroTransacciones,
    SUM(Subtotal) AS SubtotalAcumulado,
    SUM(Descuento) AS DescuentoAcumulado,
    SUM(Impuestos) AS ImpuestosAcumulados,
    SUM(Total) AS TotalCobrado
FROM Ventas
GROUP BY MetodoPago
ORDER BY TotalCobrado DESC;
GO

-- =================================================================================================
-- SECCIÓN 4: GESTIÓN DE DEVOLUCIONES (TOTALES Y PARCIALES) Y SALDO DISPONIBLE PARA DEVOLVER
-- =================================================================================================

-- 4.1 Consulta de renglones de una venta con unidades aún disponibles para devolución parcial/total
DECLARE @FolioConsultaDev VARCHAR(25) = 'VTA-2026-0006';

SELECT
    dv.IdDetalleVenta,
    dv.FolioVenta,
    dv.CodigoProducto,
    dv.NombreProducto,
    dv.Cantidad AS CantidadComprada,
    dv.CantidadDevuelta,
    (dv.Cantidad - dv.CantidadDevuelta) AS CantidadDisponibleDevolver,
    dv.PrecioUnitario,
    dv.ImporteLinea
FROM DetalleVentas dv
WHERE dv.FolioVenta = @FolioConsultaDev;
GO

-- =================================================================================================
-- SECCIÓN 5: LAS 13 CONSULTAS OFICIALES DE REPORTES (JASPERREPORTS)
-- =================================================================================================

-- [REPORTE 1 - INVENTARIO] Inventario General
SELECT
    CodigoProducto, CodigoBarras, Nombre, NombreCategoria, NombreSubcategoria,
    UnidadMedida, PrecioCompra, PrecioVenta, StockActual, StockMinimo,
    CostoInventario, ValorVentaInventario, Estado
FROM VistaInventarioGeneral
WHERE Estado = 'Activo'
ORDER BY IdCategoria, CodigoProducto;
GO

-- [REPORTE 2 - INVENTARIO] Inventario por Categoría (con filtro opcional de categoría)
DECLARE @IdCategoriaFiltro VARCHAR(15) = 'TODAS';

SELECT
    c.IdCategoria, c.NombreCategoria, p.CodigoProducto, p.Nombre,
    p.UnidadMedida, p.PrecioCompra, p.PrecioVenta, p.StockActual,
    CAST(p.StockActual * p.PrecioVenta AS DECIMAL(12,2)) AS ValorLinea
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
WHERE p.Estado = 'Activo'
  AND (@IdCategoriaFiltro = 'TODAS' OR c.IdCategoria = @IdCategoriaFiltro)
ORDER BY c.IdCategoria, p.Nombre;
GO

-- [REPORTE 3 - INVENTARIO] Inventario por Subcategoría (con filtro opcional de subcategoría)
DECLARE @IdSubcategoriaFiltro VARCHAR(15) = 'TODAS';

SELECT
    c.NombreCategoria, s.IdSubcategoria, s.NombreSubcategoria,
    p.CodigoProducto, p.Nombre, p.PrecioVenta, p.StockActual, p.StockMinimo,
    CAST(p.StockActual * p.PrecioVenta AS DECIMAL(12,2)) AS ValorLinea
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
INNER JOIN Subcategorias s ON p.IdSubcategoria = s.IdSubcategoria
WHERE p.Estado = 'Activo'
  AND (@IdSubcategoriaFiltro = 'TODAS' OR s.IdSubcategoria = @IdSubcategoriaFiltro)
ORDER BY c.IdCategoria, s.IdSubcategoria, p.Nombre;
GO

-- [REPORTE 4 - INVENTARIO] Productos con Bajo Stock (Existencias <= Stock Mínimo)
SELECT
    CodigoProducto, CodigoBarras, Nombre, NombreCategoria, NombreSubcategoria,
    StockActual, StockMinimo, DeficitActual, CantidadSugeridaCompra,
    PrecioCompra, CostoReposicionEstimado
FROM VistaProductosBajoStock
ORDER BY DeficitActual DESC, NombreCategoria;
GO

-- [REPORTE 5 - VENTAS] Ventas Diarias (para una fecha específica)
DECLARE @FechaDia VARCHAR(10) = '2026-11-26';

SELECT
    FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago,
    Subtotal, Descuento, Impuestos, Total, Estado
FROM Ventas
WHERE Fecha = @FechaDia
ORDER BY Hora ASC;
GO

-- [REPORTE 6 - VENTAS] Ventas por Periodo (rango de fechas)
DECLARE @FechaInicioVentas VARCHAR(10) = '2026-11-01';
DECLARE @FechaFinVentas    VARCHAR(10) = '2026-11-30';

SELECT
    FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago,
    Subtotal, Descuento, Impuestos, Total, Estado
FROM Ventas
WHERE Fecha BETWEEN @FechaInicioVentas AND @FechaFinVentas
ORDER BY Fecha DESC, Hora DESC;
GO

-- [REPORTE 7 - VENTAS] Ventas por Categoría (en un periodo)
DECLARE @InicioCat VARCHAR(10) = '2026-08-01';
DECLARE @FinCat    VARCHAR(10) = '2026-11-30';

SELECT
    c.IdCategoria,
    c.NombreCategoria,
    COUNT(DISTINCT v.FolioVenta) AS NumeroTickets,
    SUM(dv.Cantidad) AS UnidadesVendidas,
    CAST(SUM(dv.Cantidad * dv.PrecioUnitario - dv.DescuentoLinea) AS DECIMAL(12,2)) AS SubtotalCategoria,
    CAST(SUM(dv.ImpuestoLinea) AS DECIMAL(12,2)) AS ImpuestosCategoria,
    CAST(SUM(dv.ImporteLinea) AS DECIMAL(12,2)) AS TotalCategoria
FROM DetalleVentas dv
INNER JOIN Ventas v ON dv.FolioVenta = v.FolioVenta
INNER JOIN Productos p ON dv.CodigoProducto = p.CodigoProducto
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
WHERE v.Fecha BETWEEN @InicioCat AND @FinCat
GROUP BY c.IdCategoria, c.NombreCategoria
ORDER BY TotalCategoria DESC;
GO

-- [REPORTE 8 - VENTAS] Productos Más Vendidos (Top 25 por unidades e ingresos)
SELECT TOP 25
    CodigoProducto, CodigoBarras, Nombre, NombreCategoria,
    TotalUnidadesVendidas, UnidadesDevueltas, IngresoBrutoGenerado, StockActual
FROM VistaProductosMasVendidos
ORDER BY TotalUnidadesVendidas DESC, IngresoBrutoGenerado DESC;
GO

-- [REPORTE 9 - DEVOLUCIONES] Devoluciones por Periodo
DECLARE @InicioDev VARCHAR(10) = '2026-08-01';
DECLARE @FinDev    VARCHAR(10) = '2026-11-30';

SELECT
    FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion,
    Motivo, TotalReembolsado, AutorizadoPor, Estado
FROM Devoluciones
WHERE Fecha BETWEEN @InicioDev AND @FinDev
ORDER BY Fecha DESC, FolioDevolucion DESC;
GO

-- [REPORTE 10 - DEVOLUCIONES] Productos Devueltos
SELECT
    CodigoProducto, NombreProducto, NombreCategoria,
    EventosDevolucion, TotalUnidadesDevueltas, MontoTotalReembolsado
FROM VistaProductosDevueltos
ORDER BY TotalUnidadesDevueltas DESC, MontoTotalReembolsado DESC;
GO

-- [REPORTE 11 - RESUMEN EJECUTIVO] Ingresos por Periodo (Brutos vs Devoluciones vs Netos)
DECLARE @InicioIng VARCHAR(10) = '2026-10-01';
DECLARE @FinIng    VARCHAR(10) = '2026-11-30';

SELECT
    Fecha, TotalTickets, SubtotalVentas, DescuentosOtorgados,
    ImpuestosRecaudados, IngresoBruto, TotalDevoluciones, IngresoNetoReal
FROM VistaIngresosNetos
WHERE Fecha BETWEEN @InicioIng AND @FinIng
ORDER BY Fecha DESC;
GO

-- [REPORTE 12 - RESUMEN EJECUTIVO] Comparativo Mensual de Desempeño Comercial
SELECT
    MesAnio, CantidadVentas, TicketPromedio, SubtotalMensual,
    DescuentosMensuales, ImpuestosMensuales, IngresoBrutoMensual,
    DevolucionesMensuales, IngresoNetoMensual
FROM VistaComparativoMensual
ORDER BY MesAnio ASC;
GO

-- [REPORTE 13 - RESUMEN EJECUTIVO] Estadísticas Generales Consolidadas
SELECT * FROM VistaEstadisticasGenerales;
GO

-- =================================================================================================
-- SECCIÓN 6: CONSULTAS INTELIGENTES DE APOYO PARA EL MÓDULO DE IA
-- =================================================================================================

-- 6.1 IA - Reabastecimiento Sugerido y Predicción de Prioridad (cruza rotación en ventas + bajo stock)
SELECT
    p.CodigoProducto,
    p.Nombre,
    c.NombreCategoria,
    p.StockActual,
    p.StockMinimo,
    ISNULL(SUM(dv.Cantidad), 0) AS DemandaHistoricaUnidades,
    CASE
        WHEN (p.StockMinimo * 2 + ISNULL(SUM(dv.Cantidad), 0) - p.StockActual) > 0
        THEN (p.StockMinimo * 2 + ISNULL(SUM(dv.Cantidad), 0) - p.StockActual)
        ELSE p.StockMinimo
    END AS PedidoOptimoSugeridoIA,
    CAST((CASE
        WHEN (p.StockMinimo * 2 + ISNULL(SUM(dv.Cantidad), 0) - p.StockActual) > 0
        THEN (p.StockMinimo * 2 + ISNULL(SUM(dv.Cantidad), 0) - p.StockActual)
        ELSE p.StockMinimo
    END) * p.PrecioCompra AS DECIMAL(12,2)) AS InversionEstimada,
    CASE
        WHEN p.StockActual <= (p.StockMinimo / 2) THEN 'URGENTE (Riesgo Quiebre)'
        WHEN p.StockActual <= p.StockMinimo THEN 'PRIORITARIO (Bajo Mínimo)'
        ELSE 'PREVENTIVO (Alta Rotación)'
    END AS NivelPrioridadIA
FROM Productos p
INNER JOIN Categorias c ON p.IdCategoria = c.IdCategoria
LEFT JOIN DetalleVentas dv ON p.CodigoProducto = dv.CodigoProducto
WHERE p.Estado = 'Activo'
  AND (p.StockActual <= p.StockMinimo OR p.CodigoProducto IN (SELECT TOP 15 CodigoProducto FROM VistaProductosMasVendidos ORDER BY TotalUnidadesVendidas DESC))
GROUP BY p.CodigoProducto, p.Nombre, c.NombreCategoria, p.StockActual, p.StockMinimo, p.PrecioCompra
ORDER BY p.StockActual ASC, DemandaHistoricaUnidades DESC;
GO

-- 6.2 IA - Recomendación de Compra en Caja (Market Basket Analysis: pares comprados juntos)
DECLARE @ProductoEnCarrito VARCHAR(20) = 'PROD-0041'; -- Ej. Refresco Coca-Cola Original PET 600 ml

SELECT TOP 5
    dv2.CodigoProducto AS CodigoRecomendado,
    p2.Nombre AS ProductoRecomendado,
    c2.NombreCategoria,
    p2.PrecioVenta,
    p2.StockActual,
    COUNT(*) AS FrecuenciaCompraConjunta
FROM DetalleVentas dv1
INNER JOIN DetalleVentas dv2 ON dv1.FolioVenta = dv2.FolioVenta AND dv1.CodigoProducto <> dv2.CodigoProducto
INNER JOIN Productos p2 ON dv2.CodigoProducto = p2.CodigoProducto
INNER JOIN Categorias c2 ON p2.IdCategoria = c2.IdCategoria
WHERE dv1.CodigoProducto = @ProductoEnCarrito
  AND p2.Estado = 'Activo'
  AND p2.StockActual > 0
GROUP BY dv2.CodigoProducto, p2.Nombre, c2.NombreCategoria, p2.PrecioVenta, p2.StockActual
ORDER BY FrecuenciaCompraConjunta DESC, p2.Nombre ASC;
GO
