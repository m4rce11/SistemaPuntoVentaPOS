package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Objects;

public class MovimientoInventario implements IEntidadPersistente {
    private String idMovimiento;
    private String codigoProducto;
    private String tipoMovimiento;
    private String cantidad;
    private String stockAnterior;
    private String stockNuevo;
    private String motivo;
    private String fecha;
    private String hora;
    private String responsable;

    public MovimientoInventario(String idMovimiento, String codigoProducto, String tipoMovimiento,
                                String cantidad, String stockAnterior, String stockNuevo,
                                String motivo, String fecha, String hora, String responsable) {
        this.idMovimiento = idMovimiento;
        this.codigoProducto = codigoProducto;
        this.tipoMovimiento = tipoMovimiento;
        this.cantidad = fmtInt(cantidad);
        this.stockAnterior = fmtInt(stockAnterior);
        this.stockNuevo = fmtInt(stockNuevo);
        this.motivo = motivo;
        this.fecha = fecha;
        this.hora = hora;
        this.responsable = responsable;
    }

    private String fmtInt(String v) {
        try { return String.valueOf((int) Math.round(Double.parseDouble(v))); }
        catch (Exception e) { return "0"; }
    }

    @Override
    public String getIdentificador() { return idMovimiento; }

    @Override
    public String getEstadoRegistro() { return tipoMovimiento; }

    public String getIdMovimiento() { return idMovimiento; }
    public String getCodigoProducto() { return codigoProducto; }
    public String getTipoMovimiento() { return tipoMovimiento; }
    public String getCantidad() { return cantidad; }
    public String getStockAnterior() { return stockAnterior; }
    public String getStockNuevo() { return stockNuevo; }
    public String getMotivo() { return motivo; }
    public String getFecha() { return fecha; }
    public String getHora() { return hora; }
    public String getResponsable() { return responsable; }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            idMovimiento, codigoProducto, tipoMovimiento, cantidad,
            stockAnterior, stockNuevo, motivo, fecha, hora, responsable
        };
    }

    @Override
    public int hashCode() { return Objects.hash(idMovimiento); }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        MovimientoInventario other = (MovimientoInventario) obj;
        return Objects.equals(idMovimiento, other.idMovimiento);
    }
}
