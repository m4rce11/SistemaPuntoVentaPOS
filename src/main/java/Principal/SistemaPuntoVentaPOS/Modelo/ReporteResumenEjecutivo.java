package Principal.SistemaPuntoVentaPOS.Modelo;

import java.time.LocalDate;
import java.util.Map;

public class ReporteResumenEjecutivo extends ReporteJasperBase {

    public ReporteResumenEjecutivo(String tituloReporte, String archivoJrxml) {
        super("Resumen Ejecutivo", tituloReporte, archivoJrxml);
    }

    @Override
    protected void configurarParametrosPorDefecto(Map<String, Object> parametros) {
        String hoy = LocalDate.now().toString();
        parametros.put("FECHA_INICIO", LocalDate.now().minusMonths(3).toString());
        parametros.put("FECHA_FIN", hoy);
        parametros.put("FILTRO_TEXTO", "Indicadores financieros consolidados");
    }
}
