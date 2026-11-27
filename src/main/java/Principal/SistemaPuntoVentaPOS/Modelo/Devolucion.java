package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Locale;

public class Devolucion extends TransaccionComercial {
    private String folioVenta;
    private String tipoDevolucion;
    private String motivo;
    private String totalReembolsado;
    private String autorizadoPor;

    public Devolucion(String folioDevolucion, String folioVenta, String fecha, String hora,
                      String tipoDevolucion, String motivo, String totalReembolsado,
                      String autorizadoPor, String estado) {
        super(folioDevolucion, fecha, hora, estado);
        this.folioVenta = folioVenta;
        this.tipoDevolucion = tipoDevolucion;
        this.motivo = motivo;
        try {
            this.totalReembolsado = String.format(Locale.US, "%.2f", Double.parseDouble(totalReembolsado));
        } catch (Exception e) {
            this.totalReembolsado = "0.00";
        }
        this.autorizadoPor = autorizadoPor;
    }

    public String getFolioDevolucion() { return folio; }
    public void setFolioDevolucion(String folioDevolucion) { this.folio = folioDevolucion; }

    public String getFolioVenta() { return folioVenta; }
    public void setFolioVenta(String folioVenta) { this.folioVenta = folioVenta; }

    public String getTipoDevolucion() { return tipoDevolucion; }
    public void setTipoDevolucion(String tipoDevolucion) { this.tipoDevolucion = tipoDevolucion; }

    public String getMotivo() { return motivo; }
    public void setMotivo(String motivo) { this.motivo = motivo; }

    public String getTotalReembolsado() { return totalReembolsado; }
    public void setTotalReembolsado(String totalReembolsado) { this.totalReembolsado = totalReembolsado; }

    public String getAutorizadoPor() { return autorizadoPor; }
    public void setAutorizadoPor(String autorizadoPor) { this.autorizadoPor = autorizadoPor; }

    @Override
    public double calcularMontoTotal() {
        try { return Double.parseDouble(totalReembolsado); } catch (Exception e) { return 0.0; }
    }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            folio, folioVenta, fecha, hora, tipoDevolucion, motivo, totalReembolsado, autorizadoPor, estado
        };
    }
}
