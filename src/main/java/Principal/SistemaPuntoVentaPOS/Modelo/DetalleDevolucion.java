package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Locale;
import java.util.Objects;

public class DetalleDevolucion implements IEntidadPersistente {
    private String idDetalleDevolucion;
    private String folioDevolucion;
    private String codigoProducto;
    private String nombreProducto;
    private String cantidadDevuelta;
    private String precioUnitario;
    private String montoReembolsado;

    public DetalleDevolucion(String idDetalleDevolucion, String folioDevolucion, String codigoProducto,
                             String nombreProducto, String cantidadDevuelta, String precioUnitario,
                             String montoReembolsado) {
        this.idDetalleDevolucion = idDetalleDevolucion;
        this.folioDevolucion = folioDevolucion;
        this.codigoProducto = codigoProducto;
        this.nombreProducto = nombreProducto;
        try {
            this.cantidadDevuelta = String.valueOf((int) Math.round(Double.parseDouble(cantidadDevuelta)));
        } catch (Exception e) {
            this.cantidadDevuelta = "0";
        }
        try {
            this.precioUnitario = String.format(Locale.US, "%.2f", Double.parseDouble(precioUnitario));
        } catch (Exception e) {
            this.precioUnitario = "0.00";
        }
        try {
            this.montoReembolsado = String.format(Locale.US, "%.2f", Double.parseDouble(montoReembolsado));
        } catch (Exception e) {
            this.montoReembolsado = "0.00";
        }
    }

    @Override
    public String getIdentificador() { return idDetalleDevolucion; }

    @Override
    public String getEstadoRegistro() { return "Aplicada"; }

    public String getIdDetalleDevolucion() { return idDetalleDevolucion; }
    public String getFolioDevolucion() { return folioDevolucion; }
    public String getCodigoProducto() { return codigoProducto; }
    public String getNombreProducto() { return nombreProducto; }
    public String getCantidadDevuelta() { return cantidadDevuelta; }
    public String getPrecioUnitario() { return precioUnitario; }
    public String getMontoReembolsado() { return montoReembolsado; }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            idDetalleDevolucion, folioDevolucion, codigoProducto, nombreProducto,
            cantidadDevuelta, precioUnitario, montoReembolsado
        };
    }

    @Override
    public int hashCode() { return Objects.hash(idDetalleDevolucion); }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        DetalleDevolucion other = (DetalleDevolucion) obj;
        return Objects.equals(idDetalleDevolucion, other.idDetalleDevolucion);
    }
}
