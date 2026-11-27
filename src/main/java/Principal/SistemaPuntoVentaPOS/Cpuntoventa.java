package Principal.SistemaPuntoVentaPOS;

import java.util.ArrayList;

import Principal.SistemaPuntoVentaPOS.Controlador.ControladorPrincipal;
import Principal.SistemaPuntoVentaPOS.Controlador.Cvista;
import Principal.SistemaPuntoVentaPOS.Librerias.GeneradorImagenProducto;
import Principal.SistemaPuntoVentaPOS.Librerias.ListCrud;
import Principal.SistemaPuntoVentaPOS.Modelo.BaseDatos;
import Principal.SistemaPuntoVentaPOS.Modelo.Categoria;
import Principal.SistemaPuntoVentaPOS.Modelo.ConexionBD;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleDevolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleVenta;
import Principal.SistemaPuntoVentaPOS.Modelo.Devolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.GestorBaseDatosPOS;
import Principal.SistemaPuntoVentaPOS.Modelo.MovimientoInventario;
import Principal.SistemaPuntoVentaPOS.Modelo.Producto;
import Principal.SistemaPuntoVentaPOS.Modelo.Subcategoria;
import Principal.SistemaPuntoVentaPOS.Modelo.Venta;
import javafx.application.Application;
import javafx.fxml.FXMLLoader;
import javafx.scene.Parent;
import javafx.scene.Scene;
import javafx.stage.Stage;

public class Cpuntoventa extends Application {

    static ListCrud<Categoria> listacategorias;
    static ListCrud<Subcategoria> listasubcategorias;
    static ListCrud<Producto> listaproductos;
    static ListCrud<MovimientoInventario> listamovimientos;
    static ListCrud<Venta> listaventas;
    static ListCrud<DetalleVenta> listadetallesventa;
    static ListCrud<Devolucion> listadevoluciones;
    static ListCrud<DetalleDevolucion> listadetallesdevolucion;

    @Override
    public void start(Stage stage) throws Exception {
        FXMLLoader loader = new FXMLLoader(getClass().getResource("Vista/Vista.fxml"));
        Parent root = loader.load();

        Cvista vista = loader.getController();

        new ControladorPrincipal(
                vista,
                listacategorias,
                listasubcategorias,
                listaproductos,
                listamovimientos,
                listaventas,
                listadetallesventa,
                listadevoluciones,
                listadetallesdevolucion
        );

        Scene scene = new Scene(root);
        scene.getStylesheets().add(getClass().getResource("Vista/estilos.css").toExternalForm());

        stage.setTitle("Minisúper y Abarrotes 'El Progreso' — Sistema de Punto de Venta Inteligente (POS)");
        stage.setScene(scene);
        stage.setMaximized(true);
        stage.show();
    }

    public static void cargadedatos() {
        GeneradorImagenProducto.asegurarImagenesBase();
        ConexionBD conexion = GestorBaseDatosPOS.abrirConexion();
        BaseDatos bd = new BaseDatos(conexion.getConexion());

        listacategorias = new ListCrud<>();
        listasubcategorias = new ListCrud<>();
        listaproductos = new ListCrud<>();
        listamovimientos = new ListCrud<>();
        listaventas = new ListCrud<>();
        listadetallesventa = new ListCrud<>();
        listadevoluciones = new ListCrud<>();
        listadetallesdevolucion = new ListCrud<>();

        ArrayList<String[]> datosCat = bd.consultar("Categorias", "*", "");
        ArrayList<String[]> datosSub = bd.consultar("Subcategorias", "*", "");
        ArrayList<String[]> datosProd = bd.consultar("Productos", "*", "");
        ArrayList<String[]> datosMov = bd.consultar("MovimientosInventario", "*", "");
        ArrayList<String[]> datosVta = bd.consultar("Ventas", "*", "");
        ArrayList<String[]> datosDetVta = bd.consultar("DetalleVentas", "*", "");
        ArrayList<String[]> datosDev = bd.consultar("Devoluciones", "*", "");
        ArrayList<String[]> datosDetDev = bd.consultar("DetalleDevoluciones", "*", "");

        try {
            for (String[] d : datosCat) {
                listacategorias.agregar(new Categoria(d[0], d[1], d[2], d[3], d[4]));
            }
            for (String[] d : datosSub) {
                listasubcategorias.agregar(new Subcategoria(d[0], d[1], d[2], d[3], d[4]));
            }
            for (String[] d : datosProd) {
                listaproductos.agregar(new Producto(
                        d[0], d[1], d[2], d[3], d[4], d[5], d[6],
                        d[7], d[8], d[9], d[10], d[11], d[12], d[13]
                ));
            }
            for (String[] d : datosMov) {
                listamovimientos.agregar(new MovimientoInventario(
                        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9]
                ));
            }
            for (String[] d : datosVta) {
                listaventas.agregar(new Venta(
                        d[0], d[1], d[2], d[3], d[4], d[5],
                        d[6], d[7], d[8], d[9], d[10], d[11], d[12]
                ));
            }
            for (String[] d : datosDetVta) {
                listadetallesventa.agregar(new DetalleVenta(
                        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8], d[9]
                ));
            }
            for (String[] d : datosDev) {
                listadevoluciones.agregar(new Devolucion(
                        d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8]
                ));
            }
            for (String[] d : datosDetDev) {
                listadetallesdevolucion.agregar(new DetalleDevolucion(
                        d[0], d[1], d[2], d[3], d[4], d[5], d[6]
                ));
            }
        } catch (Exception e) {
            e.printStackTrace();
        }

        conexion.cerrarConexion();
    }

    public static void main(String[] args) {
        cargadedatos();
        launch(args);
    }
}
