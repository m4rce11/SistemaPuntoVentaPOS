# Diagramas UML — Sistema de Punto de Venta Inteligente (POS)

Esta carpeta contiene los **4 diagramas UML** requeridos para el **Capítulo 4** del Documento de Requerimientos (en formato **Mermaid** renderizable directamente en GitHub y en archivos fuente **PlantUML** `.puml`).

---

## 1. Diagrama de Casos de Uso

```mermaid
flowchart LR
    Admin([Administrador / Dueño])
    Cajero([Cajero])
    API([OpenFoodFacts API])
    Imp([Impresora Windows])

    subgraph Sistema POS
        CU01["CU-01: Configuración Inicial (1ra vez)"]
        CU02["CU-02: Iniciar Sesión / Cambiar Cajero"]
        CU03["CU-03: Registrar Venta y Cobro en Caja"]
        CU04["CU-04: Descuentos y Comisión Tarjeta"]
        CU05["CU-05: Generar e Imprimir Ticket"]
        CU06["CU-06: Productos, Categorías y Subcategorías"]
        CU07["CU-07: Baja Lógica de Productos"]
        CU08["CU-08: Inventario (Entradas, Salidas, Ajustes)"]
        CU09["CU-09: Devoluciones (Parcial / Total)"]
        CU10["CU-10: Reportes JasperReports y PDF"]
        CU11["CU-11: Asistente IA"]
        CU12["CU-12: Corte de Caja y Tablero"]
        CU13["CU-13: Alterar Fondo de Caja"]
        CU14["CU-14: Cajeros, Permisos y Paletas"]
        CU15["CU-15: Respaldo Local al Cerrar"]
    end

    Admin --> CU01 & CU02 & CU03 & CU06 & CU07 & CU08 & CU09 & CU10 & CU11 & CU12 & CU13 & CU14 & CU15
    Cajero --> CU02 & CU03 & CU06 & CU08 & CU09 & CU10 & CU11 & CU12 & CU15
    CU03 -.->|include| CU04
    CU03 -.->|include| CU05
    CU06 -.->|extend| API
    CU05 --> Imp
```

---

## 2. Diagrama de Clases (MVC + POO)

```mermaid
classDiagram
    class IEntidadPersistente {
        <<interface>>
        +getIdentificador() String
        +getEstadoRegistro() String
        +aArregloSQL() String[]
    }

    class IGeneradorReporte {
        <<interface>>
        +getNombreReporte() String
        +getRutaJrxml() String
        +generarVistaPrevia() JasperPrint
        +exportarPdf() void
    }

    class IServicioIA {
        <<interface>>
        +generarReabastecimientoSugerido() String
        +generarAnalisisVentasYDemanda() String
        +generarResumenEjecutivoAutomatico() String
        +recomendarProductosParaCarrito() String
    }

    class ConexionBD {
        <<abstract>>
        #conexion Connection
        +conectar()* Connection
        +cerrarConexion() void
    }
    class Conexion_Access
    class Conexion_SQL
    ConexionBD <|-- Conexion_Access
    ConexionBD <|-- Conexion_SQL

    class EntidadCatalogo {
        <<abstract>>
        #id String
        #nombre String
        #estado String
        +estaActivo() boolean
    }
    class Producto {
        -codigoBarras String
        -precioCompra String
        -precioVenta String
        -stockActual String
        +tieneBajoStock() boolean
    }
    class Categoria
    class Subcategoria
    IEntidadPersistente <|.. EntidadCatalogo
    EntidadCatalogo <|-- Producto
    EntidadCatalogo <|-- Categoria
    EntidadCatalogo <|-- Subcategoria

    class TransaccionComercial {
        <<abstract>>
        #folio String
        #fecha String
        +calcularMontoTotal()* double
    }
    class Venta
    class Devolucion
    IEntidadPersistente <|.. TransaccionComercial
    TransaccionComercial <|-- Venta
    TransaccionComercial <|-- Devolucion

    class ReporteJasperBase {
        <<abstract>>
        #nombreReporte String
        #rutaJrxml String
    }
    class ReporteInventario
    class ReporteVentas
    class ReporteDevoluciones
    class ReporteResumenEjecutivo
    IGeneradorReporte <|.. ReporteJasperBase
    ReporteJasperBase <|-- ReporteInventario
    ReporteJasperBase <|-- ReporteVentas
    ReporteJasperBase <|-- ReporteDevoluciones
    ReporteJasperBase <|-- ReporteResumenEjecutivo

    class UsuarioPOS {
        -usuario String
        -rol String
        -permBajaProductos String
        -permEditarFondoCaja String
        +verificarClave() boolean
    }
    IEntidadPersistente <|.. UsuarioPOS

    class ServicioInteligenciaArtificial
    IServicioIA <|.. ServicioInteligenciaArtificial

    class ControladorPrincipal
    class Cvista
    class GestorBaseDatosPOS
    ControladorPrincipal --> Cvista
    ControladorPrincipal --> GestorBaseDatosPOS
    ControladorPrincipal --> IServicioIA
    ControladorPrincipal --> IGeneradorReporte
    GestorBaseDatosPOS --> ConexionBD
```

---

## 3. Diagrama de Actividades (Proceso de Venta en Caja)

```mermaid
flowchart TD
    A([Inicio]) --> B[Cajero inicia sesión]
    B --> C[Escanear código de barras o buscar producto]
    C --> D{¿Producto activo y con stock?}
    D -- No --> E[Mostrar alerta de stock o no encontrado] --> C
    D -- Sí --> F[Agregar al carrito y recalcular sin IVA]
    F --> G{¿Más productos?}
    G -- Sí --> C
    G -- No --> H[Seleccionar forma de pago]
    H --> I{¿Pago con Tarjeta?}
    I -- Sí --> J[Aplicar Comisión Tarjeta % configurada]
    I -- No --> K[Comisión Tarjeta = $0.00]
    J --> L[Calcular Total y Cambio]
    K --> L
    L --> M[Confirmar cobro F12]
    M --> N[Guardar Venta, DetalleVentas y Movimientos en BD]
    N --> O[Generar e imprimir Ticket]
    O --> P([Fin])
```

---

## 4. Diagrama de Secuencia (Cobro y Reporte JasperReports)

```mermaid
sequenceDiagram
    actor Cajero
    participant Vista as Cvista (JavaFX)
    participant Ctrl as ControladorPrincipal
    participant BD as GestorBaseDatosPOS / BaseDatos
    participant Rep as ReporteJasperBase

    Cajero->>Vista: Escanea producto (Enter)
    Vista->>Ctrl: agregarProductoACarrito()
    Ctrl->>Vista: Actualiza Tcarrito y lblTotalVenta

    Cajero->>Vista: Selecciona Tarjeta y presiona F12
    Vista->>Ctrl: registrarCobroVenta()
    Ctrl->>Ctrl: calcularComisionTarjeta()
    Ctrl->>BD: insertar("Ventas"), insertar("DetalleVentas")
    Ctrl->>BD: modificar("Productos", StockActual)
    Ctrl->>BD: insertar("MovimientosInventario")
    BD-->>Ctrl: Registro exitoso
    Ctrl->>Vista: Muestra Ticket en txtTicketVenta

    Cajero->>Vista: F5 Reportes -> Generar Vista Previa / PDF
    Vista->>Ctrl: generarVistaPreviaReporte()
    Ctrl->>Rep: generarVistaPrevia(conexion, parametros)
    Rep->>BD: Consulta JDBC
    BD-->>Rep: ResultSet
    Rep-->>Ctrl: JasperPrint
    Ctrl->>Vista: Renderiza vista previa y exporta PDF
```

---

## Archivos PlantUML incluidos
- [01_Casos_de_Uso.puml](01_Casos_de_Uso.puml)
- [02_Diagrama_de_Clases.puml](02_Diagrama_de_Clases.puml)
- [03_Diagrama_de_Actividades.puml](03_Diagrama_de_Actividades.puml)
- [04_Diagrama_de_Secuencia.puml](04_Diagrama_de_Secuencia.puml)
