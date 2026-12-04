# Manual de Usuario — Sistema de Punto de Venta Inteligente (POS)

**Organización objetivo:** Minisúper y Abarrotes *"El Progreso"* (configurable a cualquier tienda comercial)  
**Institución:** Universidad Autónoma de Tamaulipas (UAT) — Facultad de Ingeniería Tampico  
**Versión del Sistema:** `1.0.0` (Java 21 · JavaFX · MVC · SQL · JasperReports · IA Híbrida)

---

## 1. Instalación

El sistema incluye un **instalador ejecutivo autocontenido para Windows (`Instalador_SistemaPuntoVentaPOS_Setup.exe`)** que ya integra su propio entorno de ejecución de **Java 21**, todas las bibliotecas gráficas JavaFX, controladores JDBC y motor JasperReports. **No es necesario instalar Java, Maven ni ningún motor externo en la computadora destino.**

### 1.1 Requisitos mínimos del equipo
- **Sistema Operativo:** Windows 10 o Windows 11 (64 bits).
- **Memoria RAM:** 4 GB mínimo (8 GB recomendado).
- **Espacio libre en disco:** 350 MB para la aplicación, reportes y respaldos locales.
- **Periféricos opcionales:** Lector de códigos de barras USB/inalámbrico (HID con tecla `Enter`) e impresora predeterminada en Windows.

### 1.2 Instalación rápida en cualquier computadora (Recomendado)
1. Ejecute con doble clic **`Instalador_SistemaPuntoVentaPOS_Setup.exe`**. *(Si aparece el aviso de Windows SmartScreen, haga clic en **Más información** ➔ **Ejecutar de todas formas**).*
2. En el asistente en español presione **`Siguiente >`**.
3. Confirme la ruta sugerida (`C:\Users\<SuUsuario>\AppData\Local\SistemaPuntoVentaPOS`) y presione **`Instalar`**.
4. Deje marcada la casilla **"Iniciar Sistema Punto de Venta POS ahora"** y pulse **`Terminar`**.
5. Se crearán accesos directos en el **Escritorio** y en el **Menú Inicio** (incluyendo acceso directo al PDF del manual y al desinstalador).

### 1.3 Ejecución alternativa desde Eclipse IDE
1. En Eclipse IDE: `File` ➔ `Import...` ➔ `Maven` ➔ `Existing Maven Projects` ➔ seleccione `SistemaPuntoVentaPOS`.
2. Clic derecho en `src/main/java/Principal/SistemaPuntoVentaPOS/Ejecutor.java` ➔ `Run As` ➔ `Java Application` (o ejecute `EjecutarPOS.bat`).

---

## 2. Configuración

### 2.1 Asistente de Configuración Inicial (Primera ejecución)
La primera vez que abre el sistema en un equipo nuevo se muestra el **Asistente de Configuración Inicial** para definir el nombre comercial de la tienda, el fondo inicial de caja (`$`), la comisión opcional por pago con tarjeta (`%`, `0` = sin comisión), el usuario Administrador principal (`SHA-256`) y cajeros iniciales.

![Figura 2.1 — Asistente de Configuración Inicial](capturas/01_setup_inicial.png)

### 2.2 Inicio de Sesión (`Login`)
Seleccione su usuario activo, ingrese su contraseña/PIN y presione `Enter` o **`Iniciar Turno`**. Para relevar turno use **`Cambiar Cajero / Salir`**.

![Figura 2.2 — Pantalla de Inicio de Sesión](capturas/02_login.png)

### 2.3 Administración de Cajeros, Permisos y Paletas Visuales (`F8 · Cajeros / Tema`)
Desde **`F8`** el Administrador gestiona usuarios con **11 permisos individuales** (*Ventas, Aplicar Descuentos, Productos, Baja Lógica, Inventario, Devoluciones, Reportes, IA, Corte, Editar Fondo de Caja y Administración*), el porcentaje de comisión de tarjeta y **5 paletas de colores** (*Eleventa Clásico, Verde Esmeralda, Modo Oscuro Pro, Retail Cálido e Índigo Ejecutivo*).

![Figura 2.3 — Módulo F8 de Administración, Permisos y Paletas](capturas/03_admin_permisos_temas.png)

---

## 3. Conexión a Base de Datos

El sistema opera mediante las clases `ConexionBD`, `Conexion_SQL`, `Conexion_Access` y `BaseDatos`:
- **Modo Local Automático (`DatosPuntoVenta.accdb`):** Funciona al instante sin requerir servidor externo (`● BD Local Conectada`).
- **Modo Servidor SQL Server (`PuntoVentaPOS`):** Ejecute `BaseDatosPuntoVentaPOS.sql` en SSMS y habilite TCP/IP en el puerto `1433` (`● SQL Server Conectado`).
- **Cierre Seguro y Respaldos:** Al salir solicita doble confirmación y genera copias automáticas en `backups/Backup_POS_AAAAMMDD_HHMMSS.accdb` y `ProductosEscaneadosPOS.sql`.

---

## 4. Catálogo de Productos (`F2 · Productos`)

1. En **`F2 · Productos`**, escanee el código de barras en el campo azul **`🔫 Lector de Código de Barras`**; si es nuevo asigna `PROD-XXXX` y consulta *Open Food Facts* para autocompletar nombre, unidad y foto real.
2. Seleccione **Categoría** y **Subcategoría**, indique **Precio Compra**, **Precio Venta**, **Stock Inicial** y **Stock Mínimo**, elija foto personalizada o tarjeta PNG automática y pulse **`Guardar Nuevo`** (el cursor regresa solo al lector).
3. Administre modificaciones, **Baja Lógica / Reactivación** y las **20 Categorías / 40 Subcategorías** desde sus pestañas.

![Figura 4.1 — Módulo F2 Catálogo de Productos con Escáner USB](capturas/04_productos_escaner.png)

---

## 5. Inventario (`F3 · Inventario`)

1. Escanee o seleccione un producto en **`F3 · Inventario`**.
2. Registre **`Entrada`** (proveedor), **`Salida`** (merma) o **`Ajuste`** (conteo físico) indicando cantidad y motivo; todo queda auditado en la bitácora inferior.
3. Configure el **Stock Mínimo** y filtre con **`⚠ Solo Alertas de Bajo Stock`** para revisar artículos críticos.

![Figura 5.1 — Módulo F3 Control de Inventario y Semáforo de Bajo Stock](capturas/05_inventario_alertas.png)

---

## 6. Ventas y Corte de Caja (`F1 · Ventas` y `F7 · Corte`)

### 6.1 Cobro en Caja (`F1`)
1. Escanee artículos al carrito (o busque con `F10`), revise la **Sugerencia IA** en vivo, ajuste cantidades y aplique descuentos (`F9`).
2. Elija **`Efectivo`** (con botones rápidos `$50`–`$500` y cálculo de cambio), **`Tarjeta`** (aplica comisión si es `> 0%`) o **`Transferencia`**.
3. Pulse **`✔ COBRAR VENTA Y EMITIR TICKET`** (`F12`) e imprima con **`🖨 Imprimir Ticket`**.

![Figura 6.1 — Módulo F1 Punto de Venta y Carrito](capturas/06_ventas_caja.png)

### 6.2 Tablero y Corte de Turno (`F7`)
Supervise KPIs diarios, arqueo desglosado por forma de pago, efectivo esperado en cajón e imprima el comprobante con **`🖨 Imprimir Corte`**.

![Figura 6.2 — Módulo F7 Tablero Operativo y Corte de Caja](capturas/07_corte_tablero.png)

---

## 7. Devoluciones (`F4 · Devoluciones`)

Consulte cualquier ticket por folio (`VTA-...`), indique el motivo y procese una **Devolución Parcial** (por artículo/cantidad) o **Devolución Total**, reintegrando automáticamente el stock en inventario y emitiendo su comprobante imprimible.

![Figura 7.1 — Módulo F4 Gestión de Devoluciones](capturas/08_devoluciones.png)

---

## 8. Generación de Reportes e Inteligencia Artificial (`F5` y `F6`)

### 8.1 Los 13 Reportes JasperReports y Exportación PDF (`F5 · Reportes`)
Elija cualquiera de los **13 reportes `.jrxml`**, filtre fechas/categoría, presione **`📊 Generar Vista Previa`** (con zoom y paginación) y pulse **`📄 Exportar a PDF...`** para guardar el documento con logotipo en `reportes_pdf/`.

![Figura 8.1 — Módulo F5 Vista Previa JasperReports y Exportación PDF](capturas/09_reportes_jasper.png)

### 8.2 Asistente de Inteligencia Artificial Híbrido (`F6 · Asistente IA`)
Obtenga planes de **Reabastecimiento Sugerido**, **Análisis y Demanda**, **Resumen Ejecutivo** y respuestas en el **Chat Empresarial** (100% local sin internet + integración opcional con Google Gemini API).

![Figura 8.2 — Módulo F6 Asistente de Inteligencia Artificial](capturas/10_asistente_ia.png)

---

## 9. Solución de Errores Frecuentes

| Problema o Mensaje | Causa Probable | Solución Paso a Paso |
| :--- | :--- | :--- |
| **Windows SmartScreen bloquea el instalador** | Ejecutable académico sin firma comercial EV. | Clic en **Más información** ➔ **Ejecutar de todas formas**. |
| **El lector USB escribe números pero no busca solo** | Falta sufijo `Enter` o foco fuera del campo azul. | Clic en el recuadro de escáner; pulse `Enter` o active sufijo *CR/Enter* en su lector. |
| **No autocompleta el nombre al escanear un EAN nuevo** | Sin internet o código local fuera de Open Food Facts. | Escriba nombre/precios manualmente y pulse **Guardar Nuevo**. |
| **Aviso "Acceso Restringido"** | El cajero actual no tiene ese permiso activo. | Entre como **Administrador** a `F8`, habilite el permiso al cajero y guarde. |
| **Aviso "Stock insuficiente" en caja** | Existencia en sistema menor a las unidades a cobrar. | En `F3 · Inventario` aplique una **Entrada** o **Ajuste** con el stock real. |
| **"Imprimir Ticket" no saca papel** | Impresora apagada o no es predeterminada en Windows. | En *Configuración de Windows ➔ Impresoras* fíjela como **Predeterminada** (copia en `tickets/`). |
| **Reporte PDF aparece en `$0.00` o sin filas** | Sin operaciones en el rango de fechas filtrado. | Amplíe *Fecha Inicio / Fin*, elija categoría `TODAS` y regenere vista previa. |
| **Olvido de contraseña de un Cajero** | Credencial extraviada por el operador. | Como Administrador en `F8`, seleccione al cajero, escriba nueva clave y pulse **Modificar**. |
| **Restaurar datos desde un respaldo** | Recuperación ante error de captura o cambio de PC. | Cierre el POS, copie el archivo de `backups/Backup_POS_*.accdb` a la raíz como `DatosPuntoVenta.accdb`. |
