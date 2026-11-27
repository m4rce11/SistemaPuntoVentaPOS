# Sistema de Punto de Venta Inteligente (POS) — Minisúper y Abarrotes "El Progreso"

**Proyecto Integrador Final** desarrollado en **Java 21**, **JavaFX + FXML**, arquitectura **MVC**, **JDBC SQL**, **JasperReports (`.jrxml` + PDF)** e **Inteligencia Artificial Híbrida**, preparado para importación y ejecución directa en **Eclipse IDE**.

---

## Tecnologías y Arquitectura

- **Lenguaje:** Java 21 (`JavaSE-21`).
- **Interfaz Gráfica:** JavaFX 21 + FXML (`Vista.fxml`) + Hojas de Estilo CSS (`estilos.css`).
- **Arquitectura:** MVC estricto (`Modelo`, `Vista`, `Controlador`, `Librerias`).
- **Acceso a Datos Obligatorio:** Uso íntegro de las clases del curso (`ConexionBD`, `Conexion_SQL`, `Conexion_Access`, `BaseDatos`, `ListCrud<T>`).
- **Programación Orientada a Objetos y Clean Code:**
  - Interfaces: `IEntidadPersistente`, `IGeneradorReporte`, `IServicioIA`.
  - Clases Abstractas y Herencia:
    - `ConexionBD` ➔ `Conexion_SQL`, `Conexion_Access`
    - `EntidadCatalogo` ➔ `Categoria`, `Subcategoria`, `Producto`
    - `TransaccionComercial` ➔ `Venta`, `Devolucion`
    - `ReporteJasperBase` ➔ `ReporteInventario`, `ReporteVentas`, `ReporteDevoluciones`, `ReporteResumenEjecutivo`
- **Lector de Códigos de Barras (USB / HID):**
  - Alta rápida de productos escaneando códigos `EAN-13` / `UPC` con autocompletado opcional desde catálogo abierto y generación automática de ficha visual PNG para cada artículo.
  - Cobro ágil en Caja POS escaneando directamente al carrito.
- **13 Reportes Oficiales en JasperReports (`.jrxml`):**
  - **Inventario:** General, por Categoría, por Subcategoría y Productos con Bajo Stock.
  - **Ventas:** Ventas Diarias, por Periodo, por Categoría y Productos Más Vendidos.
  - **Devoluciones:** Devoluciones por Periodo y Productos Devueltos.
  - **Resumen Ejecutivo:** Ingresos Netos por Periodo, Comparativo Mensual y Estadísticas Generales.
- **Inteligencia Artificial Híbrida:**
  - Funciona **100% local sin internet** (Reabastecimiento sugerido, Predicción de demanda, Recomendación de compra cruzada en caja y Chat de consultas empresariales) + integración opcional con **Google Gemini API**.

---

## Cómo abrir y ejecutar en Eclipse IDE

1. En Eclipse IDE: **`File` ➔ `Import...` ➔ `Maven` ➔ `Existing Maven Projects`**.
2. Selecciona la carpeta `SistemaPuntoVentaPOS` y presiona **`Finish`**.
3. Para iniciar el sistema, haz clic derecho sobre `src/main/java/Principal/SistemaPuntoVentaPOS/Ejecutor.java` ➔ **`Run As` ➔ `Java Application`** (o ejecuta `EjecutarPOS.bat`).

## Scripts SQL Incluidos

- `BaseDatosPuntoVentaPOS.sql`: Creación completa de la base de datos relacional `PuntoVentaPOS`, 8 tablas con llaves primarias/foráneas, las **20 categorías** y **40 subcategorías** precargadas (tablas de productos/ventas en `0` listas para captura con lector de código de barras) y 19 vistas analíticas.
- `ConsultasPuntoVentaPOS.sql`: Catálogo completo de consultas operativas, validaciones, reportes JasperReports y consultas de soporte IA.
