# Sistema Punto de Venta POS — Versión Rust (`eframe / egui` + `Microsoft Access .accdb`)

Reescritura completa del Punto de Venta estilo **eleventa** en **Rust** puro con interfaz gráfica nativa (`eframe`/`egui`) y base de datos **Microsoft Access (`DatosPuntoVenta.accdb`)** vía ODBC (`odbc-api`).

> La versión original en JavaFX se mantiene intacta en la rama `main`.

## Características Principales

- **Asistente de Primera Ejecución (`Setup`)**: Solicita nombre de la tienda, fondo inicial en caja, **comisión opcional por pago con tarjeta (%)** (desde `0` hasta cualquier porcentaje), cuenta del Administrador y cajeros iniciales con permisos granulares. Los datos persisten en `DatosPuntoVenta.accdb` y no se sobrescriben al reiniciar.
- **Inicio de Turno (`Login`)**: Selector de cajeros/administrador con verificación SHA-256.
- **Cinta de Módulos (`F1` – `F8`)**:
  - `F1 Ventas`: Escáner de código de barras, catálogo rápido, carrito, descuentos, pagos (`Efectivo`, `Tarjeta`, `Transferencia`), **sin IVA (0%)**, **comisión aplicada únicamente en Tarjeta**, cálculo de cambio y ticket oficial.
  - `F2 Productos`: Alta/edición, consulta EAN en OpenFoodFacts, cascada de 20 categorías / 40 subcategorías y baja lógica protegida por permiso.
  - `F3 Inventario`: Control de existencias, alertas de stock bajo y registro de movimientos.
  - `F4 Devoluciones`: Búsqueda por folio de venta, devolución parcial/total y reposición automática de stock.
  - `F5 Reportes`: Vista previa de Ventas, Inventario, Devoluciones y Resumen Ejecutivo + exportación a HTML imprimible.
  - `F6 IA`: Motor local de análisis de demanda, plan de reabastecimiento y consultas libres.
  - `F7 Corte / Tablero`: KPIs del día, desglose por método de pago, efectivo esperado en caja y edición de fondo inicial protegida por permiso.
  - `F8 Admin`: Nombre del negocio, comisión por tarjeta (%), **5 paletas de colores** (`Eleventa Azul`, `Esmeralda`, `Grafito Oscuro`, `Terracota`, `Índigo`) y gestión de usuarios/permisos.
- **Cierre Seguro**: Doble confirmación al cerrar la ventana + respaldo automático local en `backups/Backup_POS_*.accdb` y `ProductosEscaneadosPOS.sql`.

## Compilación y Ejecución (Windows)

Ejecuta directamente `SistemaPuntoVentaPOS.exe` o `EjecutarPOS_Rust.bat` (no requiere tener Rust instalado).

Para compilar desde el código fuente:

```bash
cargo +stable-x86_64-pc-windows-gnu build --release
cargo +stable-x86_64-pc-windows-gnu test
```
