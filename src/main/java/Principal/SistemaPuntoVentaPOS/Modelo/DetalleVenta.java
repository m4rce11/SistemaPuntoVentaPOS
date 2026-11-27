package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Locale;
import java.util.Objects;

public class DetalleVenta implements IEntidadPersistente {
    private String idDetalleVenta;
    private String folioVenta;
    private String codigoProducto;
    private String nombreProducto;
    private String cantidad;
    private String precioUnitario;
    private String descuentoLinea;
    private String impuestoLinea;
    private String importeLinea;
    private String cantidadDevuelta;

    public DetalleVenta(String idDetalleVenta, String folioVenta, String codigoProducto, String nombreProducto,
                        String cantidad, String precioUnitario, String descuentoLinea,
                        String impuestoLinea, String importeLinea, String cantidadDevuelta) {
        this.idDetalleVenta = idDetalleVenta;
        this.folioVenta = folioVenta;
        this.codigoProducto = codigoProducto;
        this.nombreProducto = nombreProducto;
        this.cantidad = fmtInt(cantidad);
        this.precioUnitario = fmtDec(precioUnitario);
        this.descuentoLinea = fmtDec(descuentoLinea);
        this.impuestoLinea = fmtDec(impuestoLinea);
        this.importeLinea = fmtDec(importeLinea);
        this.cantidadDevuelta = fmtInt(cantidadDevuelta);
    }

    private String fmtDec(String v) {
        try { return String.format(Locale.US, "%.2f", Double.parseDouble(v)); }
        catch (Exception e) { return "0.00"; }
    }

    private String fmtInt(String v) {
        try { return String.valueOf((int) Math.round(Double.parseDouble(v))); }
        catch (Exception e) { return "0"; }
    }

    public void recalcularImportes(double porcentajeDescuento, double porcentajeIva) {
        int cant = obtenerCantidadNumerica();
        double pu = obtenerPrecioUnitarioNumerico();
        double bruto = cant * pu;
        double desc = bruto * (porcentajeDescuento / 100.0);
        double base = Math.max(0.0, bruto - desc);
        double iva = base * (porcentajeIva / 100.0);
        double total = base + iva;
        this.descuentoLinea = String.format(Locale.US, "%.2f", desc);
        this.impuestoLinea = String.format(Locale.US, "%.2f", iva);
        this.importeLinea = String.format(Locale.US, "%.2f", total);
    }

    public int obtenerCantidadNumerica() {
        try { return Integer.parseInt(cantidad); } catch (Exception e) { return 0; }
    }

    public int obtenerCantidadDevueltaNumerica() {
        try { return Integer.parseInt(cantidadDevuelta); } catch (Exception e) { return 0; }
    }

    public int obtenerDisponibleDevolver() {
        return Math.max(0, obtenerCantidadNumerica() - obtenerCantidadDevueltaNumerica());
    }

    public String getDisponibleDevolver() {
        return String.valueOf(obtenerDisponibleDevolver());
    }

    public double obtenerPrecioUnitarioNumerico() {
        try { return Double.parseDouble(precioUnitario); } catch (Exception e) { return 0.0; }
    }

    public double obtenerImporteLineaNumerico() {
        try { return Double.parseDouble(importeLinea); } catch (Exception e) { return 0.0; }
    }

    @Override
    public String getIdentificador() { return idDetalleVenta; }

    @Override
    public String getEstadoRegistro() { return "Activo"; }

    public String getIdDetalleVenta() { return idDetalleVenta; }
    public void setIdDetalleVenta(String idDetalleVenta) { this.idDetalleVenta = idDetalleVenta; }

    public String getFolioVenta() { return folioVenta; }
    public void setFolioVenta(String folioVenta) { this.folioVenta = folioVenta; }

    public String getCodigoProducto() { return codigoProducto; }
    public void setCodigoProducto(String codigoProducto) { this.codigoProducto = codigoProducto; }

    public String getNombreProducto() { return nombreProducto; }
    public void setNombreProducto(String nombreProducto) { this.nombreProducto = nombreProducto; }

    public String getCantidad() { return cantidad; }
    public void setCantidad(String cantidad) { this.cantidad = fmtInt(cantidad); }

    public String getPrecioUnitario() { return precioUnitario; }
    public void setPrecioUnitario(String precioUnitario) { this.precioUnitario = fmtDec(precioUnitario); }

    public String getDescuentoLinea() { return descuentoLinea; }
    public void setDescuentoLinea(String descuentoLinea) { this.descuentoLinea = fmtDec(descuentoLinea); }

    public String getImpuestoLinea() { return impuestoLinea; }
    public void setImpuestoLinea(String impuestoLinea) { this.impuestoLinea = fmtDec(impuestoLinea); }

    public String getImporteLinea() { return importeLinea; }
    public void setImporteLinea(String importeLinea) { this.importeLinea = fmtDec(importeLinea); }

    public String getCantidadDevuelta() { return cantidadDevuelta; }
    public void setCantidadDevuelta(String cantidadDevuelta) { this.cantidadDevuelta = fmtInt(cantidadDevuelta); }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            idDetalleVenta, folioVenta, codigoProducto, nombreProducto, cantidad,
            precioUnitario, descuentoLinea, impuestoLinea, importeLinea, cantidadDevuelta
        };
    }

    @Override
    public int hashCode() { return Objects.hash(idDetalleVenta); }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        DetalleVenta other = (DetalleVenta) obj;
        return Objects.equals(idDetalleVenta, other.idDetalleVenta);
    }
}
