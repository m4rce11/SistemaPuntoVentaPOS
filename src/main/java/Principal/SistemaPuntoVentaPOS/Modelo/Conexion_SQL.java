package Principal.SistemaPuntoVentaPOS.Modelo;

public class Conexion_SQL extends ConexionBD {

    public Conexion_SQL(String servidor, String baseDatos, String usuario, String password) {
        super(servidor, baseDatos, usuario, password);
    }

    @Override
    protected String construirURL(String servidor, String baseDatos) {
        return "jdbc:sqlserver://" + servidor + ";databaseName=" + baseDatos
                + ";encrypt=true;trustServerCertificate=true;loginTimeout=1";
    }
}
