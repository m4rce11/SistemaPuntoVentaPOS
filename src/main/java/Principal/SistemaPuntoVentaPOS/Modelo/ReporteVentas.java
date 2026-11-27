package Principal.SistemaPuntoVentaPOS.Modelo;

import java.time.LocalDate;
import java.util.Map;

public class ReporteVentas extends ReporteJasperBase {

    public ReporteVentas(String tituloReporte, String archivoJrxml) {
        super("Ventas", tituloReporte, archivoJrxml);
    }

    @Override
    protected void configurarParametrosPorDefecto(Map<String, Object> parametros) {
        String hoy = LocalDate.now().toString();
        parametros.put("FECHA_DIA", hoy);
        parametros.put("FECHA_INICIO", LocalDate.now().minusMonths(3).toString());
        parametros.put("FECHA_FIN", hoy);
        parametros.put("FILTRO_TEXTO", "Consulta comercial de ventas registradas");
    }
}
