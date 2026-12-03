package Principal.SistemaPuntoVentaPOS.Controlador;

import Principal.SistemaPuntoVentaPOS.Modelo.Categoria;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleVenta;
import Principal.SistemaPuntoVentaPOS.Modelo.Devolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.MovimientoInventario;
import Principal.SistemaPuntoVentaPOS.Modelo.Producto;
import Principal.SistemaPuntoVentaPOS.Modelo.ReporteJasperBase;
import Principal.SistemaPuntoVentaPOS.Modelo.Subcategoria;
import Principal.SistemaPuntoVentaPOS.Modelo.UsuarioPOS;
import Principal.SistemaPuntoVentaPOS.Modelo.Venta;
import javafx.fxml.FXML;
import javafx.scene.control.Button;
import javafx.scene.control.CheckBox;
import javafx.scene.control.ComboBox;
import javafx.scene.control.DatePicker;
import javafx.scene.control.Label;
import javafx.scene.control.PasswordField;
import javafx.scene.control.Tab;
import javafx.scene.control.TabPane;
import javafx.scene.control.TableColumn;
import javafx.scene.control.TableView;
import javafx.scene.control.TextArea;
import javafx.scene.control.TextField;
import javafx.scene.image.ImageView;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.HBox;
import javafx.scene.layout.StackPane;
import javafx.scene.layout.VBox;

public class Cvista {

    // Barra superior y menú de módulos
    @FXML private BorderPane rootPrincipal;
    @FXML private Label lblNombreTiendaHeader;
    @FXML private Label lblUsuarioActivo;
    @FXML private Label lblEstadoBD;
    @FXML private Label lblContadorCatalogo;
    @FXML private Button btnCambiarPaletaRapido;
    @FXML private Button btnCerrarSesion;
    @FXML private Label lblFechaHora;
    @FXML private HBox cintaModulos;
    @FXML private HBox barraInferior;
    @FXML private Label lblAtajosBarra;
    @FXML private Button btnMenuInicio;
    @FXML private Button btnMenuVentas;
    @FXML private Button btnMenuProductos;
    @FXML private Button btnMenuInventario;
    @FXML private Button btnMenuDevoluciones;
    @FXML private Button btnMenuReportes;
    @FXML private Button btnMenuIA;
    @FXML private Button btnMenuAdmin;

    // -1. Asistente de Configuración Inicial (Primera vez)
    @FXML private StackPane paneSetupInicial;
    @FXML private TextField txtSetupNombreTienda;
    @FXML private TextField txtSetupFondoInicial;
    @FXML private TextField txtSetupComisionTarjeta;
    @FXML private TextField txtSetupAdminNombre;
    @FXML private TextField txtSetupAdminUsuario;
    @FXML private PasswordField txtSetupAdminClave;
    @FXML private PasswordField txtSetupAdminConfirmar;
    @FXML private TextField txtSetupCajeroNombre;
    @FXML private TextField txtSetupCajeroUsuario;
    @FXML private PasswordField txtSetupCajeroClave;
    @FXML private CheckBox chkSetupCajBajaProd;
    @FXML private CheckBox chkSetupCajFondoCaja;
    @FXML private Button btnSetupAgregarCajero;
    @FXML private Button btnSetupQuitarCajero;
    @FXML private TableView<UsuarioPOS> TsetupCajeros;
    @FXML private TableColumn<UsuarioPOS, String> colScUsuario;
    @FXML private TableColumn<UsuarioPOS, String> colScNombre;
    @FXML private TableColumn<UsuarioPOS, String> colScPermisos;
    @FXML private Label lblMensajeSetup;
    @FXML private Button btnSetupFinalizar;

    // 0. Menú de Inicio / Login
    @FXML private StackPane paneLogin;
    @FXML private Label lblNombreTiendaLogin;
    @FXML private ComboBox<UsuarioPOS> CusuarioLogin;
    @FXML private TextField txtUsuarioLogin;
    @FXML private PasswordField txtClaveLogin;
    @FXML private Label lblMensajeLogin;
    @FXML private Label lblHintLogin;
    @FXML private Button btnIniciarSesion;

    // Paneles principales
    @FXML private VBox paneInicio;
    @FXML private VBox paneVentas;
    @FXML private VBox paneProductos;
    @FXML private VBox paneInventario;
    @FXML private VBox paneDevoluciones;
    @FXML private VBox paneReportes;
    @FXML private VBox paneIA;
    @FXML private VBox paneAdmin;

    // 1. Inicio / Corte del Día y Dashboard
    @FXML private Label lblCorteCajeroTurno;
    @FXML private TextField txtFondoCajaInicial;
    @FXML private Button btnActualizarCorte;
    @FXML private Button btnGenerarCorteTurno;
    @FXML private Label lblKpiProductos;
    @FXML private Label lblKpiAlertasStock;
    @FXML private Label lblKpiVentasHoy;
    @FXML private Label lblKpiIngresosNetos;
    @FXML private Label lblCorteTicketsHoy;
    @FXML private Label lblCorteFondoCaja;
    @FXML private Label lblCorteEfectivo;
    @FXML private Label lblCorteTarjeta;
    @FXML private Label lblCorteTransferencia;
    @FXML private Label lblCorteDevoluciones;
    @FXML private Label lblCorteEfectivoCaja;
    @FXML private Label lblCorteNetoCaja;
    @FXML private TableView<Venta> TventasCorte;
    @FXML private TableColumn<Venta, String> colVcFolio;
    @FXML private TableColumn<Venta, String> colVcHora;
    @FXML private TableColumn<Venta, String> colVcCajero;
    @FXML private TableColumn<Venta, String> colVcCliente;
    @FXML private TableColumn<Venta, String> colVcPago;
    @FXML private TableColumn<Venta, String> colVcTotal;
    @FXML private TableColumn<Venta, String> colVcEstado;
    @FXML private TextArea txtResumenCorte;
    @FXML private Button btnAccesoVentas;
    @FXML private Button btnAccesoProductos;
    @FXML private Button btnAccesoInventario;
    @FXML private Button btnAccesoDevoluciones;
    @FXML private Button btnAccesoReportes;
    @FXML private Button btnAccesoIA;
    @FXML private Button btnAccesoAdmin;

    // 2. Punto de Venta (Caja POS)
    @FXML private TextField txtEscanerVenta;
    @FXML private TextField txtCantidadVenta;
    @FXML private Button btnEscanearAgregarVenta;
    @FXML private Button btnF10BuscarVenta;
    @FXML private Button btnF9DescuentoVenta;
    @FXML private Label lblArticulosCarrito;
    @FXML private TabPane tabPaneDerechaVenta;
    @FXML private Tab tabCatalogoVenta;
    @FXML private Tab tabTicketVenta;
    @FXML private ComboBox<String> CfiltroCatVenta;
    @FXML private TextField txtBuscarProdVenta;
    @FXML private Button btnBuscarProdVenta;
    @FXML private Button btnAgregarSeleccionadoVenta;
    @FXML private TableView<Producto> TcatalogoVenta;
    @FXML private TableColumn<Producto, String> colVtaCod;
    @FXML private TableColumn<Producto, String> colVtaBarras;
    @FXML private TableColumn<Producto, String> colVtaNombre;
    @FXML private TableColumn<Producto, String> colVtaPrecio;
    @FXML private TableColumn<Producto, String> colVtaStock;
    @FXML private ImageView imgPreviewVenta;
    @FXML private Label lblDetalleProdVenta;
    @FXML private Label lblSugerenciaIAVenta;
    @FXML private TableView<DetalleVenta> Tcarrito;
    @FXML private TableColumn<DetalleVenta, String> colCarCodigo;
    @FXML private TableColumn<DetalleVenta, String> colCarProducto;
    @FXML private TableColumn<DetalleVenta, String> colCarCant;
    @FXML private TableColumn<DetalleVenta, String> colCarPrecio;
    @FXML private TableColumn<DetalleVenta, String> colCarImporte;
    @FXML private Button btnMasCantCarrito;
    @FXML private Button btnMenosCantCarrito;
    @FXML private Button btnQuitarCarrito;
    @FXML private Button btnVaciarCarrito;
    @FXML private TextField txtClienteVenta;
    @FXML private ComboBox<String> CmetodoPago;
    @FXML private TextField txtDescuentoPct;
    @FXML private TextField txtPagoRecibido;
    @FXML private Label lblSubtotalVenta;
    @FXML private Label lblDescuentoVenta;
    @FXML private Label lblImpuestosVenta;
    @FXML private Label lblTotalVenta;
    @FXML private Label lblCambioVenta;
    @FXML private Button btnPagoExacto;
    @FXML private Button btnPago50;
    @FXML private Button btnPago100;
    @FXML private Button btnPago200;
    @FXML private Button btnPago500;
    @FXML private Button btnCobrarVenta;
    @FXML private TextArea txtTicketVenta;
    @FXML private Button btnImprimirTicketVenta;
    @FXML private Button btnImprimirDev;
    @FXML private Button btnImprimirCorte;

    // 3. Productos (Escáner) + Categorías + Subcategorías
    @FXML private TextField txtCodigoBarrasProd;
    @FXML private Button btnLeerCodigoBarras;
    @FXML private Label lblEstadoEscaner;
    @FXML private TextField txtCodigoProducto;
    @FXML private TextField txtNombreProducto;
    @FXML private TextField txtDescProducto;
    @FXML private ComboBox<Categoria> CcategoriaProducto;
    @FXML private ComboBox<Subcategoria> CsubcategoriaProducto;
    @FXML private ComboBox<String> CunidadProducto;
    @FXML private TextField txtPrecioCompra;
    @FXML private TextField txtPrecioVenta;
    @FXML private TextField txtStockInicial;
    @FXML private TextField txtStockMinimo;
    @FXML private ImageView imgProductoForm;
    @FXML private Label lblRutaImagenProd;
    @FXML private Button btnElegirImagen;
    @FXML private Button btnGuardarProducto;
    @FXML private Button btnModificarProducto;
    @FXML private Button btnBajaProducto;
    @FXML private Button btnLimpiarProducto;
    @FXML private ComboBox<String> CfiltroCatProd;
    @FXML private ComboBox<String> CfiltroEstadoProd;
    @FXML private TextField txtBuscarProdCatalogo;
    @FXML private Button btnBuscarProdCatalogo;
    @FXML private TableView<Producto> Tproductos;
    @FXML private TableColumn<Producto, String> colProdCod;
    @FXML private TableColumn<Producto, String> colProdBarras;
    @FXML private TableColumn<Producto, String> colProdNom;
    @FXML private TableColumn<Producto, String> colProdCat;
    @FXML private TableColumn<Producto, String> colProdSub;
    @FXML private TableColumn<Producto, String> colProdCompra;
    @FXML private TableColumn<Producto, String> colProdVenta;
    @FXML private TableColumn<Producto, String> colProdStock;
    @FXML private TableColumn<Producto, String> colProdMin;
    @FXML private TableColumn<Producto, String> colProdEstado;

    // Categorías
    @FXML private TextField txtIdCategoria;
    @FXML private TextField txtNombreCategoria;
    @FXML private TextField txtDescCategoria;
    @FXML private TextField txtPasilloCategoria;
    @FXML private Button btnGuardarCategoria;
    @FXML private Button btnModificarCategoria;
    @FXML private Button btnBajaCategoria;
    @FXML private Button btnLimpiarCategoria;
    @FXML private TableView<Categoria> Tcategorias;
    @FXML private TableColumn<Categoria, String> colCatId;
    @FXML private TableColumn<Categoria, String> colCatNom;
    @FXML private TableColumn<Categoria, String> colCatPasillo;
    @FXML private TableColumn<Categoria, String> colCatEstado;

    // Subcategorías
    @FXML private TextField txtIdSubcategoria;
    @FXML private ComboBox<Categoria> CcatPadreSub;
    @FXML private TextField txtNombreSubcategoria;
    @FXML private TextField txtDescSubcategoria;
    @FXML private Button btnGuardarSubcategoria;
    @FXML private Button btnModificarSubcategoria;
    @FXML private Button btnBajaSubcategoria;
    @FXML private Button btnLimpiarSubcategoria;
    @FXML private TableView<Subcategoria> Tsubcategorias;
    @FXML private TableColumn<Subcategoria, String> colSubId;
    @FXML private TableColumn<Subcategoria, String> colSubCat;
    @FXML private TableColumn<Subcategoria, String> colSubNom;
    @FXML private TableColumn<Subcategoria, String> colSubEstado;

    // 4. Inventario y Alertas
    @FXML private TextField txtCodigoInventario;
    @FXML private Button btnBuscarProdInventario;
    @FXML private Label lblInfoProdInventario;
    @FXML private ComboBox<String> CtipoMovimiento;
    @FXML private TextField txtCantidadMovimiento;
    @FXML private TextField txtMotivoMovimiento;
    @FXML private Button btnAplicarMovimiento;
    @FXML private TextField txtEditarStockMinimo;
    @FXML private Button btnGuardarStockMinimo;
    @FXML private ComboBox<String> CfiltroExistencias;
    @FXML private TableView<Producto> Texistencias;
    @FXML private TableColumn<Producto, String> colExCod;
    @FXML private TableColumn<Producto, String> colExBarras;
    @FXML private TableColumn<Producto, String> colExNom;
    @FXML private TableColumn<Producto, String> colExStock;
    @FXML private TableColumn<Producto, String> colExMin;
    @FXML private TableColumn<Producto, String> colExAlerta;
    @FXML private TableView<MovimientoInventario> Tmovimientos;
    @FXML private TableColumn<MovimientoInventario, String> colMovId;
    @FXML private TableColumn<MovimientoInventario, String> colMovFecha;
    @FXML private TableColumn<MovimientoInventario, String> colMovHora;
    @FXML private TableColumn<MovimientoInventario, String> colMovCod;
    @FXML private TableColumn<MovimientoInventario, String> colMovTipo;
    @FXML private TableColumn<MovimientoInventario, String> colMovCant;
    @FXML private TableColumn<MovimientoInventario, String> colMovAnt;
    @FXML private TableColumn<MovimientoInventario, String> colMovNuevo;
    @FXML private TableColumn<MovimientoInventario, String> colMovMotivo;

    // 5. Devoluciones
    @FXML private TextField txtBuscarFolioDev;
    @FXML private Button btnBuscarFolioDev;
    @FXML private TextField txtCantDevolver;
    @FXML private TextField txtMotivoDev;
    @FXML private Button btnProcesarDevParcial;
    @FXML private Button btnProcesarDevTotal;
    @FXML private TableView<Venta> TventasDev;
    @FXML private TableColumn<Venta, String> colVdFolio;
    @FXML private TableColumn<Venta, String> colVdFecha;
    @FXML private TableColumn<Venta, String> colVdCliente;
    @FXML private TableColumn<Venta, String> colVdTotal;
    @FXML private TableColumn<Venta, String> colVdEstado;
    @FXML private TableView<DetalleVenta> TdetalleVentaDev;
    @FXML private TableColumn<DetalleVenta, String> colDvdCod;
    @FXML private TableColumn<DetalleVenta, String> colDvdProd;
    @FXML private TableColumn<DetalleVenta, String> colDvdCant;
    @FXML private TableColumn<DetalleVenta, String> colDvdDevuelta;
    @FXML private TableColumn<DetalleVenta, String> colDvdDisp;
    @FXML private TableColumn<DetalleVenta, String> colDvdImporte;
    @FXML private TableView<Devolucion> Tdevoluciones;
    @FXML private TableColumn<Devolucion, String> colDevFolio;
    @FXML private TableColumn<Devolucion, String> colDevVenta;
    @FXML private TableColumn<Devolucion, String> colDevFecha;
    @FXML private TableColumn<Devolucion, String> colDevTipo;
    @FXML private TableColumn<Devolucion, String> colDevMonto;
    @FXML private TableColumn<Devolucion, String> colDevMotivo;
    @FXML private TextArea txtComprobanteDev;

    // 6. Reportes JasperReports
    @FXML private ComboBox<ReporteJasperBase> CreporteJasper;
    @FXML private DatePicker dpFechaInicioRep;
    @FXML private DatePicker dpFechaFinRep;
    @FXML private ComboBox<String> CfiltroCatRep;
    @FXML private ComboBox<String> CfiltroSubRep;
    @FXML private Button btnVistaPreviaReporte;
    @FXML private Button btnExportarPdfReporte;
    @FXML private Button btnPagAnteriorRep;
    @FXML private Button btnPagSiguienteRep;
    @FXML private Button btnZoomMenosRep;
    @FXML private Button btnZoomMasRep;
    @FXML private Label lblEstadoPaginaRep;
    @FXML private ImageView imgVistaPreviaReporte;

    // 7. Inteligencia Artificial
    @FXML private Button btnIAReabastecimiento;
    @FXML private Button btnIAAnalisisVentas;
    @FXML private Button btnIAResumenEjecutivo;
    @FXML private Button btnIARecomendacion;
    @FXML private PasswordField txtApiKeyGemini;
    @FXML private TextArea txtSalidaIA;
    @FXML private TextField txtPreguntaIA;
    @FXML private Button btnConsultarIA;

    // 8. Administración: Cajeros, Permisos y Paleta de Colores
    @FXML private TextField txtIdUsuario;
    @FXML private ComboBox<String> CrolUsuario;
    @FXML private TextField txtNombreUsuario;
    @FXML private TextField txtLoginUsuario;
    @FXML private PasswordField txtClaveUsuario;
    @FXML private CheckBox chkPermVentas;
    @FXML private CheckBox chkPermDescuento;
    @FXML private CheckBox chkPermProductos;
    @FXML private CheckBox chkPermInventario;
    @FXML private CheckBox chkPermDevoluciones;
    @FXML private CheckBox chkPermReportes;
    @FXML private CheckBox chkPermIA;
    @FXML private CheckBox chkPermCorte;
    @FXML private CheckBox chkPermBajaProductos;
    @FXML private CheckBox chkPermEditarFondoCaja;
    @FXML private CheckBox chkPermAdmin;
    @FXML private Button btnGuardarUsuario;
    @FXML private Button btnModificarUsuario;
    @FXML private Button btnBajaUsuario;
    @FXML private Button btnLimpiarUsuario;
    @FXML private TableView<UsuarioPOS> Tusuarios;
    @FXML private TableColumn<UsuarioPOS, String> colUsrId;
    @FXML private TableColumn<UsuarioPOS, String> colUsrLogin;
    @FXML private TableColumn<UsuarioPOS, String> colUsrNombre;
    @FXML private TableColumn<UsuarioPOS, String> colUsrRol;
    @FXML private TableColumn<UsuarioPOS, String> colUsrPermisos;
    @FXML private TableColumn<UsuarioPOS, String> colUsrEstado;
    @FXML private TextField txtConfigNombreTienda;
    @FXML private Button btnGuardarNombreTienda;
    @FXML private TextField txtConfigComisionTarjeta;
    @FXML private Button btnGuardarComisionTarjeta;
    @FXML private Label lblPaletaActual;
    @FXML private Button btnPaletaEleventa;
    @FXML private Button btnPaletaEsmeralda;
    @FXML private Button btnPaletaOscuro;
    @FXML private Button btnPaletaNaranja;
    @FXML private Button btnPaletaIndigo;

    // Getters
    public BorderPane getRootPrincipal() { return rootPrincipal; }
    public Label getLblNombreTiendaHeader() { return lblNombreTiendaHeader; }
    public Label getLblUsuarioActivo() { return lblUsuarioActivo; }
    public Label getLblEstadoBD() { return lblEstadoBD; }
    public Label getLblContadorCatalogo() { return lblContadorCatalogo; }
    public Button getBtnCambiarPaletaRapido() { return btnCambiarPaletaRapido; }
    public Button getBtnCerrarSesion() { return btnCerrarSesion; }
    public Label getLblFechaHora() { return lblFechaHora; }
    public HBox getCintaModulos() { return cintaModulos; }
    public HBox getBarraInferior() { return barraInferior; }
    public Label getLblAtajosBarra() { return lblAtajosBarra; }
    public Button getBtnMenuInicio() { return btnMenuInicio; }
    public Button getBtnMenuVentas() { return btnMenuVentas; }
    public Button getBtnMenuProductos() { return btnMenuProductos; }
    public Button getBtnMenuInventario() { return btnMenuInventario; }
    public Button getBtnMenuDevoluciones() { return btnMenuDevoluciones; }
    public Button getBtnMenuReportes() { return btnMenuReportes; }
    public Button getBtnMenuIA() { return btnMenuIA; }
    public Button getBtnMenuAdmin() { return btnMenuAdmin; }

    public StackPane getPaneSetupInicial() { return paneSetupInicial; }
    public TextField getTxtSetupNombreTienda() { return txtSetupNombreTienda; }
    public TextField getTxtSetupFondoInicial() { return txtSetupFondoInicial; }
    public TextField getTxtSetupComisionTarjeta() { return txtSetupComisionTarjeta; }
    public TextField getTxtSetupAdminNombre() { return txtSetupAdminNombre; }
    public TextField getTxtSetupAdminUsuario() { return txtSetupAdminUsuario; }
    public PasswordField getTxtSetupAdminClave() { return txtSetupAdminClave; }
    public PasswordField getTxtSetupAdminConfirmar() { return txtSetupAdminConfirmar; }
    public TextField getTxtSetupCajeroNombre() { return txtSetupCajeroNombre; }
    public TextField getTxtSetupCajeroUsuario() { return txtSetupCajeroUsuario; }
    public PasswordField getTxtSetupCajeroClave() { return txtSetupCajeroClave; }
    public CheckBox getChkSetupCajBajaProd() { return chkSetupCajBajaProd; }
    public CheckBox getChkSetupCajFondoCaja() { return chkSetupCajFondoCaja; }
    public Button getBtnSetupAgregarCajero() { return btnSetupAgregarCajero; }
    public Button getBtnSetupQuitarCajero() { return btnSetupQuitarCajero; }
    public TableView<UsuarioPOS> getTsetupCajeros() { return TsetupCajeros; }
    public TableColumn<UsuarioPOS, String> getColScUsuario() { return colScUsuario; }
    public TableColumn<UsuarioPOS, String> getColScNombre() { return colScNombre; }
    public TableColumn<UsuarioPOS, String> getColScPermisos() { return colScPermisos; }
    public Label getLblMensajeSetup() { return lblMensajeSetup; }
    public Button getBtnSetupFinalizar() { return btnSetupFinalizar; }

    public StackPane getPaneLogin() { return paneLogin; }
    public Label getLblNombreTiendaLogin() { return lblNombreTiendaLogin; }
    public ComboBox<UsuarioPOS> getCusuarioLogin() { return CusuarioLogin; }
    public TextField getTxtUsuarioLogin() { return txtUsuarioLogin; }
    public PasswordField getTxtClaveLogin() { return txtClaveLogin; }
    public Label getLblMensajeLogin() { return lblMensajeLogin; }
    public Label getLblHintLogin() { return lblHintLogin; }
    public Button getBtnIniciarSesion() { return btnIniciarSesion; }

    public VBox getPaneInicio() { return paneInicio; }
    public VBox getPaneVentas() { return paneVentas; }
    public VBox getPaneProductos() { return paneProductos; }
    public VBox getPaneInventario() { return paneInventario; }
    public VBox getPaneDevoluciones() { return paneDevoluciones; }
    public VBox getPaneReportes() { return paneReportes; }
    public VBox getPaneIA() { return paneIA; }
    public VBox getPaneAdmin() { return paneAdmin; }

    public Label getLblCorteCajeroTurno() { return lblCorteCajeroTurno; }
    public TextField getTxtFondoCajaInicial() { return txtFondoCajaInicial; }
    public Button getBtnActualizarCorte() { return btnActualizarCorte; }
    public Button getBtnGenerarCorteTurno() { return btnGenerarCorteTurno; }
    public Label getLblKpiProductos() { return lblKpiProductos; }
    public Label getLblKpiAlertasStock() { return lblKpiAlertasStock; }
    public Label getLblKpiVentasHoy() { return lblKpiVentasHoy; }
    public Label getLblKpiIngresosNetos() { return lblKpiIngresosNetos; }
    public Label getLblCorteTicketsHoy() { return lblCorteTicketsHoy; }
    public Label getLblCorteFondoCaja() { return lblCorteFondoCaja; }
    public Label getLblCorteEfectivo() { return lblCorteEfectivo; }
    public Label getLblCorteTarjeta() { return lblCorteTarjeta; }
    public Label getLblCorteTransferencia() { return lblCorteTransferencia; }
    public Label getLblCorteDevoluciones() { return lblCorteDevoluciones; }
    public Label getLblCorteEfectivoCaja() { return lblCorteEfectivoCaja; }
    public Label getLblCorteNetoCaja() { return lblCorteNetoCaja; }
    public TableView<Venta> getTventasCorte() { return TventasCorte; }
    public TableColumn<Venta, String> getColVcFolio() { return colVcFolio; }
    public TableColumn<Venta, String> getColVcHora() { return colVcHora; }
    public TableColumn<Venta, String> getColVcCajero() { return colVcCajero; }
    public TableColumn<Venta, String> getColVcCliente() { return colVcCliente; }
    public TableColumn<Venta, String> getColVcPago() { return colVcPago; }
    public TableColumn<Venta, String> getColVcTotal() { return colVcTotal; }
    public TableColumn<Venta, String> getColVcEstado() { return colVcEstado; }
    public TextArea getTxtResumenCorte() { return txtResumenCorte; }
    public Button getBtnAccesoVentas() { return btnAccesoVentas; }
    public Button getBtnAccesoProductos() { return btnAccesoProductos; }
    public Button getBtnAccesoInventario() { return btnAccesoInventario; }
    public Button getBtnAccesoDevoluciones() { return btnAccesoDevoluciones; }
    public Button getBtnAccesoReportes() { return btnAccesoReportes; }
    public Button getBtnAccesoIA() { return btnAccesoIA; }
    public Button getBtnAccesoAdmin() { return btnAccesoAdmin; }

    public TextField getTxtEscanerVenta() { return txtEscanerVenta; }
    public TextField getTxtCantidadVenta() { return txtCantidadVenta; }
    public Button getBtnEscanearAgregarVenta() { return btnEscanearAgregarVenta; }
    public Button getBtnF10BuscarVenta() { return btnF10BuscarVenta; }
    public Button getBtnF9DescuentoVenta() { return btnF9DescuentoVenta; }
    public Label getLblArticulosCarrito() { return lblArticulosCarrito; }
    public TabPane getTabPaneDerechaVenta() { return tabPaneDerechaVenta; }
    public Tab getTabCatalogoVenta() { return tabCatalogoVenta; }
    public Tab getTabTicketVenta() { return tabTicketVenta; }
    public ComboBox<String> getCfiltroCatVenta() { return CfiltroCatVenta; }
    public TextField getTxtBuscarProdVenta() { return txtBuscarProdVenta; }
    public Button getBtnBuscarProdVenta() { return btnBuscarProdVenta; }
    public Button getBtnAgregarSeleccionadoVenta() { return btnAgregarSeleccionadoVenta; }
    public TableView<Producto> getTcatalogoVenta() { return TcatalogoVenta; }
    public TableColumn<Producto, String> getColVtaCod() { return colVtaCod; }
    public TableColumn<Producto, String> getColVtaBarras() { return colVtaBarras; }
    public TableColumn<Producto, String> getColVtaNombre() { return colVtaNombre; }
    public TableColumn<Producto, String> getColVtaPrecio() { return colVtaPrecio; }
    public TableColumn<Producto, String> getColVtaStock() { return colVtaStock; }
    public ImageView getImgPreviewVenta() { return imgPreviewVenta; }
    public Label getLblDetalleProdVenta() { return lblDetalleProdVenta; }
    public Label getLblSugerenciaIAVenta() { return lblSugerenciaIAVenta; }
    public TableView<DetalleVenta> getTcarrito() { return Tcarrito; }
    public TableColumn<DetalleVenta, String> getColCarCodigo() { return colCarCodigo; }
    public TableColumn<DetalleVenta, String> getColCarProducto() { return colCarProducto; }
    public TableColumn<DetalleVenta, String> getColCarCant() { return colCarCant; }
    public TableColumn<DetalleVenta, String> getColCarPrecio() { return colCarPrecio; }
    public TableColumn<DetalleVenta, String> getColCarImporte() { return colCarImporte; }
    public Button getBtnMasCantCarrito() { return btnMasCantCarrito; }
    public Button getBtnMenosCantCarrito() { return btnMenosCantCarrito; }
    public Button getBtnQuitarCarrito() { return btnQuitarCarrito; }
    public Button getBtnVaciarCarrito() { return btnVaciarCarrito; }
    public TextField getTxtClienteVenta() { return txtClienteVenta; }
    public ComboBox<String> getCmetodoPago() { return CmetodoPago; }
    public TextField getTxtDescuentoPct() { return txtDescuentoPct; }
    public TextField getTxtPagoRecibido() { return txtPagoRecibido; }
    public Label getLblSubtotalVenta() { return lblSubtotalVenta; }
    public Label getLblDescuentoVenta() { return lblDescuentoVenta; }
    public Label getLblImpuestosVenta() { return lblImpuestosVenta; }
    public Label getLblTotalVenta() { return lblTotalVenta; }
    public Label getLblCambioVenta() { return lblCambioVenta; }
    public Button getBtnPagoExacto() { return btnPagoExacto; }
    public Button getBtnPago50() { return btnPago50; }
    public Button getBtnPago100() { return btnPago100; }
    public Button getBtnPago200() { return btnPago200; }
    public Button getBtnPago500() { return btnPago500; }
    public Button getBtnCobrarVenta() { return btnCobrarVenta; }
    public TextArea getTxtTicketVenta() { return txtTicketVenta; }

    public TextField getTxtCodigoBarrasProd() { return txtCodigoBarrasProd; }
    public Button getBtnLeerCodigoBarras() { return btnLeerCodigoBarras; }
    public Label getLblEstadoEscaner() { return lblEstadoEscaner; }
    public TextField getTxtCodigoProducto() { return txtCodigoProducto; }
    public TextField getTxtNombreProducto() { return txtNombreProducto; }
    public TextField getTxtDescProducto() { return txtDescProducto; }
    public ComboBox<Categoria> getCcategoriaProducto() { return CcategoriaProducto; }
    public ComboBox<Subcategoria> getCsubcategoriaProducto() { return CsubcategoriaProducto; }
    public ComboBox<String> getCunidadProducto() { return CunidadProducto; }
    public TextField getTxtPrecioCompra() { return txtPrecioCompra; }
    public TextField getTxtPrecioVenta() { return txtPrecioVenta; }
    public TextField getTxtStockInicial() { return txtStockInicial; }
    public TextField getTxtStockMinimo() { return txtStockMinimo; }
    public ImageView getImgProductoForm() { return imgProductoForm; }
    public Label getLblRutaImagenProd() { return lblRutaImagenProd; }
    public Button getBtnElegirImagen() { return btnElegirImagen; }
    public Button getBtnGuardarProducto() { return btnGuardarProducto; }
    public Button getBtnModificarProducto() { return btnModificarProducto; }
    public Button getBtnBajaProducto() { return btnBajaProducto; }
    public Button getBtnLimpiarProducto() { return btnLimpiarProducto; }
    public ComboBox<String> getCfiltroCatProd() { return CfiltroCatProd; }
    public ComboBox<String> getCfiltroEstadoProd() { return CfiltroEstadoProd; }
    public TextField getTxtBuscarProdCatalogo() { return txtBuscarProdCatalogo; }
    public Button getBtnBuscarProdCatalogo() { return btnBuscarProdCatalogo; }
    public TableView<Producto> getTproductos() { return Tproductos; }
    public TableColumn<Producto, String> getColProdCod() { return colProdCod; }
    public TableColumn<Producto, String> getColProdBarras() { return colProdBarras; }
    public TableColumn<Producto, String> getColProdNom() { return colProdNom; }
    public TableColumn<Producto, String> getColProdCat() { return colProdCat; }
    public TableColumn<Producto, String> getColProdSub() { return colProdSub; }
    public TableColumn<Producto, String> getColProdCompra() { return colProdCompra; }
    public TableColumn<Producto, String> getColProdVenta() { return colProdVenta; }
    public TableColumn<Producto, String> getColProdStock() { return colProdStock; }
    public TableColumn<Producto, String> getColProdMin() { return colProdMin; }
    public TableColumn<Producto, String> getColProdEstado() { return colProdEstado; }

    public TextField getTxtIdCategoria() { return txtIdCategoria; }
    public TextField getTxtNombreCategoria() { return txtNombreCategoria; }
    public TextField getTxtDescCategoria() { return txtDescCategoria; }
    public TextField getTxtPasilloCategoria() { return txtPasilloCategoria; }
    public Button getBtnGuardarCategoria() { return btnGuardarCategoria; }
    public Button getBtnModificarCategoria() { return btnModificarCategoria; }
    public Button getBtnBajaCategoria() { return btnBajaCategoria; }
    public Button getBtnLimpiarCategoria() { return btnLimpiarCategoria; }
    public TableView<Categoria> getTcategorias() { return Tcategorias; }
    public TableColumn<Categoria, String> getColCatId() { return colCatId; }
    public TableColumn<Categoria, String> getColCatNom() { return colCatNom; }
    public TableColumn<Categoria, String> getColCatPasillo() { return colCatPasillo; }
    public TableColumn<Categoria, String> getColCatEstado() { return colCatEstado; }

    public TextField getTxtIdSubcategoria() { return txtIdSubcategoria; }
    public ComboBox<Categoria> getCcatPadreSub() { return CcatPadreSub; }
    public TextField getTxtNombreSubcategoria() { return txtNombreSubcategoria; }
    public TextField getTxtDescSubcategoria() { return txtDescSubcategoria; }
    public Button getBtnGuardarSubcategoria() { return btnGuardarSubcategoria; }
    public Button getBtnModificarSubcategoria() { return btnModificarSubcategoria; }
    public Button getBtnBajaSubcategoria() { return btnBajaSubcategoria; }
    public Button getBtnLimpiarSubcategoria() { return btnLimpiarSubcategoria; }
    public TableView<Subcategoria> getTsubcategorias() { return Tsubcategorias; }
    public TableColumn<Subcategoria, String> getColSubId() { return colSubId; }
    public TableColumn<Subcategoria, String> getColSubCat() { return colSubCat; }
    public TableColumn<Subcategoria, String> getColSubNom() { return colSubNom; }
    public TableColumn<Subcategoria, String> getColSubEstado() { return colSubEstado; }

    public TextField getTxtCodigoInventario() { return txtCodigoInventario; }
    public Button getBtnBuscarProdInventario() { return btnBuscarProdInventario; }
    public Label getLblInfoProdInventario() { return lblInfoProdInventario; }
    public ComboBox<String> getCtipoMovimiento() { return CtipoMovimiento; }
    public TextField getTxtCantidadMovimiento() { return txtCantidadMovimiento; }
    public TextField getTxtMotivoMovimiento() { return txtMotivoMovimiento; }
    public Button getBtnAplicarMovimiento() { return btnAplicarMovimiento; }
    public TextField getTxtEditarStockMinimo() { return txtEditarStockMinimo; }
    public Button getBtnGuardarStockMinimo() { return btnGuardarStockMinimo; }
    public ComboBox<String> getCfiltroExistencias() { return CfiltroExistencias; }
    public TableView<Producto> getTexistencias() { return Texistencias; }
    public TableColumn<Producto, String> getColExCod() { return colExCod; }
    public TableColumn<Producto, String> getColExBarras() { return colExBarras; }
    public TableColumn<Producto, String> getColExNom() { return colExNom; }
    public TableColumn<Producto, String> getColExStock() { return colExStock; }
    public TableColumn<Producto, String> getColExMin() { return colExMin; }
    public TableColumn<Producto, String> getColExAlerta() { return colExAlerta; }
    public TableView<MovimientoInventario> getTmovimientos() { return Tmovimientos; }
    public TableColumn<MovimientoInventario, String> getColMovId() { return colMovId; }
    public TableColumn<MovimientoInventario, String> getColMovFecha() { return colMovFecha; }
    public TableColumn<MovimientoInventario, String> getColMovHora() { return colMovHora; }
    public TableColumn<MovimientoInventario, String> getColMovCod() { return colMovCod; }
    public TableColumn<MovimientoInventario, String> getColMovTipo() { return colMovTipo; }
    public TableColumn<MovimientoInventario, String> getColMovCant() { return colMovCant; }
    public TableColumn<MovimientoInventario, String> getColMovAnt() { return colMovAnt; }
    public TableColumn<MovimientoInventario, String> getColMovNuevo() { return colMovNuevo; }
    public TableColumn<MovimientoInventario, String> getColMovMotivo() { return colMovMotivo; }

    public TextField getTxtBuscarFolioDev() { return txtBuscarFolioDev; }
    public Button getBtnBuscarFolioDev() { return btnBuscarFolioDev; }
    public TextField getTxtCantDevolver() { return txtCantDevolver; }
    public TextField getTxtMotivoDev() { return txtMotivoDev; }
    public Button getBtnProcesarDevParcial() { return btnProcesarDevParcial; }
    public Button getBtnProcesarDevTotal() { return btnProcesarDevTotal; }
    public TableView<Venta> getTventasDev() { return TventasDev; }
    public TableColumn<Venta, String> getColVdFolio() { return colVdFolio; }
    public TableColumn<Venta, String> getColVdFecha() { return colVdFecha; }
    public TableColumn<Venta, String> getColVdCliente() { return colVdCliente; }
    public TableColumn<Venta, String> getColVdTotal() { return colVdTotal; }
    public TableColumn<Venta, String> getColVdEstado() { return colVdEstado; }
    public TableView<DetalleVenta> getTdetalleVentaDev() { return TdetalleVentaDev; }
    public TableColumn<DetalleVenta, String> getColDvdCod() { return colDvdCod; }
    public TableColumn<DetalleVenta, String> getColDvdProd() { return colDvdProd; }
    public TableColumn<DetalleVenta, String> getColDvdCant() { return colDvdCant; }
    public TableColumn<DetalleVenta, String> getColDvdDevuelta() { return colDvdDevuelta; }
    public TableColumn<DetalleVenta, String> getColDvdDisp() { return colDvdDisp; }
    public TableColumn<DetalleVenta, String> getColDvdImporte() { return colDvdImporte; }
    public TableView<Devolucion> getTdevoluciones() { return Tdevoluciones; }
    public TableColumn<Devolucion, String> getColDevFolio() { return colDevFolio; }
    public TableColumn<Devolucion, String> getColDevVenta() { return colDevVenta; }
    public TableColumn<Devolucion, String> getColDevFecha() { return colDevFecha; }
    public TableColumn<Devolucion, String> getColDevTipo() { return colDevTipo; }
    public TableColumn<Devolucion, String> getColDevMonto() { return colDevMonto; }
    public TableColumn<Devolucion, String> getColDevMotivo() { return colDevMotivo; }
    public TextArea getTxtComprobanteDev() { return txtComprobanteDev; }

    public ComboBox<ReporteJasperBase> getCreporteJasper() { return CreporteJasper; }
    public DatePicker getDpFechaInicioRep() { return dpFechaInicioRep; }
    public DatePicker getDpFechaFinRep() { return dpFechaFinRep; }
    public ComboBox<String> getCfiltroCatRep() { return CfiltroCatRep; }
    public ComboBox<String> getCfiltroSubRep() { return CfiltroSubRep; }
    public Button getBtnVistaPreviaReporte() { return btnVistaPreviaReporte; }
    public Button getBtnExportarPdfReporte() { return btnExportarPdfReporte; }
    public Button getBtnPagAnteriorRep() { return btnPagAnteriorRep; }
    public Button getBtnPagSiguienteRep() { return btnPagSiguienteRep; }
    public Button getBtnZoomMenosRep() { return btnZoomMenosRep; }
    public Button getBtnZoomMasRep() { return btnZoomMasRep; }
    public Label getLblEstadoPaginaRep() { return lblEstadoPaginaRep; }
    public ImageView getImgVistaPreviaReporte() { return imgVistaPreviaReporte; }

    public Button getBtnIAReabastecimiento() { return btnIAReabastecimiento; }
    public Button getBtnIAAnalisisVentas() { return btnIAAnalisisVentas; }
    public Button getBtnIAResumenEjecutivo() { return btnIAResumenEjecutivo; }
    public Button getBtnIARecomendacion() { return btnIARecomendacion; }
    public PasswordField getTxtApiKeyGemini() { return txtApiKeyGemini; }
    public TextArea getTxtSalidaIA() { return txtSalidaIA; }
    public TextField getTxtPreguntaIA() { return txtPreguntaIA; }
    public Button getBtnConsultarIA() { return btnConsultarIA; }

    public TextField getTxtIdUsuario() { return txtIdUsuario; }
    public ComboBox<String> getCrolUsuario() { return CrolUsuario; }
    public TextField getTxtNombreUsuario() { return txtNombreUsuario; }
    public TextField getTxtLoginUsuario() { return txtLoginUsuario; }
    public PasswordField getTxtClaveUsuario() { return txtClaveUsuario; }
    public CheckBox getChkPermVentas() { return chkPermVentas; }
    public CheckBox getChkPermDescuento() { return chkPermDescuento; }
    public CheckBox getChkPermProductos() { return chkPermProductos; }
    public CheckBox getChkPermInventario() { return chkPermInventario; }
    public CheckBox getChkPermDevoluciones() { return chkPermDevoluciones; }
    public CheckBox getChkPermReportes() { return chkPermReportes; }
    public CheckBox getChkPermIA() { return chkPermIA; }
    public CheckBox getChkPermCorte() { return chkPermCorte; }
    public CheckBox getChkPermBajaProductos() { return chkPermBajaProductos; }
    public CheckBox getChkPermEditarFondoCaja() { return chkPermEditarFondoCaja; }
    public CheckBox getChkPermAdmin() { return chkPermAdmin; }
    public Button getBtnGuardarUsuario() { return btnGuardarUsuario; }
    public Button getBtnModificarUsuario() { return btnModificarUsuario; }
    public Button getBtnBajaUsuario() { return btnBajaUsuario; }
    public Button getBtnLimpiarUsuario() { return btnLimpiarUsuario; }
    public TableView<UsuarioPOS> getTusuarios() { return Tusuarios; }
    public TableColumn<UsuarioPOS, String> getColUsrId() { return colUsrId; }
    public TableColumn<UsuarioPOS, String> getColUsrLogin() { return colUsrLogin; }
    public TableColumn<UsuarioPOS, String> getColUsrNombre() { return colUsrNombre; }
    public TableColumn<UsuarioPOS, String> getColUsrRol() { return colUsrRol; }
    public TableColumn<UsuarioPOS, String> getColUsrPermisos() { return colUsrPermisos; }
    public TableColumn<UsuarioPOS, String> getColUsrEstado() { return colUsrEstado; }
    public TextField getTxtConfigNombreTienda() { return txtConfigNombreTienda; }
    public Button getBtnGuardarNombreTienda() { return btnGuardarNombreTienda; }
    public TextField getTxtConfigComisionTarjeta() { return txtConfigComisionTarjeta; }
    public Button getBtnGuardarComisionTarjeta() { return btnGuardarComisionTarjeta; }
    public Label getLblPaletaActual() { return lblPaletaActual; }
    public Button getBtnPaletaEleventa() { return btnPaletaEleventa; }
    public Button getBtnPaletaEsmeralda() { return btnPaletaEsmeralda; }
    public Button getBtnPaletaOscuro() { return btnPaletaOscuro; }
    public Button getBtnPaletaNaranja() { return btnPaletaNaranja; }
    public Button getBtnPaletaIndigo() { return btnPaletaIndigo; }
    public Button getBtnImprimirTicketVenta() { return btnImprimirTicketVenta; }
    public Button getBtnImprimirDev() { return btnImprimirDev; }
    public Button getBtnImprimirCorte() { return btnImprimirCorte; }
}
