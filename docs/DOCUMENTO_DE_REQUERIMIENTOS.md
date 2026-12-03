# Documento de Requerimientos (Actualizado)
## Sistema de Punto de Venta Inteligente (POS) — Minisúper y Abarrotes "El Progreso"

- **Institución:** Universidad Autónoma de Tamaulipas (UAT) — Facultad de Ingeniería Tampico
- **Integrantes del equipo:**
  - Chavira Maldonado Marcel Omar
  - Villanueva Ojeda Kevin Eduardo
  - Díaz Candelario José Misael
- **Proyecto Integrador Final:** Java 21 · JavaFX 21 · FXML · MVC · JDBC (SQL Server / Access `.accdb`) · JasperReports 6.21.3 · IA Híbrida · Rust (`eframe/egui` + ODBC)
- **Estándares de Referencia:** ISO/IEC/IEEE 29148:2018 e ISO/IEC 25010:2011
- **Últimas versiones en GitHub:**
  - Rama `main` (Java): commit `318d972`
  - Rama `rust` (Rust): commit `bbcb95d`

---

## Resumen de Actualizaciones Incorporadas desde GitHub

Este documento actualiza la versión base del *Documento de Requerimientos* integrando todas las mejoras recientes implementadas y confirmadas en el repositorio:

1. **Asistente de Configuración Inicial (`paneSetupInicial`)**: En la primera ejecución solicita nombre comercial de la tienda, fondo inicial de caja, **porcentaje opcional de comisión por pago con tarjeta (`0%` sin límite superior)**, cuenta del Administrador y cajeros iniciales con permisos granulares. Los datos persisten en `ConfiguracionPOS` y `UsuariosPOS`.
2. **Eliminación de IVA (0%) y Comisión Opcional por Tarjeta**: Se eliminó el IVA del 16% (`TasaImpuesto = 0.00`). La comisión configurada (`COMISION_TARJETA_PCT`) se aplica **únicamente** cuando el método de pago es `"Tarjeta"` (`$0.00` en `"Efectivo"` y `"Transferencia"`).
3. **Permisos Granulares Estilo Eleventa y Personalización Visual**:
   - Control de acceso con **11 permisos** en `UsuarioPOS` (incluyendo `PermBajaProductos` y `PermEditarFondoCaja`).
   - **5 paletas de colores** persistentes (`Eleventa Clásico`, `Verde Esmeralda`, `Modo Oscuro Pro`, `Retail Cálido`, `Índigo Ejecutivo`).
   - Vista principal limpia sin logotipo en el encabezado; `imagenes/logo_pos.png` reservado para los 13 reportes JasperReports PDF.
4. **Reorganización de `F7 Corte / Tablero` e Impresión de Tickets en Windows**:
   - Tablero reorganizado con KPIs del día, desglose por forma de pago, efectivo esperado en caja y accesos directos.
   - Impresión directa en Windows (`tickets/*.txt` + `Out-Printer`) para **Tickets de Venta (`F1`)**, **Comprobantes de Devolución (`F4`)** y **Cortes de Caja (`F7`)**, tanto en Java como en Rust.
5. **Cierre Seguro con Doble Confirmación y Respaldo Local**:
   - Al cerrar la aplicación se muestran dos confirmaciones secuenciales y se genera respaldo automático en `backups/Backup_POS_*.accdb` y `ProductosEscaneadosPOS.sql`.
6. **Imágenes de Catálogo y Logo JasperReports (`318d972`)**:
   - Generación de `imagenes/logo_pos.png` para los 13 `.jrxml` y tarjetas PNG (`PROD-0001.png` a `PROD-0015.png` + `sin_imagen.png`) enlazadas en `DatosPuntoVenta.accdb`.
7. **Diagramas UML Formales (`docs/uml/`, commit `a272e52`)**:
   - Incluidos los 4 diagramas (Casos de Uso, Clases, Actividades y Secuencia) en Mermaid y PlantUML (`.puml`).
8. **Migración Completa a Rust (Rama `rust`, hasta `bbcb95d`)**:
   - Aplicación nativa completa en Rust (`eframe / egui 0.31` + `egui_extras`), conectada directamente a **Microsoft Access (`DatosPuntoVenta.accdb`)** vía ODBC (`odbc-api 11`), con tour guiado (`src/tour.rs`), impresión de tickets, 5 paletas de colores y binario compilado (`SistemaPuntoVentaPOS.exe`).

---

## Actualización al Capítulo 3 — Requisitos Funcionales Nuevos / Ajustados

| ID | Módulo | Especificación Actualizada | Prioridad |
| :--- | :--- | :--- | :---: |
| **RF-01B** | Configuración Inicial | En la primera ejecución, el sistema debe solicitar nombre del negocio, fondo inicial, comisión opcional de tarjeta (`>= 0%`), Administrador y cajeros iniciales, sin sobrescribirlos en ejecuciones posteriores. | Alta |
| **RF-03B** | Cobro, Sin IVA e Impresión | El sistema opera sin IVA (`0%`) y aplica `COMISION_TARJETA_PCT` exclusivamente en pagos con `"Tarjeta"`. Permite imprimir tickets (`F1`), comprobantes (`F4`) y cortes (`F7`) en la impresora predeterminada de Windows. | Alta |
| **RF-09B** | Seguridad de Cierre y Backup | Al cerrar el sistema, debe solicitar doble confirmación y generar automáticamente un respaldo local `.accdb` en `backups/` y `.sql` de productos. | Alta |

---

## Actualización al Capítulo 4 — Diagramas UML

Los 4 diagramas UML oficiales del proyecto se encuentran versionados en [docs/uml/README.md](uml/README.md) y en archivos `.puml`:
- **4.1 Casos de Uso:** `docs/uml/01_Casos_de_Uso.puml`
- **4.2 Clases (MVC + POO):** `docs/uml/02_Diagrama_de_Clases.puml`
- **4.3 Actividades (Cobro en Caja):** `docs/uml/03_Diagrama_de_Actividades.puml`
- **4.4 Secuencia (Cobro y JasperReports):** `docs/uml/04_Diagrama_de_Secuencia.puml`

---

## Actualización al Capítulo 5 — Análisis UX por Pantalla y Pruebas con Usuarios

### 5.3 Matriz de Análisis UX por Pantalla
| Pantalla | Objetivo y Usuario | Flujo, Controles y Colores | Retroalimentación y Mejoras |
| :--- | :--- | :--- | :--- |
| **Setup Inicial / Login** | Configurar negocio por única vez y autenticar turno (Admin / Cajero). | Tarjeta centrada sobre fondo corporativo; selector rápido de usuario, campo de PIN y Enter directo. | Mensajes inline de validación; mejora aplicada: ocultar cinta `F1–F8` antes de iniciar sesión. |
| **F1 · Ventas (Caja)** | Cobrar rápido con escáner y atajos `F9–F12` (Cajero / Admin). | Escáner superior azul claro, tabla central de ticket, LCD oscuro de totales (`#0f172a` / `#4ade80`) y botones de billete (`$50–$500`). | Cambio en tiempo real, badge de artículos, sugerencia IA verde y botón `🖨 Imprimir Ticket`. |
| **F2 · Productos** | Alta/edición con escáner USB y gestión de 20 categorías / 40 subcategorías. | Pestañas separadas; formulario izquierdo + tabla filtrable derecha de 10 columnas. | Vista previa de ficha PNG y autocompletado OpenFoodFacts; permiso granular para baja lógica. |
| **F3 · Inventario** | Control de existencias, entradas/salidas/ajustes y alertas (Admin / Cajero). | Barra superior de movimiento + tabla de existencias + bitácora inferior. | Semáforo visual (rojo bajo stock / verde óptimo) para detección inmediata. |
| **F4 · Devoluciones** | Reembolsos parciales o totales con reintegro de stock. | Búsqueda por folio, tabla de renglones disponibles e historial derecho. | Bloqueo de devolución mayor a lo comprado + botón `🖨 Imprimir` comprobante. |
| **F5 · Reportes** | Previsualizar y exportar 13 reportes JasperReports a PDF. | Filtros de fecha/categoría, visor con paginación y zoom `+/-`. | Inclusión de `imagenes/logo_pos.png`, fecha/hora y exportación directa a PDF. |
| **F6 · Asistente IA** | Apoyo analítico y consulta empresarial híbrida. | Botones de un clic (Reabastecimiento, Demanda, Resumen) + chat inferior. | Respuesta instantánea offline con respaldo opcional Gemini API. |
| **F7 · Corte / Tablero** | Supervisar ventas del día y cuadrar efectivo en caja. | 4 KPIs superiores + balance `2x4` + tabla de tickets del día + resumen imprimible. | Edición de fondo inicial protegida por permiso + botón `🖨 Imprimir Corte`. |
| **F8 · Cajeros / Tema** | Administrar usuarios, 11 permisos, comisión de tarjeta y 5 paletas. | Pestaña de usuarios/permisos y pestaña de negocio/paletas con vista previa de color. | Cambio instantáneo de paleta en toda la interfaz y persistencia en BD. |

### 5.4 Evidencia de Pruebas de Usabilidad (3 Usuarios)
- **Usuario 1 (Propietario / Administrador):** Validó asistente inicial, configuración de comisión de tarjeta (`0%` y `3.5%`), permisos restringidos para cajero secundario y exportación PDF con logotipo. *Mejora detectada:* agregar confirmación doble al cerrar para evitar cierres accidentales.
- **Usuario 2 (Cajero Principal):** Realizó simulación de venta completa con escáner, `F9` descuento, pago rápido `$200` y `F12` cobro + impresión de ticket. *Mejora detectada:* foco automático en el campo de escáner al entrar a `F1`.
- **Usuario 3 (Encargado de Inventario):** Probó alta de producto con código EAN, ajuste de stock en `F3` y verificación de alertas de bajo stock. *Mejora detectada:* semáforo de colores en existencias y botón rápido de nuevo escaneo.

---

## Actualización al Capítulo 8 — Evidencia de Conversión Completa a Rust (Rama `rust`)

A diferencia de la prueba de concepto inicial en consola, la rama **`rust`** del repositorio contiene la **aplicación de escritorio completa en Rust** con paridad funcional y visual respecto a JavaFX:

| Capa / Componente | Java 21 (Rama `main`) | Rust (Rama `rust` — `bbcb95d`) |
| :--- | :--- | :--- |
| **Interfaz Gráfica** | JavaFX 21 + `Vista.fxml` + `estilos.css` | `eframe 0.31` + `egui 0.31` + `egui_extras 0.31` (`src/ui_kit.rs`, `src/app.rs`, `src/panels.rs`, `src/panels_extra.rs`) |
| **Base de Datos** | JDBC (`Conexion_Access` / `Conexion_SQL`) | `odbc-api 11` conectado a `DatosPuntoVenta.accdb` vía `Microsoft Access Driver (*.mdb, *.accdb)` (`src/db.rs`) |
| **Seguridad y Hashing** | `MessageDigest` SHA-256 (`UsuarioPOS`) | Crate `sha2 0.10` + `hex 0.4` (`src/models.rs`) |
| **Servicios e Impresión** | `ServicioCodigoBarras`, `ServicioInteligenciaArtificial`, `Out-Printer` | `ureq` + `serde_json` + motor IA local + `imprimir_ticket_windows` (`src/services.rs`) |
| **Pruebas y Distribución** | Compilación Maven / `EjecutarPOS.bat` | `cargo test` (`3 passed; 0 failed`) y ejecutable nativo `SistemaPuntoVentaPOS.exe` |
