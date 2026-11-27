package Principal.SistemaPuntoVentaPOS.Controlador;

import java.io.File;
import java.time.LocalDate;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

import Principal.SistemaPuntoVentaPOS.Librerias.GeneradorImagenProducto;
import Principal.SistemaPuntoVentaPOS.Librerias.IServicioIA;
import Principal.SistemaPuntoVentaPOS.Librerias.ListCrud;
import Principal.SistemaPuntoVentaPOS.Librerias.ServicioCodigoBarras;
import Principal.SistemaPuntoVentaPOS.Librerias.ServicioCodigoBarras.SugerenciaEscaneo;
import Principal.SistemaPuntoVentaPOS.Librerias.ServicioInteligenciaArtificial;
import Principal.SistemaPuntoVentaPOS.Modelo.BaseDatos;
import Principal.SistemaPuntoVentaPOS.Modelo.Categoria;
import Principal.SistemaPuntoVentaPOS.Modelo.ConexionBD;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleDevolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleVenta;
import Principal.SistemaPuntoVentaPOS.Modelo.Devolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.GestorBaseDatosPOS;
import Principal.SistemaPuntoVentaPOS.Modelo.MovimientoInventario;
import Principal.SistemaPuntoVentaPOS.Modelo.Producto;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteDevoluciones;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteInventario;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteJasperBase;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteResumenEjecutivo;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteVentas;
import Principal.SistemaPuntoVentaPOS.Modelo.Subcategoria;
import Principal.SistemaPuntoVentaPOS.Modelo.Venta;
import javafx.application.Platform;
import javafx.scene.control.Alert;
import javafx.scene.control.Alert.AlertType;
import javafx.scene.control.Button;
import javafx.scene.control.cell.PropertyValueFactory;
import javafx.scene.image.Image;
import javafx.stage.FileChooser;
import net.sf.jasperreports.engine.JasperPrint;

public class ControladorPrincipal {

    private final Cvista vista;
    private static ListCrud<Categoria> listacategorias;
    private static ListCrud<Subcategoria> listasubcategorias;
    private static ListCrud<Producto> listaproductos;
    private static ListCrud<MovimientoInventario> listamovimientos;
    private static ListCrud<Venta> listaventas;
    private static ListCrud<DetalleVenta> listadetallesventa;
    private static ListCrud<Devolucion> listadevoluciones;
    private static ListCrud<DetalleDevolucion> listadetallesdevolucion;

    // Listas auxiliares de vista para filtrado limpio
    private final ListCrud<Producto> catalogoVentaFiltrado = new ListCrud<>();
    private final ListCrud<Producto> productosTablaFiltrada = new ListCrud<>();
    private final ListCrud<Producto> existenciasFiltradas = new ListCrud<>();
    private final ListCrud<DetalleVenta> carritoActual = new ListCrud<>();
    private final ListCrud<DetalleVenta> detallesDeVentaSeleccionada = new ListCrud<>();

    private final IServicioIA servicioIA;
    private String rutaImagenSeleccionadaActual = "";

    // Estado de vista previa JasperReports
    private JasperPrint documentoJasperActual;
    private ReporteJasperBase reporteJasperActual;
    private int paginaActualReporte = 0;
    private float zoomActualReporte = 1.35f;

    public ControladorPrincipal(Cvista vista,
                                ListCrud<Categoria> categorias,
                                ListCrud<Subcategoria> subcategorias,
                                ListCrud<Producto> productos,
                                ListCrud<MovimientoInventario> movimientos,
                                ListCrud<Venta> ventas,
                                ListCrud<DetalleVenta> detallesVenta,
                                ListCrud<Devolucion> devoluciones,
                                ListCrud<DetalleDevolucion> detallesDevolucion) {
        this.vista = vista;
        listacategorias = categorias;
        listasubcategorias = subcategorias;
        listaproductos = productos;
        listamovimientos = movimientos;
        listaventas = ventas;
        listadetallesventa = detallesVenta;
        listadevoluciones = devoluciones;
        listadetallesdevolucion = detallesDevolucion;

        this.servicioIA = new ServicioInteligenciaArtificial(
                listacategorias, listaproductos, listaventas, listadetallesventa, listadevoluciones
        );

        configurarColumnasTablas();
        enlazarTablas();
        inicializarCombosYControles();
        configurarListeners();
        configurarEventos();

        refrescarCombosCategorias();
        refrescarVistasProductos();
        recalcularTotalesCarrito();
        actualizarIndicadoresInicio();
        limpiarFormularioProducto(false);

        this.vista.getTxtSalidaIA().setText(servicioIA.generarResumenEjecutivoAutomatico());
        cambiarPanel("INICIO", this.vista.getBtnMenuInicio());
    }

    // =========================================================================
    // 1. CONFIGURACIÓN DE TABLAS Y CONTROLES
    // =========================================================================

    private void configurarColumnasTablas() {
        // Caja POS - Catálogo disponible
        vista.getColVtaCod().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColVtaBarras().setCellValueFactory(new PropertyValueFactory<>("codigoBarras"));
        vista.getColVtaNombre().setCellValueFactory(new PropertyValueFactory<>("nombre"));
        vista.getColVtaPrecio().setCellValueFactory(new PropertyValueFactory<>("precioVenta"));
        vista.getColVtaStock().setCellValueFactory(new PropertyValueFactory<>("stockActual"));

        // Caja POS - Carrito
        vista.getColCarCodigo().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColCarProducto().setCellValueFactory(new PropertyValueFactory<>("nombreProducto"));
        vista.getColCarCant().setCellValueFactory(new PropertyValueFactory<>("cantidad"));
        vista.getColCarPrecio().setCellValueFactory(new PropertyValueFactory<>("precioUnitario"));
        vista.getColCarImporte().setCellValueFactory(new PropertyValueFactory<>("importeLinea"));

        // Gestión de Productos
        vista.getColProdCod().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColProdBarras().setCellValueFactory(new PropertyValueFactory<>("codigoBarras"));
        vista.getColProdNom().setCellValueFactory(new PropertyValueFactory<>("nombre"));
        vista.getColProdCat().setCellValueFactory(new PropertyValueFactory<>("idCategoria"));
        vista.getColProdSub().setCellValueFactory(new PropertyValueFactory<>("idSubcategoria"));
        vista.getColProdCompra().setCellValueFactory(new PropertyValueFactory<>("precioCompra"));
        vista.getColProdVenta().setCellValueFactory(new PropertyValueFactory<>("precioVenta"));
        vista.getColProdStock().setCellValueFactory(new PropertyValueFactory<>("stockActual"));
        vista.getColProdMin().setCellValueFactory(new PropertyValueFactory<>("stockMinimo"));
        vista.getColProdEstado().setCellValueFactory(new PropertyValueFactory<>("estado"));

        // Categorías y Subcategorías
        vista.getColCatId().setCellValueFactory(new PropertyValueFactory<>("idCategoria"));
        vista.getColCatNom().setCellValueFactory(new PropertyValueFactory<>("nombreCategoria"));
        vista.getColCatPasillo().setCellValueFactory(new PropertyValueFactory<>("pasillo"));
        vista.getColCatEstado().setCellValueFactory(new PropertyValueFactory<>("estado"));

        vista.getColSubId().setCellValueFactory(new PropertyValueFactory<>("idSubcategoria"));
        vista.getColSubCat().setCellValueFactory(new PropertyValueFactory<>("idCategoria"));
        vista.getColSubNom().setCellValueFactory(new PropertyValueFactory<>("nombreSubcategoria"));
        vista.getColSubEstado().setCellValueFactory(new PropertyValueFactory<>("estado"));

        // Inventario y Movimientos
        vista.getColExCod().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColExBarras().setCellValueFactory(new PropertyValueFactory<>("codigoBarras"));
        vista.getColExNom().setCellValueFactory(new PropertyValueFactory<>("nombre"));
        vista.getColExStock().setCellValueFactory(new PropertyValueFactory<>("stockActual"));
        vista.getColExMin().setCellValueFactory(new PropertyValueFactory<>("stockMinimo"));
        vista.getColExAlerta().setCellValueFactory(new PropertyValueFactory<>("alertaStock"));

        vista.getColMovId().setCellValueFactory(new PropertyValueFactory<>("idMovimiento"));
        vista.getColMovFecha().setCellValueFactory(new PropertyValueFactory<>("fecha"));
        vista.getColMovHora().setCellValueFactory(new PropertyValueFactory<>("hora"));
        vista.getColMovCod().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColMovTipo().setCellValueFactory(new PropertyValueFactory<>("tipoMovimiento"));
        vista.getColMovCant().setCellValueFactory(new PropertyValueFactory<>("cantidad"));
        vista.getColMovAnt().setCellValueFactory(new PropertyValueFactory<>("stockAnterior"));
        vista.getColMovNuevo().setCellValueFactory(new PropertyValueFactory<>("stockNuevo"));
        vista.getColMovMotivo().setCellValueFactory(new PropertyValueFactory<>("motivo"));

        // Devoluciones
        vista.getColVdFolio().setCellValueFactory(new PropertyValueFactory<>("folioVenta"));
        vista.getColVdFecha().setCellValueFactory(new PropertyValueFactory<>("fecha"));
        vista.getColVdCliente().setCellValueFactory(new PropertyValueFactory<>("cliente"));
        vista.getColVdTotal().setCellValueFactory(new PropertyValueFactory<>("total"));
        vista.getColVdEstado().setCellValueFactory(new PropertyValueFactory<>("estado"));

        vista.getColDvdCod().setCellValueFactory(new PropertyValueFactory<>("codigoProducto"));
        vista.getColDvdProd().setCellValueFactory(new PropertyValueFactory<>("nombreProducto"));
        vista.getColDvdCant().setCellValueFactory(new PropertyValueFactory<>("cantidad"));
        vista.getColDvdDevuelta().setCellValueFactory(new PropertyValueFactory<>("cantidadDevuelta"));
        vista.getColDvdDisp().setCellValueFactory(new PropertyValueFactory<>("disponibleDevolver"));
        vista.getColDvdImporte().setCellValueFactory(new PropertyValueFactory<>("importeLinea"));

        vista.getColDevFolio().setCellValueFactory(new PropertyValueFactory<>("folioDevolucion"));
        vista.getColDevVenta().setCellValueFactory(new PropertyValueFactory<>("folioVenta"));
        vista.getColDevFecha().setCellValueFactory(new PropertyValueFactory<>("fecha"));
        vista.getColDevTipo().setCellValueFactory(new PropertyValueFactory<>("tipoDevolucion"));
        vista.getColDevMonto().setCellValueFactory(new PropertyValueFactory<>("totalReembolsado"));
        vista.getColDevMotivo().setCellValueFactory(new PropertyValueFactory<>("motivo"));
    }

    private void enlazarTablas() {
        vista.getTcatalogoVenta().setItems(catalogoVentaFiltrado.obtenerTodos());
        vista.getTcarrito().setItems(carritoActual.obtenerTodos());
        vista.getTproductos().setItems(productosTablaFiltrada.obtenerTodos());
        vista.getTcategorias().setItems(listacategorias.obtenerTodos());
        vista.getTsubcategorias().setItems(listasubcategorias.obtenerTodos());
        vista.getTexistencias().setItems(existenciasFiltradas.obtenerTodos());
        vista.getTmovimientos().setItems(listamovimientos.obtenerTodos());
        vista.getTventasDev().setItems(listaventas.obtenerTodos());
        vista.getTdetalleVentaDev().setItems(detallesDeVentaSeleccionada.obtenerTodos());
        vista.getTdevoluciones().setItems(listadevoluciones.obtenerTodos());
    }

    private void inicializarCombosYControles() {
        vista.getCmetodoPago().getItems().addAll("Efectivo", "Tarjeta", "Transferencia");
        vista.getCmetodoPago().getSelectionModel().selectFirst();

        vista.getCunidadProducto().getItems().addAll(
                "Pieza", "Botella", "Litro", "Kilogramo", "Bolsa",
                "Paquete", "Caja", "Lata", "Barra", "Sobre", "Frasco", "Bote"
        );
        vista.getCunidadProducto().getSelectionModel().selectFirst();

        vista.getCfiltroEstadoProd().getItems().addAll("Solo Activos", "Todos los Productos", "Inactivos (Baja Lógica)");
        vista.getCfiltroEstadoProd().getSelectionModel().selectFirst();

        vista.getCtipoMovimiento().getItems().addAll("Entrada", "Salida", "Ajuste");
        vista.getCtipoMovimiento().getSelectionModel().selectFirst();

        vista.getCfiltroExistencias().getItems().addAll("Todos los Productos Activos", "⚠ Solo Alertas de Bajo Stock");
        vista.getCfiltroExistencias().getSelectionModel().selectFirst();

        // Los 13 reportes obligatorios representados mediante clases POO
        vista.getCreporteJasper().getItems().addAll(
                new ReporteInventario("1. Inventario General", "01_InventarioGeneral.jrxml", "TODAS"),
                new ReporteInventario("2. Inventario por Categoría", "02_InventarioPorCategoria.jrxml", "TODAS"),
                new ReporteInventario("3. Inventario por Subcategoría", "03_InventarioPorSubcategoria.jrxml", "TODAS"),
                new ReporteInventario("4. Productos con Bajo Stock", "04_ProductosBajoStock.jrxml", "TODAS"),
                new ReporteVentas("5. Ventas Diarias", "05_VentasDiarias.jrxml"),
                new ReporteVentas("6. Ventas por Periodo", "06_VentasPorPeriodo.jrxml"),
                new ReporteVentas("7. Ventas por Categoría", "07_VentasPorCategoria.jrxml"),
                new ReporteVentas("8. Productos Más Vendidos", "08_ProductosMasVendidos.jrxml"),
                new ReporteDevoluciones("9. Devoluciones por Periodo", "09_DevolucionesPorPeriodo.jrxml"),
                new ReporteDevoluciones("10. Productos Devueltos", "10_ProductosDevueltos.jrxml"),
                new ReporteResumenEjecutivo("11. Ingresos Netos por Periodo", "11_IngresosPorPeriodo.jrxml"),
                new ReporteResumenEjecutivo("12. Comparativo Mensual Ejecutivo", "12_ComparativoMensual.jrxml"),
                new ReporteResumenEjecutivo("13. Estadísticas Generales del Negocio", "13_EstadisticasGenerales.jrxml")
        );
        vista.getCreporteJasper().getSelectionModel().selectFirst();

        vista.getDpFechaInicioRep().setValue(LocalDate.now().minusMonths(1));
        vista.getDpFechaFinRep().setValue(LocalDate.now());
    }

    private void refrescarCombosCategorias() {
        Categoria selActual = vista.getCcategoriaProducto().getSelectionModel().getSelectedItem();

        vista.getCcategoriaProducto().getItems().clear();
        vista.getCcatPadreSub().getItems().clear();
        vista.getCfiltroCatVenta().getItems().clear();
        vista.getCfiltroCatProd().getItems().clear();
        vista.getCfiltroCatRep().getItems().clear();
        vista.getCfiltroSubRep().getItems().clear();

        vista.getCfiltroCatVenta().getItems().add("Todas las Categorías");
        vista.getCfiltroCatProd().getItems().add("Todas las Categorías");
        vista.getCfiltroCatRep().getItems().add("TODAS");
        vista.getCfiltroSubRep().getItems().add("TODAS");

        for (Categoria c : listacategorias.obtenerTodos()) {
            if (c.estaActivo()) {
                vista.getCcategoriaProducto().getItems().add(c);
                vista.getCcatPadreSub().getItems().add(c);
                vista.getCfiltroCatVenta().getItems().add(c.getIdCategoria() + " - " + c.getNombreCategoria());
                vista.getCfiltroCatProd().getItems().add(c.getIdCategoria() + " - " + c.getNombreCategoria());
                vista.getCfiltroCatRep().getItems().add(c.getIdCategoria() + " - " + c.getNombreCategoria());
            }
        }

        for (Subcategoria s : listasubcategorias.obtenerTodos()) {
            if (s.estaActivo()) {
                vista.getCfiltroSubRep().getItems().add(s.getIdSubcategoria() + " - " + s.getNombreSubcategoria());
            }
        }

        vista.getCfiltroCatVenta().getSelectionModel().selectFirst();
        vista.getCfiltroCatProd().getSelectionModel().selectFirst();
        vista.getCfiltroCatRep().getSelectionModel().selectFirst();
        vista.getCfiltroSubRep().getSelectionModel().selectFirst();

        if (selActual != null && vista.getCcategoriaProducto().getItems().contains(selActual)) {
            vista.getCcategoriaProducto().getSelectionModel().select(selActual);
        } else if (!vista.getCcategoriaProducto().getItems().isEmpty()) {
            vista.getCcategoriaProducto().getSelectionModel().selectFirst();
        }
        if (!vista.getCcatPadreSub().getItems().isEmpty()) {
            vista.getCcatPadreSub().getSelectionModel().selectFirst();
        }
        actualizarSubcategoriasDeCategoriaSeleccionada();
    }

    private void actualizarSubcategoriasDeCategoriaSeleccionada() {
        Categoria cat = vista.getCcategoriaProducto().getSelectionModel().getSelectedItem();
        vista.getCsubcategoriaProducto().getItems().clear();
        if (cat == null) return;
        for (Subcategoria s : listasubcategorias.obtenerTodos()) {
            if (s.estaActivo() && s.getIdCategoria().equalsIgnoreCase(cat.getIdCategoria())) {
                vista.getCsubcategoriaProducto().getItems().add(s);
            }
        }
        if (!vista.getCsubcategoriaProducto().getItems().isEmpty()) {
            vista.getCsubcategoriaProducto().getSelectionModel().selectFirst();
        }
    }

    // =========================================================================
    // 2. LISTENERS Y EVENTOS DE INTERFAZ
    // =========================================================================

    private void configurarListeners() {
        // Cambio de categoría filtra automáticamente subcategorías
        vista.getCcategoriaProducto().getSelectionModel().selectedItemProperty().addListener((obs, oldV, newV) -> {
            actualizarSubcategoriasDeCategoriaSeleccionada();
        });

        // Selección de producto en tabla del catálogo
        vista.getTproductos().getSelectionModel().selectedItemProperty().addListener((obs, oldV, prod) -> {
            if (prod != null) {
                cargarProductoEnFormulario(prod);
            }
        });

        // Selección en catálogo de venta POS + Doble clic para agregar rápido
        vista.getTcatalogoVenta().getSelectionModel().selectedItemProperty().addListener((obs, oldV, prod) -> {
            if (prod != null) {
                cargarImagenSegura(vista.getImgPreviewVenta(), prod.getRutaImagen());
                vista.getLblDetalleProdVenta().setText(
                        prod.getCodigoProducto() + " | EAN: " + prod.getCodigoBarras() + "\n"
                        + prod.getNombre() + " — $" + prod.getPrecioVenta() + " (Stock: " + prod.getStockActual() + ")"
                );
            }
        });
        vista.getTcatalogoVenta().setOnMouseClicked(e -> {
            if (e.getClickCount() == 2) {
                agregarSeleccionadoAlCarrito();
            }
        });

        // Recalcular totales al escribir descuento o pago recibido
        vista.getTxtDescuentoPct().textProperty().addListener((obs, o, n) -> recalcularTotalesCarrito());
        vista.getTxtPagoRecibido().textProperty().addListener((obs, o, n) -> recalcularTotalesCarrito());
        vista.getCmetodoPago().getSelectionModel().selectedItemProperty().addListener((obs, o, n) -> recalcularTotalesCarrito());

        // Filtros automáticos en tablas
        vista.getCfiltroCatVenta().getSelectionModel().selectedItemProperty().addListener((obs, o, n) -> filtrarCatalogoVenta());
        vista.getCfiltroCatProd().getSelectionModel().selectedItemProperty().addListener((obs, o, n) -> filtrarTablaProductos());
        vista.getCfiltroEstadoProd().getSelectionModel().selectedItemProperty().addListener((obs, o, n) -> filtrarTablaProductos());
        vista.getCfiltroExistencias().getSelectionModel().selectedItemProperty().addListener((obs, o, n) -> filtrarTablaExistencias());

        // Selección en Categorías y Subcategorías
        vista.getTcategorias().getSelectionModel().selectedItemProperty().addListener((obs, o, cat) -> {
            if (cat != null) {
                vista.getTxtIdCategoria().setText(cat.getIdCategoria());
                vista.getTxtNombreCategoria().setText(cat.getNombreCategoria());
                vista.getTxtDescCategoria().setText(cat.getDescripcion());
                vista.getTxtPasilloCategoria().setText(cat.getPasillo());
            }
        });

        vista.getTsubcategorias().getSelectionModel().selectedItemProperty().addListener((obs, o, sub) -> {
            if (sub != null) {
                vista.getTxtIdSubcategoria().setText(sub.getIdSubcategoria());
                vista.getTxtNombreSubcategoria().setText(sub.getNombreSubcategoria());
                vista.getTxtDescSubcategoria().setText(sub.getDescripcion());
                for (Categoria c : vista.getCcatPadreSub().getItems()) {
                    if (c.getIdCategoria().equalsIgnoreCase(sub.getIdCategoria())) {
                        vista.getCcatPadreSub().getSelectionModel().select(c);
                        break;
                    }
                }
            }
        });

        // Selección en Existencias de Inventario
        vista.getTexistencias().getSelectionModel().selectedItemProperty().addListener((obs, o, prod) -> {
            if (prod != null) {
                vista.getTxtCodigoInventario().setText(prod.getCodigoProducto());
                vista.getTxtEditarStockMinimo().setText(prod.getStockMinimo());
                vista.getLblInfoProdInventario().setText(
                        prod.getNombre() + " | Stock Actual: " + prod.getStockActual()
                        + " | Mínimo: " + prod.getStockMinimo() + " [" + prod.getAlertaStock() + "]"
                );
            }
        });

        // Selección de Venta en Devoluciones
        vista.getTventasDev().getSelectionModel().selectedItemProperty().addListener((obs, o, venta) -> {
            cargarDetallesDeVentaParaDevolucion(venta);
        });

        // Selección de Devolución muestra su comprobante
        vista.getTdevoluciones().getSelectionModel().selectedItemProperty().addListener((obs, o, dev) -> {
            if (dev != null) {
                mostrarComprobanteDevolucion(dev);
            }
        });
    }

    private void configurarEventos() {
        // Navegación menú lateral y tarjetas de inicio
        vista.getBtnMenuInicio().setOnAction(e -> { actualizarIndicadoresInicio(); cambiarPanel("INICIO", vista.getBtnMenuInicio()); });
        vista.getBtnMenuVentas().setOnAction(e -> {
            cambiarPanel("VENTAS", vista.getBtnMenuVentas());
            Platform.runLater(() -> vista.getTxtEscanerVenta().requestFocus());
        });
        vista.getBtnMenuProductos().setOnAction(e -> {
            cambiarPanel("PRODUCTOS", vista.getBtnMenuProductos());
            Platform.runLater(() -> vista.getTxtCodigoBarrasProd().requestFocus());
        });
        vista.getBtnMenuInventario().setOnAction(e -> {
            filtrarTablaExistencias();
            cambiarPanel("INVENTARIO", vista.getBtnMenuInventario());
            Platform.runLater(() -> vista.getTxtCodigoInventario().requestFocus());
        });
        vista.getBtnMenuDevoluciones().setOnAction(e -> cambiarPanel("DEVOLUCIONES", vista.getBtnMenuDevoluciones()));
        vista.getBtnMenuReportes().setOnAction(e -> cambiarPanel("REPORTES", vista.getBtnMenuReportes()));
        vista.getBtnMenuIA().setOnAction(e -> cambiarPanel("IA", vista.getBtnMenuIA()));

        vista.getBtnAccesoVentas().setOnAction(e -> vista.getBtnMenuVentas().fire());
        vista.getBtnAccesoProductos().setOnAction(e -> vista.getBtnMenuProductos().fire());
        vista.getBtnAccesoInventario().setOnAction(e -> vista.getBtnMenuInventario().fire());
        vista.getBtnAccesoDevoluciones().setOnAction(e -> vista.getBtnMenuDevoluciones().fire());
        vista.getBtnAccesoReportes().setOnAction(e -> vista.getBtnMenuReportes().fire());
        vista.getBtnAccesoIA().setOnAction(e -> vista.getBtnMenuIA().fire());

        // Lector de Código de Barras en Gestión de Productos (Enter automático del escáner USB)
        vista.getTxtCodigoBarrasProd().setOnAction(e -> procesarEscaneoCodigoProducto());
        vista.getBtnLeerCodigoBarras().setOnAction(e -> procesarEscaneoCodigoProducto());
        vista.getTxtPrecioVenta().setOnAction(e -> guardarNuevoProducto());

        // Botones CRUD Productos
        vista.getBtnElegirImagen().setOnAction(e -> seleccionarImagenConFileChooser());
        vista.getBtnGuardarProducto().setOnAction(e -> guardarNuevoProducto());
        vista.getBtnModificarProducto().setOnAction(e -> modificarProductoExistente());
        vista.getBtnBajaProducto().setOnAction(e -> alternarBajaLogicaProducto());
        vista.getBtnLimpiarProducto().setOnAction(e -> limpiarFormularioProducto(true));
        vista.getBtnBuscarProdCatalogo().setOnAction(e -> filtrarTablaProductos());
        vista.getTxtBuscarProdCatalogo().setOnAction(e -> filtrarTablaProductos());

        // Botones CRUD Categorías y Subcategorías
        vista.getBtnGuardarCategoria().setOnAction(e -> guardarNuevaCategoria());
        vista.getBtnModificarCategoria().setOnAction(e -> modificarCategoriaSeleccionada());
        vista.getBtnBajaCategoria().setOnAction(e -> alternarBajaCategoria());
        vista.getBtnLimpiarCategoria().setOnAction(e -> limpiarFormularioCategoria());

        vista.getBtnGuardarSubcategoria().setOnAction(e -> guardarNuevaSubcategoria());
        vista.getBtnModificarSubcategoria().setOnAction(e -> modificarSubcategoriaSeleccionada());
        vista.getBtnBajaSubcategoria().setOnAction(e -> alternarBajaSubcategoria());
        vista.getBtnLimpiarSubcategoria().setOnAction(e -> limpiarFormularioSubcategoria());

        // Caja POS y Escáner de Ventas
        vista.getTxtEscanerVenta().setOnAction(e -> escanearYAgregarEnCaja());
        vista.getBtnEscanearAgregarVenta().setOnAction(e -> escanearYAgregarEnCaja());
        vista.getBtnBuscarProdVenta().setOnAction(e -> filtrarCatalogoVenta());
        vista.getTxtBuscarProdVenta().setOnAction(e -> filtrarCatalogoVenta());
        vista.getBtnAgregarSeleccionadoVenta().setOnAction(e -> agregarSeleccionadoAlCarrito());
        vista.getBtnMasCantCarrito().setOnAction(e -> ajustarCantidadItemCarrito(1));
        vista.getBtnMenosCantCarrito().setOnAction(e -> ajustarCantidadItemCarrito(-1));
        vista.getBtnQuitarCarrito().setOnAction(e -> quitarItemSeleccionadoCarrito());
        vista.getBtnVaciarCarrito().setOnAction(e -> { carritoActual.obtenerTodos().clear(); recalcularTotalesCarrito(); });
        vista.getBtnCobrarVenta().setOnAction(e -> registrarCobroVenta());

        // Inventario
        vista.getTxtCodigoInventario().setOnAction(e -> localizarProductoEnInventario());
        vista.getBtnBuscarProdInventario().setOnAction(e -> localizarProductoEnInventario());
        vista.getBtnAplicarMovimiento().setOnAction(e -> registrarMovimientoInventario());
        vista.getBtnGuardarStockMinimo().setOnAction(e -> actualizarStockMinimoProducto());

        // Devoluciones
        vista.getBtnBuscarFolioDev().setOnAction(e -> buscarVentaParaDevolucion());
        vista.getTxtBuscarFolioDev().setOnAction(e -> buscarVentaParaDevolucion());
        vista.getBtnProcesarDevParcial().setOnAction(e -> procesarDevolucionParcial());
        vista.getBtnProcesarDevTotal().setOnAction(e -> procesarDevolucionTotal());

        // JasperReports y PDF
        vista.getBtnVistaPreviaReporte().setOnAction(e -> generarVistaPreviaJasper());
        vista.getBtnExportarPdfReporte().setOnAction(e -> exportarReporteActualAPdf());
        vista.getBtnPagAnteriorRep().setOnAction(e -> cambiarPaginaReporte(-1));
        vista.getBtnPagSiguienteRep().setOnAction(e -> cambiarPaginaReporte(1));
        vista.getBtnZoomMenosRep().setOnAction(e -> cambiarZoomReporte(-0.2f));
        vista.getBtnZoomMasRep().setOnAction(e -> cambiarZoomReporte(0.2f));

        // Inteligencia Artificial
        vista.getBtnIAReabastecimiento().setOnAction(e -> vista.getTxtSalidaIA().setText(servicioIA.generarReabastecimientoSugerido()));
        vista.getBtnIAAnalisisVentas().setOnAction(e -> vista.getTxtSalidaIA().setText(servicioIA.generarAnalisisVentasYDemanda()));
        vista.getBtnIAResumenEjecutivo().setOnAction(e -> vista.getTxtSalidaIA().setText(servicioIA.generarResumenEjecutivoAutomatico()));
        vista.getBtnIARecomendacion().setOnAction(e -> vista.getTxtSalidaIA().setText(
                "========================================================================\n"
                + "  MOTOR IA — RECOMENDACIÓN DE COMPRA EN TIEMPO REAL\n"
                + "========================================================================\n"
                + servicioIA.recomendarProductosParaCarrito(carritoActual.obtenerTodos())
        ));
        vista.getBtnConsultarIA().setOnAction(e -> ejecutarChatEmpresarialIA());
        vista.getTxtPreguntaIA().setOnAction(e -> ejecutarChatEmpresarialIA());
    }

    private void cambiarPanel(String nombrePanel, Button botonActivo) {
        vista.getPaneInicio().setVisible("INICIO".equals(nombrePanel));
        vista.getPaneInicio().setManaged("INICIO".equals(nombrePanel));

        vista.getPaneVentas().setVisible("VENTAS".equals(nombrePanel));
        vista.getPaneVentas().setManaged("VENTAS".equals(nombrePanel));

        vista.getPaneProductos().setVisible("PRODUCTOS".equals(nombrePanel));
        vista.getPaneProductos().setManaged("PRODUCTOS".equals(nombrePanel));

        vista.getPaneInventario().setVisible("INVENTARIO".equals(nombrePanel));
        vista.getPaneInventario().setManaged("INVENTARIO".equals(nombrePanel));

        vista.getPaneDevoluciones().setVisible("DEVOLUCIONES".equals(nombrePanel));
        vista.getPaneDevoluciones().setManaged("DEVOLUCIONES".equals(nombrePanel));

        vista.getPaneReportes().setVisible("REPORTES".equals(nombrePanel));
        vista.getPaneReportes().setManaged("REPORTES".equals(nombrePanel));

        vista.getPaneIA().setVisible("IA".equals(nombrePanel));
        vista.getPaneIA().setManaged("IA".equals(nombrePanel));

        Button[] botonesMenu = {
            vista.getBtnMenuInicio(), vista.getBtnMenuVentas(), vista.getBtnMenuProductos(),
            vista.getBtnMenuInventario(), vista.getBtnMenuDevoluciones(),
            vista.getBtnMenuReportes(), vista.getBtnMenuIA()
        };
        for (Button b : botonesMenu) {
            b.getStyleClass().remove("boton-menu-activo");
        }
        if (botonActivo != null && !botonActivo.getStyleClass().contains("boton-menu-activo")) {
            botonActivo.getStyleClass().add("boton-menu-activo");
        }
    }

    // =========================================================================
    // 3. FLUJO DE ESCÁNER DE CÓDIGO DE BARRAS Y GESTIÓN DE PRODUCTOS
    // =========================================================================

    private void procesarEscaneoCodigoProducto() {
        String codigoEscaneado = vista.getTxtCodigoBarrasProd().getText().trim();
        if (codigoEscaneado.isEmpty()) {
            vista.getLblEstadoEscaner().setText("⚠ Escanee o escriba un código de barras primero.");
            return;
        }

        // 1. Verificar si ya existe en la base de datos local/SQL
        Producto existente = buscarProductoPorBarrasOCodigo(codigoEscaneado);
        if (existente != null) {
            cargarProductoEnFormulario(existente);
            vista.getTproductos().getSelectionModel().select(existente);
            vista.getLblEstadoEscaner().setText(
                    "✅ Producto ya registrado (" + existente.getCodigoProducto() + "). Puede modificarlo o ajustar precio."
            );
            vista.getTxtPrecioVenta().requestFocus();
            return;
        }

        // 2. Código nuevo: preparar alta rápida e intentar autocompletado externo EAN
        String siguienteCodigo = generarSiguienteCodigoProducto();
        vista.getTxtCodigoProducto().setText(siguienteCodigo);
        vista.getTxtNombreProducto().clear();
        vista.getTxtDescProducto().clear();
        vista.getTxtPrecioCompra().clear();
        vista.getTxtPrecioVenta().clear();
        vista.getTxtStockInicial().setText("10");
        vista.getTxtStockMinimo().setText("5");
        rutaImagenSeleccionadaActual = "";

        SugerenciaEscaneo sugerencia = ServicioCodigoBarras.consultarCodigoBarrasExterno(codigoEscaneado);
        if (sugerencia.isEncontradoEnCatalogoExterno()) {
            vista.getTxtNombreProducto().setText(sugerencia.getNombreSugerido());
            vista.getTxtDescProducto().setText(sugerencia.getDescripcionSugerida());
            vista.getCunidadProducto().getSelectionModel().select(sugerencia.getUnidadSugerida());

            if (sugerencia.getUrlImagenExterna() != null) {
                String imgDescargada = GeneradorImagenProducto.descargarImagenRemota(
                        sugerencia.getUrlImagenExterna(), siguienteCodigo
                );
                if (imgDescargada != null) {
                    rutaImagenSeleccionadaActual = imgDescargada;
                    cargarImagenSegura(vista.getImgProductoForm(), imgDescargada);
                    vista.getLblRutaImagenProd().setText("Foto real descargada: " + imgDescargada);
                }
            }
            vista.getLblEstadoEscaner().setText(
                    "✨ Autocompletado EAN exitoso. Ingrese Precio Compra/Venta y guarde."
            );
            vista.getTxtPrecioCompra().requestFocus();
        } else {
            cargarImagenSegura(vista.getImgProductoForm(), "imagenes/productos/sin_imagen.png");
            vista.getLblRutaImagenProd().setText("Se generará tarjeta visual automática al guardar (o elija imagen)");
            vista.getLblEstadoEscaner().setText(
                    "🆕 Código nuevo [" + codigoEscaneado + "] capturado. Escriba nombre y precios."
            );
            vista.getTxtNombreProducto().requestFocus();
        }
    }

    private void guardarNuevoProducto() {
        String cod = vista.getTxtCodigoProducto().getText().trim();
        String barras = vista.getTxtCodigoBarrasProd().getText().trim();
        String nom = vista.getTxtNombreProducto().getText().trim();
        String desc = vista.getTxtDescProducto().getText().trim();
        Categoria cat = vista.getCcategoriaProducto().getSelectionModel().getSelectedItem();
        Subcategoria sub = vista.getCsubcategoriaProducto().getSelectionModel().getSelectedItem();
        String unidad = vista.getCunidadProducto().getSelectionModel().getSelectedItem();

        if (cod.isEmpty()) {
            cod = generarSiguienteCodigoProducto();
        }
        if (barras.isEmpty()) {
            mostrarAlerta(AlertType.WARNING, "Código de barras requerido", "Escanee o escriba el código de barras del producto.");
            vista.getTxtCodigoBarrasProd().requestFocus();
            return;
        }
        if (nom.isEmpty()) {
            mostrarAlerta(AlertType.WARNING, "Nombre requerido", "Ingrese el nombre comercial del producto.");
            vista.getTxtNombreProducto().requestFocus();
            return;
        }
        if (cat == null || sub == null) {
            mostrarAlerta(AlertType.WARNING, "Categoría requerida", "Seleccione una Categoría y Subcategoría activas.");
            return;
        }
        if (buscarProductoPorBarrasOCodigo(cod) != null || buscarProductoPorBarrasOCodigo(barras) != null) {
            mostrarAlerta(AlertType.WARNING, "Producto duplicado",
                    "Ya existe un producto con ese Código Interno o Código de Barras. Use 'Modificar' para actualizarlo.");
            return;
        }

        double pCompra, pVenta;
        int stockIni, stockMin;
        try {
            pCompra = Double.parseDouble(vista.getTxtPrecioCompra().getText().trim());
            pVenta = Double.parseDouble(vista.getTxtPrecioVenta().getText().trim());
            stockIni = Integer.parseInt(vista.getTxtStockInicial().getText().trim());
            stockMin = Integer.parseInt(vista.getTxtStockMinimo().getText().trim());
            if (pCompra < 0 || pVenta <= 0 || stockIni < 0 || stockMin < 0) {
                throw new NumberFormatException();
            }
        } catch (NumberFormatException ex) {
            mostrarAlerta(AlertType.WARNING, "Valores numéricos inválidos",
                    "Verifique Precio Compra (>= 0), Precio Venta (> 0), Stock Inicial (>= 0) y Stock Mínimo (>= 0).");
            return;
        }

        if (desc.isEmpty()) {
            desc = nom + " (" + unidad + ") - " + cat.getNombreCategoria();
        }

        // Garantizar que TODOS los productos cuenten con imagen válida en disco
        String rutaImg = rutaImagenSeleccionadaActual;
        if (rutaImg == null || rutaImg.isBlank() || !new File(rutaImg).exists()) {
            rutaImg = GeneradorImagenProducto.generarTarjetaProducto(
                    "imagenes/productos/" + cod + ".png",
                    cod, barras, nom, cat.getNombreCategoria(), unidad
            );
        }

        Producto nuevo = new Producto(
                cod, barras, nom, desc, cat.getIdCategoria(), sub.getIdSubcategoria(),
                unidad, String.valueOf(pCompra), String.valueOf(pVenta), "16.00",
                String.valueOf(stockIni), String.valueOf(stockMin), rutaImg, "Activo"
        );

        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(conexion.getConexion());
        bd.insertar("Productos",
                "CodigoProducto, CodigoBarras, Nombre, Descripcion, IdCategoria, IdSubcategoria, "
                + "UnidadMedida, PrecioCompra, PrecioVenta, TasaImpuesto, StockActual, StockMinimo, RutaImagen, Estado",
                nuevo.aArregloSQL());

        if (stockIni > 0) {
            String idMov = generarFolio("MOV");
            String fecha = LocalDate.now().toString();
            String hora = LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm:ss"));
            MovimientoInventario mov = new MovimientoInventario(
                    idMov, cod, "Entrada", String.valueOf(stockIni), "0", String.valueOf(stockIni),
                    "Inventario inicial por escáner de código de barras", fecha, hora, "Administrador POS"
            );
            bd.insertar("MovimientosInventario",
                    "IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable",
                    mov.aArregloSQL());
            listamovimientos.agregar(mov);
        }
        conexion.cerrarConexion();

        listaproductos.agregar(nuevo);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);

        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        limpiarFormularioProducto(true);
        vista.getLblEstadoEscaner().setText("✅ Guardado: " + nom + " [" + barras + "]. Listo para el siguiente escaneo.");
    }

    private void modificarProductoExistente() {
        String cod = vista.getTxtCodigoProducto().getText().trim();
        Producto prod = buscarProductoExactoPorId(cod);
        if (prod == null) {
            mostrarAlerta(AlertType.WARNING, "Seleccione un producto", "Seleccione un producto existente en la tabla para modificar.");
            return;
        }

        String barras = vista.getTxtCodigoBarrasProd().getText().trim();
        String nom = vista.getTxtNombreProducto().getText().trim();
        String desc = vista.getTxtDescProducto().getText().trim();
        Categoria cat = vista.getCcategoriaProducto().getSelectionModel().getSelectedItem();
        Subcategoria sub = vista.getCsubcategoriaProducto().getSelectionModel().getSelectedItem();
        String unidad = vista.getCunidadProducto().getSelectionModel().getSelectedItem();

        if (barras.isEmpty() || nom.isEmpty() || cat == null || sub == null) {
            mostrarAlerta(AlertType.WARNING, "Datos incompletos", "Código de barras, nombre, categoría y subcategoría son obligatorios.");
            return;
        }

        double pCompra, pVenta;
        int stockAct, stockMin;
        try {
            pCompra = Double.parseDouble(vista.getTxtPrecioCompra().getText().trim());
            pVenta = Double.parseDouble(vista.getTxtPrecioVenta().getText().trim());
            stockAct = Integer.parseInt(vista.getTxtStockInicial().getText().trim());
            stockMin = Integer.parseInt(vista.getTxtStockMinimo().getText().trim());
        } catch (NumberFormatException ex) {
            mostrarAlerta(AlertType.WARNING, "Formato inválido", "Verifique los precios y cantidades ingresadas.");
            return;
        }

        String rutaImg = (rutaImagenSeleccionadaActual != null && !rutaImagenSeleccionadaActual.isBlank())
                ? rutaImagenSeleccionadaActual : prod.getRutaImagen();
        if (!new File(rutaImg).exists()) {
            rutaImg = GeneradorImagenProducto.generarTarjetaProducto(
                    "imagenes/productos/" + cod + ".png", cod, barras, nom, cat.getNombreCategoria(), unidad
            );
        }

        String cond = "CodigoProducto = '" + cod + "'";
        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(conexion.getConexion());
        bd.modificar("Productos", "CodigoBarras", barras, cond);
        bd.modificar("Productos", "Nombre", nom, cond);
        bd.modificar("Productos", "Descripcion", desc.isEmpty() ? nom : desc, cond);
        bd.modificar("Productos", "IdCategoria", cat.getIdCategoria(), cond);
        bd.modificar("Productos", "IdSubcategoria", sub.getIdSubcategoria(), cond);
        bd.modificar("Productos", "UnidadMedida", unidad, cond);
        bd.modificar("Productos", "PrecioCompra", String.format(Locale.US, "%.2f", pCompra), cond);
        bd.modificar("Productos", "PrecioVenta", String.format(Locale.US, "%.2f", pVenta), cond);
        bd.modificar("Productos", "StockActual", String.valueOf(stockAct), cond);
        bd.modificar("Productos", "StockMinimo", String.valueOf(stockMin), cond);
        bd.modificar("Productos", "RutaImagen", rutaImg, cond);
        conexion.cerrarConexion();

        prod.setCodigoBarras(barras);
        prod.setNombre(nom);
        prod.setDescripcion(desc.isEmpty() ? nom : desc);
        prod.setIdCategoria(cat.getIdCategoria());
        prod.setIdSubcategoria(sub.getIdSubcategoria());
        prod.setUnidadMedida(unidad);
        prod.setPrecioCompra(String.valueOf(pCompra));
        prod.setPrecioVenta(String.valueOf(pVenta));
        prod.setStockActual(String.valueOf(stockAct));
        prod.setStockMinimo(String.valueOf(stockMin));
        prod.setRutaImagen(rutaImg);

        listaproductos.modificar(prod);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);
        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        mostrarAlerta(AlertType.INFORMATION, "Producto Actualizado", "Se actualizaron los datos de " + nom + " en SQL.");
    }

    private void alternarBajaLogicaProducto() {
        Producto sel = vista.getTproductos().getSelectionModel().getSelectedItem();
        if (sel == null) {
            sel = buscarProductoExactoPorId(vista.getTxtCodigoProducto().getText().trim());
        }
        if (sel == null) {
            mostrarAlerta(AlertType.WARNING, "Seleccione un producto", "Seleccione un producto en la tabla para aplicar baja lógica o reactivar.");
            return;
        }

        if (sel.estaActivo()) {
            sel.darBajaLogica();
        } else {
            sel.reactivar();
        }

        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(conexion.getConexion());
        bd.modificar("Productos", "Estado", sel.getEstado(), "CodigoProducto = '" + sel.getCodigoProducto() + "'");
        conexion.cerrarConexion();

        listaproductos.modificar(sel);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);
        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        mostrarAlerta(AlertType.INFORMATION, "Estado Actualizado (Baja Lógica)",
                "El producto '" + sel.getNombre() + "' ahora tiene estado: " + sel.getEstado());
    }

    private void seleccionarImagenConFileChooser() {
        FileChooser fc = new FileChooser();
        fc.setTitle("Seleccionar Imagen del Producto");
        fc.getExtensionFilters().add(
                new FileChooser.ExtensionFilter("Imágenes PNG / JPG", "*.png", "*.jpg", "*.jpeg")
        );
        File archivo = fc.showOpenDialog(vista.getBtnElegirImagen().getScene().getWindow());
        if (archivo != null) {
            String cod = vista.getTxtCodigoProducto().getText().trim();
            if (cod.isEmpty()) {
                cod = generarSiguienteCodigoProducto();
                vista.getTxtCodigoProducto().setText(cod);
            }
            rutaImagenSeleccionadaActual = GeneradorImagenProducto.copiarImagenExterna(archivo, cod);
            cargarImagenSegura(vista.getImgProductoForm(), rutaImagenSeleccionadaActual);
            vista.getLblRutaImagenProd().setText("Imagen asignada: " + rutaImagenSeleccionadaActual);
        }
    }

    private void cargarProductoEnFormulario(Producto p) {
        vista.getTxtCodigoProducto().setText(p.getCodigoProducto());
        vista.getTxtCodigoBarrasProd().setText(p.getCodigoBarras());
        vista.getTxtNombreProducto().setText(p.getNombre());
        vista.getTxtDescProducto().setText(p.getDescripcion());
        vista.getCunidadProducto().getSelectionModel().select(p.getUnidadMedida());
        vista.getTxtPrecioCompra().setText(p.getPrecioCompra());
        vista.getTxtPrecioVenta().setText(p.getPrecioVenta());
        vista.getTxtStockInicial().setText(p.getStockActual());
        vista.getTxtStockMinimo().setText(p.getStockMinimo());

        for (Categoria c : vista.getCcategoriaProducto().getItems()) {
            if (c.getIdCategoria().equalsIgnoreCase(p.getIdCategoria())) {
                vista.getCcategoriaProducto().getSelectionModel().select(c);
                break;
            }
        }
        actualizarSubcategoriasDeCategoriaSeleccionada();
        for (Subcategoria s : vista.getCsubcategoriaProducto().getItems()) {
            if (s.getIdSubcategoria().equalsIgnoreCase(p.getIdSubcategoria())) {
                vista.getCsubcategoriaProducto().getSelectionModel().select(s);
                break;
            }
        }

        rutaImagenSeleccionadaActual = p.getRutaImagen();
        cargarImagenSegura(vista.getImgProductoForm(), p.getRutaImagen());
        vista.getLblRutaImagenProd().setText(p.getRutaImagen());
    }

    private void limpiarFormularioProducto(boolean enfocarEscaner) {
        vista.getTxtCodigoBarrasProd().clear();
        vista.getTxtCodigoProducto().setText(generarSiguienteCodigoProducto());
        vista.getTxtNombreProducto().clear();
        vista.getTxtDescProducto().clear();
        vista.getTxtPrecioCompra().clear();
        vista.getTxtPrecioVenta().clear();
        vista.getTxtStockInicial().setText("10");
        vista.getTxtStockMinimo().setText("5");
        rutaImagenSeleccionadaActual = "";
        cargarImagenSegura(vista.getImgProductoForm(), "imagenes/productos/sin_imagen.png");
        vista.getLblRutaImagenProd().setText("Imagen automática lista");
        vista.getLblEstadoEscaner().setText("Listo: pase el código de barras por el lector.");
        if (enfocarEscaner) {
            Platform.runLater(() -> vista.getTxtCodigoBarrasProd().requestFocus());
        }
    }

    // =========================================================================
    // 4. ADMINISTRACIÓN DE CATEGORÍAS Y SUBCATEGORÍAS
    // =========================================================================

    private void guardarNuevaCategoria() {
        String id = vista.getTxtIdCategoria().getText().trim();
        String nom = vista.getTxtNombreCategoria().getText().trim();
        String desc = vista.getTxtDescCategoria().getText().trim();
        String pas = vista.getTxtPasilloCategoria().getText().trim();

        if (id.isEmpty() || nom.isEmpty()) {
            mostrarAlerta(AlertType.WARNING, "Campos requeridos", "Ingrese el ID y Nombre de la categoría.");
            return;
        }
        Categoria nueva = new Categoria(id, nom, desc.isEmpty() ? nom : desc, pas.isEmpty() ? "General" : pas, "Activo");
        if (listacategorias.buscar(nueva) != null) {
            mostrarAlerta(AlertType.WARNING, "ID duplicado", "Ya existe una categoría con ID: " + id);
            return;
        }

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        new BaseDatos(con.getConexion()).insertar("Categorias", "IdCategoria, NombreCategoria, Descripcion, Pasillo, Estado", nueva.aArregloSQL());
        con.cerrarConexion();

        listacategorias.agregar(nueva);
        refrescarCombosCategorias();
        vista.getTcategorias().refresh();
        limpiarFormularioCategoria();
    }

    private void modificarCategoriaSeleccionada() {
        Categoria sel = vista.getTcategorias().getSelectionModel().getSelectedItem();
        if (sel == null) return;
        String nom = vista.getTxtNombreCategoria().getText().trim();
        String desc = vista.getTxtDescCategoria().getText().trim();
        String pas = vista.getTxtPasilloCategoria().getText().trim();
        if (nom.isEmpty()) return;

        String cond = "IdCategoria = '" + sel.getIdCategoria() + "'";
        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(con.getConexion());
        bd.modificar("Categorias", "NombreCategoria", nom, cond);
        bd.modificar("Categorias", "Descripcion", desc, cond);
        bd.modificar("Categorias", "Pasillo", pas, cond);
        con.cerrarConexion();

        sel.setNombreCategoria(nom);
        sel.setDescripcion(desc);
        sel.setPasillo(pas);
        listacategorias.modificar(sel);
        refrescarCombosCategorias();
        vista.getTcategorias().refresh();
    }

    private void alternarBajaCategoria() {
        Categoria sel = vista.getTcategorias().getSelectionModel().getSelectedItem();
        if (sel == null) return;
        if (sel.estaActivo()) sel.darBajaLogica(); else sel.reactivar();

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        new BaseDatos(con.getConexion()).modificar("Categorias", "Estado", sel.getEstado(), "IdCategoria = '" + sel.getIdCategoria() + "'");
        con.cerrarConexion();

        listacategorias.modificar(sel);
        refrescarCombosCategorias();
        vista.getTcategorias().refresh();
    }

    private void limpiarFormularioCategoria() {
        vista.getTxtIdCategoria().setText(String.format("CAT-%02d", listacategorias.cantidad() + 1));
        vista.getTxtNombreCategoria().clear();
        vista.getTxtDescCategoria().clear();
        vista.getTxtPasilloCategoria().clear();
    }

    private void guardarNuevaSubcategoria() {
        String id = vista.getTxtIdSubcategoria().getText().trim();
        Categoria padre = vista.getCcatPadreSub().getSelectionModel().getSelectedItem();
        String nom = vista.getTxtNombreSubcategoria().getText().trim();
        String desc = vista.getTxtDescSubcategoria().getText().trim();

        if (id.isEmpty() || padre == null || nom.isEmpty()) {
            mostrarAlerta(AlertType.WARNING, "Datos incompletos", "Ingrese ID, Categoría Padre y Nombre de subcategoría.");
            return;
        }
        Subcategoria nueva = new Subcategoria(id, padre.getIdCategoria(), nom, desc.isEmpty() ? nom : desc, "Activo");
        if (listasubcategorias.buscar(nueva) != null) {
            mostrarAlerta(AlertType.WARNING, "ID duplicado", "Ya existe la subcategoría: " + id);
            return;
        }

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        new BaseDatos(con.getConexion()).insertar("Subcategorias", "IdSubcategoria, IdCategoria, NombreSubcategoria, Descripcion, Estado", nueva.aArregloSQL());
        con.cerrarConexion();

        listasubcategorias.agregar(nueva);
        refrescarCombosCategorias();
        vista.getTsubcategorias().refresh();
        limpiarFormularioSubcategoria();
    }

    private void modificarSubcategoriaSeleccionada() {
        Subcategoria sel = vista.getTsubcategorias().getSelectionModel().getSelectedItem();
        Categoria padre = vista.getCcatPadreSub().getSelectionModel().getSelectedItem();
        if (sel == null || padre == null) return;
        String nom = vista.getTxtNombreSubcategoria().getText().trim();
        String desc = vista.getTxtDescSubcategoria().getText().trim();
        if (nom.isEmpty()) return;

        String cond = "IdSubcategoria = '" + sel.getIdSubcategoria() + "'";
        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(con.getConexion());
        bd.modificar("Subcategorias", "IdCategoria", padre.getIdCategoria(), cond);
        bd.modificar("Subcategorias", "NombreSubcategoria", nom, cond);
        bd.modificar("Subcategorias", "Descripcion", desc, cond);
        con.cerrarConexion();

        sel.setIdCategoria(padre.getIdCategoria());
        sel.setNombreSubcategoria(nom);
        sel.setDescripcion(desc);
        listasubcategorias.modificar(sel);
        refrescarCombosCategorias();
        vista.getTsubcategorias().refresh();
    }

    private void alternarBajaSubcategoria() {
        Subcategoria sel = vista.getTsubcategorias().getSelectionModel().getSelectedItem();
        if (sel == null) return;
        if (sel.estaActivo()) sel.darBajaLogica(); else sel.reactivar();

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        new BaseDatos(con.getConexion()).modificar("Subcategorias", "Estado", sel.getEstado(), "IdSubcategoria = '" + sel.getIdSubcategoria() + "'");
        con.cerrarConexion();

        listasubcategorias.modificar(sel);
        refrescarCombosCategorias();
        vista.getTsubcategorias().refresh();
    }

    private void limpiarFormularioSubcategoria() {
        vista.getTxtIdSubcategoria().setText(String.format("SUB-%02d", listasubcategorias.cantidad() + 1));
        vista.getTxtNombreSubcategoria().clear();
        vista.getTxtDescSubcategoria().clear();
    }

    // =========================================================================
    // 5. GESTIÓN DE VENTAS (CAJA POS CON ESCÁNER, IVA, DESCUENTOS Y TICKET)
    // =========================================================================

    private void escanearYAgregarEnCaja() {
        String codigo = vista.getTxtEscanerVenta().getText().trim();
        if (codigo.isEmpty()) return;

        Producto prod = buscarProductoPorBarrasOCodigo(codigo);
        if (prod == null || !prod.estaActivo()) {
            mostrarAlerta(AlertType.WARNING, "Producto no encontrado o inactivo",
                    "No se encontró un producto activo con código/barras: " + codigo
                    + "\nPuede registrarlo de inmediato en 'Productos (Escáner)'.");
            vista.getTxtEscanerVenta().selectAll();
            return;
        }

        int cantAgregar = 1;
        try {
            cantAgregar = Math.max(1, Integer.parseInt(vista.getTxtCantidadVenta().getText().trim()));
        } catch (Exception ignore) {
        }

        agregarProductoACarrito(prod, cantAgregar);
        vista.getTxtEscanerVenta().clear();
        vista.getTxtCantidadVenta().setText("1");
        Platform.runLater(() -> vista.getTxtEscanerVenta().requestFocus());
    }

    private void agregarSeleccionadoAlCarrito() {
        Producto sel = vista.getTcatalogoVenta().getSelectionModel().getSelectedItem();
        if (sel == null) {
            mostrarAlerta(AlertType.WARNING, "Seleccione un artículo", "Seleccione un producto de la lista o escanee su código de barras.");
            return;
        }
        int cantAgregar = 1;
        try {
            cantAgregar = Math.max(1, Integer.parseInt(vista.getTxtCantidadVenta().getText().trim()));
        } catch (Exception ignore) {
        }
        agregarProductoACarrito(sel, cantAgregar);
    }

    private void agregarProductoACarrito(Producto prod, int cantAgregar) {
        DetalleVenta existente = null;
        for (DetalleVenta dv : carritoActual.obtenerTodos()) {
            if (dv.getCodigoProducto().equalsIgnoreCase(prod.getCodigoProducto())) {
                existente = dv;
                break;
            }
        }

        int enCarrito = (existente != null) ? existente.obtenerCantidadNumerica() : 0;
        if (enCarrito + cantAgregar > prod.obtenerStockActualNumerico()) {
            mostrarAlerta(AlertType.WARNING, "Stock insuficiente",
                    "Existencia disponible de '" + prod.getNombre() + "': " + prod.getStockActual() + " unidades.");
            return;
        }

        double pctDesc = obtenerPorcentajeDescuentoActual();
        if (existente != null) {
            existente.setCantidad(String.valueOf(enCarrito + cantAgregar));
            existente.recalcularImportes(pctDesc, 16.0);
            vista.getTcarrito().refresh();
        } else {
            String idTemp = "TMP-" + (carritoActual.cantidad() + 1);
            DetalleVenta nuevoItem = new DetalleVenta(
                    idTemp, "PENDIENTE", prod.getCodigoProducto(), prod.getNombre(),
                    String.valueOf(cantAgregar), prod.getPrecioVenta(), "0.00", "0.00", "0.00", "0"
            );
            nuevoItem.recalcularImportes(pctDesc, 16.0);
            carritoActual.agregar(nuevoItem);
        }

        cargarImagenSegura(vista.getImgPreviewVenta(), prod.getRutaImagen());
        recalcularTotalesCarrito();
    }

    private void ajustarCantidadItemCarrito(int delta) {
        DetalleVenta sel = vista.getTcarrito().getSelectionModel().getSelectedItem();
        if (sel == null) return;
        Producto prod = buscarProductoExactoPorId(sel.getCodigoProducto());
        int nuevaCant = sel.obtenerCantidadNumerica() + delta;
        if (nuevaCant <= 0) {
            carritoActual.eliminar(sel);
        } else if (prod != null && nuevaCant > prod.obtenerStockActualNumerico()) {
            mostrarAlerta(AlertType.WARNING, "Límite de stock", "Solo hay " + prod.getStockActual() + " unidades disponibles.");
            return;
        } else {
            sel.setCantidad(String.valueOf(nuevaCant));
        }
        recalcularTotalesCarrito();
        vista.getTcarrito().refresh();
    }

    private void quitarItemSeleccionadoCarrito() {
        DetalleVenta sel = vista.getTcarrito().getSelectionModel().getSelectedItem();
        if (sel != null) {
            carritoActual.eliminar(sel);
            recalcularTotalesCarrito();
        }
    }

    private double obtenerPorcentajeDescuentoActual() {
        try {
            double d = Double.parseDouble(vista.getTxtDescuentoPct().getText().trim());
            return Math.max(0.0, Math.min(100.0, d));
        } catch (Exception e) {
            return 0.0;
        }
    }

    private double[] calcularResumenNumericoCarrito() {
        double pctDesc = obtenerPorcentajeDescuentoActual();
        double subtotal = 0.0;
        double descuento = 0.0;
        double impuestos = 0.0;
        double total = 0.0;

        for (DetalleVenta dv : carritoActual.obtenerTodos()) {
            dv.recalcularImportes(pctDesc, 16.0);
            double bruto = dv.obtenerCantidadNumerica() * dv.obtenerPrecioUnitarioNumerico();
            double desc = Double.parseDouble(dv.getDescuentoLinea());
            double iva = Double.parseDouble(dv.getImpuestoLinea());
            double imp = Double.parseDouble(dv.getImporteLinea());
            subtotal += bruto;
            descuento += desc;
            impuestos += iva;
            total += imp;
        }
        vista.getTcarrito().refresh();
        return new double[] { subtotal, descuento, impuestos, total };
    }

    private void recalcularTotalesCarrito() {
        double[] r = calcularResumenNumericoCarrito();
        double subtotal = r[0], descuento = r[1], impuestos = r[2], total = r[3];

        vista.getLblSubtotalVenta().setText(String.format(Locale.US, "Subtotal: $%.2f", subtotal));
        vista.getLblDescuentoVenta().setText(String.format(Locale.US, "Descuento: -$%.2f", descuento));
        vista.getLblImpuestosVenta().setText(String.format(Locale.US, "IVA (16%%): $%.2f", impuestos));
        vista.getLblTotalVenta().setText(String.format(Locale.US, "TOTAL: $%.2f", total));

        String metodo = vista.getCmetodoPago().getSelectionModel().getSelectedItem();
        double cambio = 0.0;
        if ("Efectivo".equalsIgnoreCase(metodo)) {
            try {
                double recibido = Double.parseDouble(vista.getTxtPagoRecibido().getText().trim());
                cambio = Math.max(0.0, recibido - total);
            } catch (Exception ignore) {
            }
        }
        vista.getLblCambioVenta().setText(String.format(Locale.US, "Cambio: $%.2f", cambio));
        vista.getLblSugerenciaIAVenta().setText("🤖 " + servicioIA.recomendarProductosParaCarrito(carritoActual.obtenerTodos()));
    }

    private void registrarCobroVenta() {
        if (carritoActual.cantidad() == 0) {
            mostrarAlerta(AlertType.WARNING, "Carrito vacío", "Escanee o seleccione al menos un producto para realizar la venta.");
            return;
        }

        double[] r = calcularResumenNumericoCarrito();
        double subtotal = r[0], descuento = r[1], impuestos = r[2], total = r[3];

        String metodo = vista.getCmetodoPago().getSelectionModel().getSelectedItem();
        double pagoRecibido = total;
        if ("Efectivo".equalsIgnoreCase(metodo)) {
            String txtRec = vista.getTxtPagoRecibido().getText().trim();
            if (txtRec.isEmpty()) {
                pagoRecibido = total;
            } else {
                try {
                    pagoRecibido = Double.parseDouble(txtRec);
                } catch (NumberFormatException ex) {
                    mostrarAlerta(AlertType.WARNING, "Pago inválido", "Ingrese un monto válido en Efectivo recibido.");
                    return;
                }
            }
            if (pagoRecibido + 0.001 < total) {
                mostrarAlerta(AlertType.WARNING, "Pago insuficiente",
                        String.format(Locale.US, "El monto recibido ($%.2f) es menor al total a cobrar ($%.2f).", pagoRecibido, total));
                return;
            }
        }
        double cambio = Math.max(0.0, pagoRecibido - total);

        String folio = generarFolio("VTA");
        String fecha = LocalDate.now().toString();
        String hora = LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm:ss"));
        String cliente = vista.getTxtClienteVenta().getText().trim();
        if (cliente.isEmpty()) cliente = "Público en General";

        Venta nuevaVenta = new Venta(
                folio, fecha, hora, "Caja Principal", cliente, metodo,
                String.valueOf(subtotal), String.valueOf(descuento), String.valueOf(impuestos),
                String.valueOf(total), String.valueOf(pagoRecibido), String.valueOf(cambio), "Completada"
        );

        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(conexion.getConexion());

        bd.insertar("Ventas",
                "FolioVenta, Fecha, Hora, Cajero, Cliente, MetodoPago, Subtotal, Descuento, Impuestos, Total, PagoRecibido, Cambio, Estado",
                nuevaVenta.aArregloSQL());

        List<String> alertasGeneradas = new ArrayList<>();
        int numLinea = 1;
        for (DetalleVenta item : carritoActual.obtenerTodos()) {
            String idDet = folio + "-" + String.format("%02d", numLinea++);
            DetalleVenta detPersistido = new DetalleVenta(
                    idDet, folio, item.getCodigoProducto(), item.getNombreProducto(),
                    item.getCantidad(), item.getPrecioUnitario(), item.getDescuentoLinea(),
                    item.getImpuestoLinea(), item.getImporteLinea(), "0"
            );
            bd.insertar("DetalleVentas",
                    "IdDetalleVenta, FolioVenta, CodigoProducto, NombreProducto, Cantidad, PrecioUnitario, DescuentoLinea, ImpuestoLinea, ImporteLinea, CantidadDevuelta",
                    detPersistido.aArregloSQL());
            listadetallesventa.agregar(detPersistido);

            Producto prod = buscarProductoExactoPorId(item.getCodigoProducto());
            if (prod != null) {
                int nuevoStock = Math.max(0, prod.obtenerStockActualNumerico() - item.obtenerCantidadNumerica());
                prod.setStockActual(String.valueOf(nuevoStock));
                bd.modificar("Productos", "StockActual", String.valueOf(nuevoStock), "CodigoProducto = '" + prod.getCodigoProducto() + "'");
                listaproductos.modificar(prod);
                if (prod.tieneBajoStock()) {
                    alertasGeneradas.add(prod.getNombre() + " (Quedan " + nuevoStock + " u.)");
                }
            }
        }
        conexion.cerrarConexion();

        listaventas.agregar(nuevaVenta);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);

        // Construir Ticket Oficial de Compra
        StringBuilder ticket = new StringBuilder();
        ticket.append("==========================================\n");
        ticket.append("   MINISÚPER Y ABARROTES 'EL PROGRESO'    \n");
        ticket.append("         TICKET OFICIAL DE VENTA          \n");
        ticket.append("==========================================\n");
        ticket.append("Folio  : ").append(folio).append("\n");
        ticket.append("Fecha  : ").append(fecha).append(" ").append(hora).append("\n");
        ticket.append("Cliente: ").append(cliente).append("\n");
        ticket.append("Pago   : ").append(metodo).append("\n");
        ticket.append("------------------------------------------\n");
        for (DetalleVenta item : carritoActual.obtenerTodos()) {
            ticket.append(String.format(Locale.US, "%-2s x %-22s $%8s\n",
                    item.getCantidad(), recortar(item.getNombreProducto(), 22), item.getImporteLinea()));
        }
        ticket.append("------------------------------------------\n");
        ticket.append(String.format(Locale.US, "SUBTOTAL   : $%9.2f\n", subtotal));
        ticket.append(String.format(Locale.US, "DESCUENTO  : -$%8.2f\n", descuento));
        ticket.append(String.format(Locale.US, "IVA (16%%)  : $%9.2f\n", impuestos));
        ticket.append(String.format(Locale.US, "TOTAL MXN  : $%9.2f\n", total));
        ticket.append(String.format(Locale.US, "RECIBIDO   : $%9.2f\n", pagoRecibido));
        ticket.append(String.format(Locale.US, "CAMBIO     : $%9.2f\n", cambio));
        ticket.append("==========================================\n");
        ticket.append("      ¡Gracias por su preferencia!        \n");

        vista.getTxtTicketVenta().setText(ticket.toString());
        carritoActual.obtenerTodos().clear();
        vista.getTxtDescuentoPct().setText("0");
        vista.getTxtPagoRecibido().clear();

        refrescarVistasProductos();
        recalcularTotalesCarrito();
        actualizarIndicadoresInicio();

        String msgAlerta = alertasGeneradas.isEmpty() ? ""
                : "\n\n⚠ Alerta de Bajo Stock activada en:\n• " + String.join("\n• ", alertasGeneradas);
        mostrarAlerta(AlertType.INFORMATION, "Venta Registrada — " + folio,
                String.format(Locale.US, "Cobro exitoso por $%.2f MXN.\nCambio a entregar: $%.2f MXN.%s", total, cambio, msgAlerta));
        Platform.runLater(() -> vista.getTxtEscanerVenta().requestFocus());
    }

    // =========================================================================
    // 6. GESTIÓN DE INVENTARIO (ENTRADAS, SALIDAS, AJUSTES Y STOCK MÍNIMO)
    // =========================================================================

    private void localizarProductoEnInventario() {
        String cod = vista.getTxtCodigoInventario().getText().trim();
        Producto p = buscarProductoPorBarrasOCodigo(cod);
        if (p == null) {
            mostrarAlerta(AlertType.WARNING, "No encontrado", "No existe producto con código o barras: " + cod);
            return;
        }
        vista.getTexistencias().getSelectionModel().select(p);
        vista.getTxtCodigoInventario().setText(p.getCodigoProducto());
        vista.getTxtEditarStockMinimo().setText(p.getStockMinimo());
        vista.getLblInfoProdInventario().setText(
                p.getNombre() + " | Stock Actual: " + p.getStockActual()
                + " | Mínimo: " + p.getStockMinimo() + " [" + p.getAlertaStock() + "]"
        );
    }

    private void registrarMovimientoInventario() {
        String cod = vista.getTxtCodigoInventario().getText().trim();
        Producto p = buscarProductoPorBarrasOCodigo(cod);
        if (p == null) {
            mostrarAlerta(AlertType.WARNING, "Producto requerido", "Escanee o seleccione un producto de la tabla.");
            return;
        }

        int cant;
        try {
            cant = Integer.parseInt(vista.getTxtCantidadMovimiento().getText().trim());
            if (cant < 0) throw new NumberFormatException();
        } catch (NumberFormatException ex) {
            mostrarAlerta(AlertType.WARNING, "Cantidad inválida", "Ingrese un número entero válido (>= 0).");
            return;
        }

        String tipo = vista.getCtipoMovimiento().getSelectionModel().getSelectedItem();
        int stockAnt = p.obtenerStockActualNumerico();
        int stockNuevo = stockAnt;

        if ("Entrada".equalsIgnoreCase(tipo)) {
            if (cant <= 0) {
                mostrarAlerta(AlertType.WARNING, "Cantidad requerida", "La cantidad de Entrada debe ser mayor a 0.");
                return;
            }
            stockNuevo = stockAnt + cant;
        } else if ("Salida".equalsIgnoreCase(tipo)) {
            if (cant <= 0 || cant > stockAnt) {
                mostrarAlerta(AlertType.WARNING, "Salida inválida", "La salida debe ser mayor a 0 y no exceder la existencia actual (" + stockAnt + ").");
                return;
            }
            stockNuevo = stockAnt - cant;
        } else {
            // Ajuste físico directo a nueva existencia
            stockNuevo = cant;
        }

        String motivo = vista.getTxtMotivoMovimiento().getText().trim();
        if (motivo.isEmpty()) {
            motivo = tipo + " manual de inventario en mostrador";
        }

        String idMov = generarFolio("MOV");
        String fecha = LocalDate.now().toString();
        String hora = LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm:ss"));

        MovimientoInventario mov = new MovimientoInventario(
                idMov, p.getCodigoProducto(), tipo, String.valueOf(cant),
                String.valueOf(stockAnt), String.valueOf(stockNuevo), motivo, fecha, hora, "Encargado Almacén"
        );

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(con.getConexion());
        bd.modificar("Productos", "StockActual", String.valueOf(stockNuevo), "CodigoProducto = '" + p.getCodigoProducto() + "'");
        bd.insertar("MovimientosInventario",
                "IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable",
                mov.aArregloSQL());
        con.cerrarConexion();

        p.setStockActual(String.valueOf(stockNuevo));
        listaproductos.modificar(p);
        listamovimientos.agregar(mov);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);

        vista.getTxtMotivoMovimiento().clear();
        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        vista.getTexistencias().getSelectionModel().select(p);

        if (p.tieneBajoStock()) {
            mostrarAlerta(AlertType.WARNING, "Alerta de Inventario Bajo",
                    "Movimiento registrado, pero '" + p.getNombre() + "' quedó en nivel crítico (" + stockNuevo + " <= mín " + p.getStockMinimo() + ").");
        } else {
            mostrarAlerta(AlertType.INFORMATION, "Inventario Actualizado",
                    tipo + " registrada correctamente. Nuevo stock de " + p.getNombre() + ": " + stockNuevo + " unidades.");
        }
    }

    private void actualizarStockMinimoProducto() {
        Producto p = buscarProductoPorBarrasOCodigo(vista.getTxtCodigoInventario().getText().trim());
        if (p == null) return;
        int nuevoMin;
        try {
            nuevoMin = Integer.parseInt(vista.getTxtEditarStockMinimo().getText().trim());
            if (nuevoMin < 0) throw new NumberFormatException();
        } catch (NumberFormatException ex) {
            mostrarAlerta(AlertType.WARNING, "Valor inválido", "Ingrese un stock mínimo entero >= 0.");
            return;
        }

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        new BaseDatos(con.getConexion()).modificar("Productos", "StockMinimo", String.valueOf(nuevoMin),
                "CodigoProducto = '" + p.getCodigoProducto() + "'");
        con.cerrarConexion();

        p.setStockMinimo(String.valueOf(nuevoMin));
        listaproductos.modificar(p);
        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        mostrarAlerta(AlertType.INFORMATION, "Stock Mínimo Actualizado",
                "Nuevo umbral de alerta para '" + p.getNombre() + "': " + nuevoMin + " unidades.");
    }

    // =========================================================================
    // 7. GESTIÓN DE DEVOLUCIONES (PARCIALES Y TOTALES + REINGRESO STOCK)
    // =========================================================================

    private void buscarVentaParaDevolucion() {
        String filtro = vista.getTxtBuscarFolioDev().getText().trim();
        if (filtro.isEmpty()) return;
        for (Venta v : listaventas.obtenerTodos()) {
            if (v.getFolioVenta().toLowerCase().contains(filtro.toLowerCase())) {
                vista.getTventasDev().getSelectionModel().select(v);
                vista.getTventasDev().scrollTo(v);
                return;
            }
        }
        mostrarAlerta(AlertType.WARNING, "Venta no localizada", "No se encontró el folio de venta: " + filtro);
    }

    private void cargarDetallesDeVentaParaDevolucion(Venta venta) {
        detallesDeVentaSeleccionada.obtenerTodos().clear();
        if (venta == null) return;
        for (DetalleVenta dv : listadetallesventa.obtenerTodos()) {
            if (dv.getFolioVenta().equalsIgnoreCase(venta.getFolioVenta())) {
                detallesDeVentaSeleccionada.agregar(dv);
            }
        }
        if (!detallesDeVentaSeleccionada.obtenerTodos().isEmpty()) {
            vista.getTdetalleVentaDev().getSelectionModel().selectFirst();
        }
    }

    private void procesarDevolucionParcial() {
        Venta venta = vista.getTventasDev().getSelectionModel().getSelectedItem();
        DetalleVenta linea = vista.getTdetalleVentaDev().getSelectionModel().getSelectedItem();
        if (venta == null || linea == null) {
            mostrarAlerta(AlertType.WARNING, "Seleccione venta y artículo",
                    "Seleccione primero el ticket de venta y el renglón del producto a devolver parcialmente.");
            return;
        }

        int disp = linea.obtenerDisponibleDevolver();
        if (disp <= 0) {
            mostrarAlerta(AlertType.WARNING, "Sin unidades disponibles", "Este renglón ya fue devuelto en su totalidad.");
            return;
        }

        int cantDev;
        try {
            cantDev = Integer.parseInt(vista.getTxtCantDevolver().getText().trim());
            if (cantDev <= 0 || cantDev > disp) throw new NumberFormatException();
        } catch (NumberFormatException ex) {
            mostrarAlerta(AlertType.WARNING, "Cantidad inválida", "Ingrese una cantidad entre 1 y " + disp + ".");
            return;
        }

        Map<DetalleVenta, Integer> mapaDevolver = new HashMap<>();
        mapaDevolver.put(linea, cantDev);
        ejecutarDevolucionTransaccional(venta, mapaDevolver, "Parcial");
    }

    private void procesarDevolucionTotal() {
        Venta venta = vista.getTventasDev().getSelectionModel().getSelectedItem();
        if (venta == null) {
            mostrarAlerta(AlertType.WARNING, "Seleccione una venta", "Seleccione un ticket en la tabla de ventas.");
            return;
        }

        Map<DetalleVenta, Integer> mapaDevolver = new HashMap<>();
        for (DetalleVenta dv : detallesDeVentaSeleccionada.obtenerTodos()) {
            if (dv.obtenerDisponibleDevolver() > 0) {
                mapaDevolver.put(dv, dv.obtenerDisponibleDevolver());
            }
        }

        if (mapaDevolver.isEmpty()) {
            mostrarAlerta(AlertType.INFORMATION, "Venta ya devuelta", "Todas las unidades de esta venta ya fueron devueltas previamente.");
            return;
        }

        ejecutarDevolucionTransaccional(venta, mapaDevolver, "Total");
    }

    private void ejecutarDevolucionTransaccional(Venta venta, Map<DetalleVenta, Integer> articulosADevolver, String tipoSolicitado) {
        String motivo = vista.getTxtMotivoDev().getText().trim();
        if (motivo.isEmpty()) {
            motivo = "Devolución autorizada en mostrador";
        }

        String folioDev = generarFolio("DEV");
        String fecha = LocalDate.now().toString();
        String hora = LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm:ss"));

        double montoTotalReembolso = 0.0;
        List<DetalleDevolucion> detallesGenerados = new ArrayList<>();
        int idx = 1;

        ConexionBD con = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(con.getConexion());

        for (Map.Entry<DetalleVenta, Integer> entry : articulosADevolver.entrySet()) {
            DetalleVenta dv = entry.getKey();
            int cantDev = entry.getValue();

            double unitarioRealConIvaYDesc = dv.obtenerImporteLineaNumerico() / Math.max(1, dv.obtenerCantidadNumerica());
            double montoRenglon = unitarioRealConIvaYDesc * cantDev;
            montoTotalReembolso += montoRenglon;

            int acumulada = dv.obtenerCantidadDevueltaNumerica() + cantDev;
            dv.setCantidadDevuelta(String.valueOf(acumulada));
            bd.modificar("DetalleVentas", "CantidadDevuelta", String.valueOf(acumulada),
                    "IdDetalleVenta = '" + dv.getIdDetalleVenta() + "'");

            // Actualizar existencias automáticamente en Productos + MovimientosInventario
            Producto prod = buscarProductoExactoPorId(dv.getCodigoProducto());
            if (prod != null) {
                int stockAnt = prod.obtenerStockActualNumerico();
                int stockNvo = stockAnt + cantDev;
                prod.setStockActual(String.valueOf(stockNvo));
                bd.modificar("Productos", "StockActual", String.valueOf(stockNvo),
                        "CodigoProducto = '" + prod.getCodigoProducto() + "'");
                listaproductos.modificar(prod);

                MovimientoInventario mov = new MovimientoInventario(
                        generarFolio("MOV") + idx, prod.getCodigoProducto(), "Entrada",
                        String.valueOf(cantDev), String.valueOf(stockAnt), String.valueOf(stockNvo),
                        "Reingreso automático por devolución " + folioDev, fecha, hora, "Caja Devoluciones"
                );
                bd.insertar("MovimientosInventario",
                        "IdMovimiento, CodigoProducto, TipoMovimiento, Cantidad, StockAnterior, StockNuevo, Motivo, Fecha, Hora, Responsable",
                        mov.aArregloSQL());
                listamovimientos.agregar(mov);
            }

            DetalleDevolucion detDev = new DetalleDevolucion(
                    folioDev + "-" + String.format("%02d", idx++),
                    folioDev, dv.getCodigoProducto(), dv.getNombreProducto(),
                    String.valueOf(cantDev),
                    String.format(Locale.US, "%.2f", unitarioRealConIvaYDesc),
                    String.format(Locale.US, "%.2f", montoRenglon)
            );
            detallesGenerados.add(detDev);
        }

        // Determinar si tras la operación toda la venta quedó devuelta
        boolean quedaAlgo = false;
        for (DetalleVenta dv : detallesDeVentaSeleccionada.obtenerTodos()) {
            if (dv.obtenerDisponibleDevolver() > 0) {
                quedaAlgo = true;
                break;
            }
        }
        String nuevoEstadoVenta = quedaAlgo ? "Devuelta Parcial" : "Devuelta Total";
        String tipoFinal = quedaAlgo ? "Parcial" : tipoSolicitado;

        Devolucion dev = new Devolucion(
                folioDev, venta.getFolioVenta(), fecha, hora, tipoFinal, motivo,
                String.format(Locale.US, "%.2f", montoTotalReembolso), "Supervisor Turno", "Aplicada"
        );

        bd.insertar("Devoluciones",
                "FolioDevolucion, FolioVenta, Fecha, Hora, TipoDevolucion, Motivo, TotalReembolsado, AutorizadoPor, Estado",
                dev.aArregloSQL());
        for (DetalleDevolucion dd : detallesGenerados) {
            bd.insertar("DetalleDevoluciones",
                    "IdDetalleDevolucion, FolioDevolucion, CodigoProducto, NombreProducto, CantidadDevuelta, PrecioUnitario, MontoReembolsado",
                    dd.aArregloSQL());
            listadetallesdevolucion.agregar(dd);
        }
        bd.modificar("Ventas", "Estado", nuevoEstadoVenta, "FolioVenta = '" + venta.getFolioVenta() + "'");
        con.cerrarConexion();

        venta.setEstado(nuevoEstadoVenta);
        listaventas.modificar(venta);
        listadevoluciones.agregar(dev);
        GestorBaseDatosPOS.exportarRespaldoProductosSQL(listaproductos);

        vista.getTventasDev().refresh();
        vista.getTdetalleVentaDev().refresh();
        vista.getTdevoluciones().getSelectionModel().select(dev);
        mostrarComprobanteDevolucion(dev);
        refrescarVistasProductos();
        actualizarIndicadoresInicio();
        vista.getTxtMotivoDev().clear();

        mostrarAlerta(AlertType.INFORMATION, "Devolución Aplicada — " + folioDev,
                String.format(Locale.US, "Se reembolsaron $%.2f MXN y se reintegraron automáticamente las existencias al inventario.", montoTotalReembolso));
    }

    private void mostrarComprobanteDevolucion(Devolucion dev) {
        StringBuilder sb = new StringBuilder();
        sb.append("==========================================\n");
        sb.append("   MINISÚPER Y ABARROTES 'EL PROGRESO'    \n");
        sb.append("     COMPROBANTE OFICIAL DE DEVOLUCIÓN    \n");
        sb.append("==========================================\n");
        sb.append("Folio Devolución : ").append(dev.getFolioDevolucion()).append("\n");
        sb.append("Ticket Origen    : ").append(dev.getFolioVenta()).append("\n");
        sb.append("Fecha / Hora     : ").append(dev.getFecha()).append(" ").append(dev.getHora()).append("\n");
        sb.append("Modalidad        : ").append(dev.getTipoDevolucion()).append("\n");
        sb.append("Motivo           : ").append(dev.getMotivo()).append("\n");
        sb.append("------------------------------------------\n");
        for (DetalleDevolucion dd : listadetallesdevolucion.obtenerTodos()) {
            if (dd.getFolioDevolucion().equalsIgnoreCase(dev.getFolioDevolucion())) {
                sb.append(String.format(Locale.US, "%-2s u. %-21s $%8s\n",
                        dd.getCantidadDevuelta(), recortar(dd.getNombreProducto(), 21), dd.getMontoReembolsado()));
            }
        }
        sb.append("------------------------------------------\n");
        sb.append("REEMBOLSO TOTAL  : $").append(dev.getTotalReembolsado()).append(" MXN\n");
        sb.append("STOCK INVENTARIO : REINTEGRADO AUTOMÁTICO\n");
        sb.append("==========================================");
        vista.getTxtComprobanteDev().setText(sb.toString());
    }

    // =========================================================================
    // 8. JASPERREPORTS (.JRXML) — VISTA PREVIA Y EXPORTACIÓN A PDF
    // =========================================================================

    private void generarVistaPreviaJasper() {
        ReporteJasperBase reporte = vista.getCreporteJasper().getSelectionModel().getSelectedItem();
        if (reporte == null) return;

        LocalDate fIni = vista.getDpFechaInicioRep().getValue() != null ? vista.getDpFechaInicioRep().getValue() : LocalDate.now().minusMonths(1);
        LocalDate fFin = vista.getDpFechaFinRep().getValue() != null ? vista.getDpFechaFinRep().getValue() : LocalDate.now();

        String selCat = vista.getCfiltroCatRep().getSelectionModel().getSelectedItem();
        String idCat = (selCat == null || selCat.equals("TODAS")) ? "TODAS" : selCat.split(" - ")[0].trim();

        String selSub = vista.getCfiltroSubRep().getSelectionModel().getSelectedItem();
        String idSub = (selSub == null || selSub.equals("TODAS")) ? "TODAS" : selSub.split(" - ")[0].trim();

        Map<String, Object> parametros = new HashMap<>();
        parametros.put("FECHA_DIA", fIni.toString());
        parametros.put("FECHA_INICIO", fIni.toString());
        parametros.put("FECHA_FIN", fFin.toString());
        parametros.put("ID_CATEGORIA", idCat);
        parametros.put("ID_SUBCATEGORIA", idSub);
        parametros.put("FILTRO_TEXTO",
                "Periodo: " + fIni + " al " + fFin + "  |  Categoría: " + idCat + "  |  Subcategoría: " + idSub);

        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        try {
            documentoJasperActual = reporte.generarDocumento(conexion.getConexion(), parametros);
            reporteJasperActual = reporte;
            paginaActualReporte = 0;
            actualizarImagenPaginaReporte();
        } catch (Exception ex) {
            ex.printStackTrace();
            mostrarAlerta(AlertType.ERROR, "Error en JasperReports",
                    "No fue posible compilar o llenar el reporte .jrxml:\n" + ex.getMessage());
        } finally {
            conexion.cerrarConexion();
        }
    }

    private void actualizarImagenPaginaReporte() {
        if (documentoJasperActual == null || reporteJasperActual == null
                || documentoJasperActual.getPages() == null || documentoJasperActual.getPages().isEmpty()) {
            vista.getLblEstadoPaginaRep().setText("Reporte sin páginas para mostrar.");
            return;
        }
        try {
            int totalPaginas = documentoJasperActual.getPages().size();
            paginaActualReporte = Math.max(0, Math.min(paginaActualReporte, totalPaginas - 1));
            Image img = reporteJasperActual.renderizarPaginaVistaPrevia(documentoJasperActual, paginaActualReporte, zoomActualReporte);
            vista.getImgVistaPreviaReporte().setImage(img);
            vista.getLblEstadoPaginaRep().setText(
                    reporteJasperActual.getTituloReporte() + "  —  Página " + (paginaActualReporte + 1) + " de " + totalPaginas
                    + String.format(Locale.US, " (Zoom %.0f%%)", zoomActualReporte * 100)
            );
        } catch (Exception e) {
            mostrarAlerta(AlertType.ERROR, "Error al renderizar página", e.getMessage());
        }
    }

    private void cambiarPaginaReporte(int delta) {
        if (documentoJasperActual == null || documentoJasperActual.getPages() == null) return;
        int nueva = paginaActualReporte + delta;
        if (nueva >= 0 && nueva < documentoJasperActual.getPages().size()) {
            paginaActualReporte = nueva;
            actualizarImagenPaginaReporte();
        }
    }

    private void cambiarZoomReporte(float delta) {
        zoomActualReporte = Math.max(0.8f, Math.min(2.4f, zoomActualReporte + delta));
        actualizarImagenPaginaReporte();
    }

    private void exportarReporteActualAPdf() {
        if (documentoJasperActual == null || reporteJasperActual == null) {
            generarVistaPreviaJasper();
        }
        if (documentoJasperActual == null || reporteJasperActual == null) {
            return;
        }

        File carpetaPdf = new File("reportes_pdf");
        carpetaPdf.mkdirs();

        FileChooser fc = new FileChooser();
        fc.setTitle("Exportar Reporte JasperReports a PDF");
        fc.setInitialDirectory(carpetaPdf);
        String nombreSugerido = reporteJasperActual.getArchivoJrxml().replace(".jrxml", "")
                + "_" + LocalDate.now() + ".pdf";
        fc.setInitialFileName(nombreSugerido);
        fc.getExtensionFilters().add(new FileChooser.ExtensionFilter("Documento PDF (*.pdf)", "*.pdf"));

        File destino = fc.showSaveDialog(vista.getBtnExportarPdfReporte().getScene().getWindow());
        if (destino != null) {
            try {
                reporteJasperActual.exportarAPdf(documentoJasperActual, destino.getAbsolutePath());
                mostrarAlerta(AlertType.INFORMATION, "PDF Exportado Correctamente",
                        "Reporte exportado con éxito en:\n" + destino.getAbsolutePath());
            } catch (Exception ex) {
                mostrarAlerta(AlertType.ERROR, "Error al exportar PDF", ex.getMessage());
            }
        }
    }

    // =========================================================================
    // 9. INTELIGENCIA ARTIFICIAL Y MÉTODOS DE APOYO
    // =========================================================================

    private void ejecutarChatEmpresarialIA() {
        String pregunta = vista.getTxtPreguntaIA().getText().trim();
        String apiKey = vista.getTxtApiKeyGemini().getText();
        String respuesta = servicioIA.responderConsultaEmpresarial(pregunta, apiKey);
        vista.getTxtSalidaIA().setText("PREGUNTA: " + pregunta + "\n\n" + respuesta);
        vista.getTxtPreguntaIA().clear();
    }

    private void refrescarVistasProductos() {
        filtrarCatalogoVenta();
        filtrarTablaProductos();
        filtrarTablaExistencias();
        vista.getLblContadorCatalogo().setText(
                "Catálogo: " + listaproductos.cantidad() + " productos | " + listacategorias.cantidad() + " categorías"
        );
    }

    private void filtrarCatalogoVenta() {
        catalogoVentaFiltrado.obtenerTodos().clear();
        String selCat = vista.getCfiltroCatVenta().getSelectionModel().getSelectedItem();
        String idCat = (selCat == null || selCat.startsWith("Todas")) ? "" : selCat.split(" - ")[0].trim();
        String texto = vista.getTxtBuscarProdVenta().getText() != null
                ? vista.getTxtBuscarProdVenta().getText().trim().toLowerCase() : "";

        for (Producto p : listaproductos.obtenerTodos()) {
            if (!p.estaActivo()) continue;
            if (!idCat.isEmpty() && !p.getIdCategoria().equalsIgnoreCase(idCat)) continue;
            if (!texto.isEmpty()
                    && !p.getNombre().toLowerCase().contains(texto)
                    && !p.getCodigoBarras().toLowerCase().contains(texto)
                    && !p.getCodigoProducto().toLowerCase().contains(texto)) {
                continue;
            }
            catalogoVentaFiltrado.agregar(p);
        }
    }

    private void filtrarTablaProductos() {
        productosTablaFiltrada.obtenerTodos().clear();
        String selCat = vista.getCfiltroCatProd().getSelectionModel().getSelectedItem();
        String idCat = (selCat == null || selCat.startsWith("Todas")) ? "" : selCat.split(" - ")[0].trim();
        String estFiltro = vista.getCfiltroEstadoProd().getSelectionModel().getSelectedItem();
        String texto = vista.getTxtBuscarProdCatalogo().getText() != null
                ? vista.getTxtBuscarProdCatalogo().getText().trim().toLowerCase() : "";

        for (Producto p : listaproductos.obtenerTodos()) {
            if ("Solo Activos".equals(estFiltro) && !p.estaActivo()) continue;
            if ("Inactivos (Baja Lógica)".equals(estFiltro) && p.estaActivo()) continue;
            if (!idCat.isEmpty() && !p.getIdCategoria().equalsIgnoreCase(idCat)) continue;
            if (!texto.isEmpty()
                    && !p.getNombre().toLowerCase().contains(texto)
                    && !p.getCodigoBarras().toLowerCase().contains(texto)
                    && !p.getCodigoProducto().toLowerCase().contains(texto)) {
                continue;
            }
            productosTablaFiltrada.agregar(p);
        }
    }

    private void filtrarTablaExistencias() {
        existenciasFiltradas.obtenerTodos().clear();
        String modo = vista.getCfiltroExistencias().getSelectionModel().getSelectedItem();
        boolean soloBajoStock = modo != null && modo.contains("Bajo Stock");

        for (Producto p : listaproductos.obtenerTodos()) {
            if (!p.estaActivo()) continue;
            if (soloBajoStock && !p.tieneBajoStock()) continue;
            existenciasFiltradas.agregar(p);
        }
    }

    private void actualizarIndicadoresInicio() {
        int activos = 0;
        int bajoStock = 0;
        for (Producto p : listaproductos.obtenerTodos()) {
            if (p.estaActivo()) {
                activos++;
                if (p.tieneBajoStock()) bajoStock++;
            }
        }

        String hoy = LocalDate.now().toString();
        double ventasHoy = 0.0;
        double ventasBrutas = 0.0;
        for (Venta v : listaventas.obtenerTodos()) {
            ventasBrutas += v.calcularMontoTotal();
            if (hoy.equals(v.getFecha())) {
                ventasHoy += v.calcularMontoTotal();
            }
        }
        double devuelto = 0.0;
        for (Devolucion d : listadevoluciones.obtenerTodos()) {
            devuelto += d.calcularMontoTotal();
        }

        vista.getLblKpiProductos().setText(activos + " Activos");
        vista.getLblKpiAlertasStock().setText(bajoStock + " Críticos");
        vista.getLblKpiVentasHoy().setText(String.format(Locale.US, "$%.2f MXN", ventasHoy));
        vista.getLblKpiIngresosNetos().setText(String.format(Locale.US, "$%.2f MXN", ventasBrutas - devuelto));
    }

    private Producto buscarProductoPorBarrasOCodigo(String entrada) {
        if (entrada == null || entrada.isBlank()) return null;
        for (Producto p : listaproductos.obtenerTodos()) {
            if (p.getCodigoBarras().equalsIgnoreCase(entrada) || p.getCodigoProducto().equalsIgnoreCase(entrada)) {
                return p;
            }
        }
        return null;
    }

    private Producto buscarProductoExactoPorId(String id) {
        if (id == null || id.isBlank()) return null;
        for (Producto p : listaproductos.obtenerTodos()) {
            if (p.getCodigoProducto().equalsIgnoreCase(id)) {
                return p;
            }
        }
        return null;
    }

    private String generarSiguienteCodigoProducto() {
        int max = 0;
        for (Producto p : listaproductos.obtenerTodos()) {
            String c = p.getCodigoProducto().replace("PROD-", "").trim();
            try {
                max = Math.max(max, Integer.parseInt(c));
            } catch (Exception ignore) {
            }
        }
        return String.format("PROD-%04d", max + 1);
    }

    private String generarFolio(String prefijo) {
        return prefijo + "-" + (System.currentTimeMillis() % 1000000);
    }

    private void cargarImagenSegura(javafx.scene.image.ImageView visor, String ruta) {
        try {
            File f = (ruta != null && !ruta.isBlank()) ? new File(ruta) : new File("imagenes/productos/sin_imagen.png");
            if (!f.exists()) {
                GeneradorImagenProducto.asegurarImagenesBase();
                f = new File("imagenes/productos/sin_imagen.png");
            }
            if (f.exists()) {
                visor.setImage(new Image(f.toURI().toString(), false));
            }
        } catch (Exception ignore) {
        }
    }

    private String recortar(String txt, int max) {
        if (txt == null) return "";
        return txt.length() <= max ? txt : txt.substring(0, max);
    }

    private void mostrarAlerta(AlertType tipo, String titulo, String mensaje) {
        Alert a = new Alert(tipo);
        a.setTitle(titulo);
        a.setHeaderText(null);
        a.setContentText(mensaje);
        a.showAndWait();
    }
}
