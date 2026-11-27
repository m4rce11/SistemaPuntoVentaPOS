package Principal.SistemaPuntoVentaPOS.Modelo;

import java.sql.Connection;
import java.util.Map;
import javafx.scene.image.Image;
import net.sf.jasperreports.engine.JasperPrint;

public interface IGeneradorReporte {
    String getTituloReporte();
    String getArchivoJrxml();
    JasperPrint generarDocumento(Connection conexion, Map<String, Object> parametrosExtra) throws Exception;
    Image renderizarPaginaVistaPrevia(JasperPrint documento, int indicePagina, float zoom) throws Exception;
    void exportarAPdf(JasperPrint documento, String rutaArchivoPdf) throws Exception;
}
