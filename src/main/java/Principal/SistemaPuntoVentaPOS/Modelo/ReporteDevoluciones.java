package Principal.SistemaPuntoVentaPOS.Modelo;

import java.time.LocalDate;
import java.util.Map;

public class ReporteDevoluciones extends ReporteJasperBase {

    public ReporteDevoluciones(String tituloReporte, String archivoJrxml) {
        super("Devoluciones", tituloReporte, archivoJrxml);
    }

    @Override
    protected void configurarParametrosPorDefecto(Map<String, Object> parametros) {
        String hoy = LocalDate.now().toString();
        parametros.put("FECHA_INICIO", LocalDate.now().minusMonths(3).toString());
        parametros.put("FECHA_FIN", hoy);
        parametros.put("FILTRO_TEXTO", "Auditoría de devoluciones parciales y totales");
    }
}
