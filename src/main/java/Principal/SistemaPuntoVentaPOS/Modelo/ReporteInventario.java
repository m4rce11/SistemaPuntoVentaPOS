package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Map;

public class ReporteInventario extends ReporteJasperBase {

    private final String filtroInicial;

    public ReporteInventario(String tituloReporte, String archivoJrxml, String filtroInicial) {
        super("Inventario", tituloReporte, archivoJrxml);
        this.filtroInicial = filtroInicial;
    }

    @Override
    protected void configurarParametrosPorDefecto(Map<String, Object> parametros) {
        parametros.put("ID_CATEGORIA", filtroInicial != null ? filtroInicial : "TODAS");
        parametros.put("ID_SUBCATEGORIA", filtroInicial != null ? filtroInicial : "TODAS");
        parametros.put("FILTRO_TEXTO", "Filtro aplicado: Todos los registros activos");
    }
}
