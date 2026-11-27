package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Locale;

public class Venta extends TransaccionComercial {
    private String cajero;
    private String cliente;
    private String metodoPago;
    private String subtotal;
    private String descuento;
    private String impuestos;
    private String total;
    private String pagoRecibido;
    private String cambio;

    public Venta(String folioVenta, String fecha, String hora, String cajero, String cliente,
                 String metodoPago, String subtotal, String descuento, String impuestos,
                 String total, String pagoRecibido, String cambio, String estado) {
        super(folioVenta, fecha, hora, estado);
        this.cajero = cajero;
        this.cliente = cliente;
        this.metodoPago = metodoPago;
        this.subtotal = fmt(subtotal);
        this.descuento = fmt(descuento);
        this.impuestos = fmt(impuestos);
        this.total = fmt(total);
        this.pagoRecibido = fmt(pagoRecibido);
        this.cambio = fmt(cambio);
    }

    private String fmt(String val) {
        try { return String.format(Locale.US, "%.2f", Double.parseDouble(val)); }
        catch (Exception e) { return "0.00"; }
    }

    public String getFolioVenta() { return folio; }
    public void setFolioVenta(String folioVenta) { this.folio = folioVenta; }

    public String getCajero() { return cajero; }
    public void setCajero(String cajero) { this.cajero = cajero; }

    public String getCliente() { return cliente; }
    public void setCliente(String cliente) { this.cliente = cliente; }

    public String getMetodoPago() { return metodoPago; }
    public void setMetodoPago(String metodoPago) { this.metodoPago = metodoPago; }

    public String getSubtotal() { return subtotal; }
    public void setSubtotal(String subtotal) { this.subtotal = fmt(subtotal); }

    public String getDescuento() { return descuento; }
    public void setDescuento(String descuento) { this.descuento = fmt(descuento); }

    public String getImpuestos() { return impuestos; }
    public void setImpuestos(String impuestos) { this.impuestos = fmt(impuestos); }

    public String getTotal() { return total; }
    public void setTotal(String total) { this.total = fmt(total); }

    public String getPagoRecibido() { return pagoRecibido; }
    public void setPagoRecibido(String pagoRecibido) { this.pagoRecibido = fmt(pagoRecibido); }

    public String getCambio() { return cambio; }
    public void setCambio(String cambio) { this.cambio = fmt(cambio); }

    @Override
    public double calcularMontoTotal() {
        try { return Double.parseDouble(total); } catch (Exception e) { return 0.0; }
    }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            folio, fecha, hora, cajero, cliente, metodoPago,
            subtotal, descuento, impuestos, total, pagoRecibido, cambio, estado
        };
    }
}
