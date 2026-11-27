package Principal.SistemaPuntoVentaPOS.Modelo;

import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;

public abstract class ConexionBD {
    private Connection conexion;
    private String url;
    private String usuario;
    private String password;

    public ConexionBD(String servidor, String baseDatos, String usuario, String password) {
        this.usuario = usuario;
        this.password = password;
        this.url = this.construirURL(servidor, baseDatos);
        conectar();
    }

    protected abstract String construirURL(String servidor, String baseDatos);

    private void conectar() {
        try {
            try {
                Class.forName("com.microsoft.sqlserver.jdbc.SQLServerDriver");
            } catch (Throwable ignore) {
            }
            try {
                Class.forName("net.ucanaccess.jdbc.UcanaccessDriver");
            } catch (Throwable ignore) {
            }
            conexion = DriverManager.getConnection(url, usuario, password);
            System.out.println("Conexion establecida correctamente con " + url);
        } catch (Throwable e) {
            try {
                conexion = DriverManager.getConnection("jdbc:ucanaccess://DatosPuntoVenta.accdb", "", "");
                System.out.println("Conexion SQL establecida correctamente con DatosPuntoVenta.accdb");
            } catch (SQLException ex) {
                System.err.println("Error al conectar a la BD: " + ex.getMessage());
            }
        }
    }

    public Connection getConexion() {
        return conexion;
    }

    public void cerrarConexion() {
        try {
            if (conexion != null && !conexion.isClosed()) {
                conexion.close();
            }
        } catch (SQLException e) {
            System.err.println("Error al cerrar la conexion: " + e.getMessage());
        }
    }
}
