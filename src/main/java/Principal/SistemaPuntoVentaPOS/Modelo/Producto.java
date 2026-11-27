package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Locale;

public class Producto extends EntidadCatalogo {
    private String codigoBarras;
    private String idCategoria;
    private String idSubcategoria;
    private String unidadMedida;
    private String precioCompra;
    private String precioVenta;
    private String tasaImpuesto;
    private String stockActual;
    private String stockMinimo;
    private String rutaImagen;

    public Producto(String codigoProducto, String codigoBarras, String nombre, String descripcion,
                    String idCategoria, String idSubcategoria, String unidadMedida,
                    String precioCompra, String precioVenta, String tasaImpuesto,
                    String stockActual, String stockMinimo, String rutaImagen, String estado) {
        super(codigoProducto, nombre, descripcion, estado);
        this.codigoBarras = codigoBarras;
        this.idCategoria = idCategoria;
        this.idSubcategoria = idSubcategoria;
        this.unidadMedida = unidadMedida;
        this.precioCompra = formatearDecimal(precioCompra);
        this.precioVenta = formatearDecimal(precioVenta);
        this.tasaImpuesto = formatearDecimal(tasaImpuesto);
        this.stockActual = formatearEntero(stockActual);
        this.stockMinimo = formatearEntero(stockMinimo);
        this.rutaImagen = rutaImagen;
    }

    private String formatearDecimal(String val) {
        try {
            return String.format(Locale.US, "%.2f", Double.parseDouble(val));
        } catch (Exception e) {
            return "0.00";
        }
    }

    private String formatearEntero(String val) {
        try {
            return String.valueOf((int) Math.round(Double.parseDouble(val)));
        } catch (Exception e) {
            return "0";
        }
    }

    public String getCodigoProducto() { return id; }
    public void setCodigoProducto(String codigoProducto) { this.id = codigoProducto; }

    public String getCodigoBarras() { return codigoBarras; }
    public void setCodigoBarras(String codigoBarras) { this.codigoBarras = codigoBarras; }

    public String getIdCategoria() { return idCategoria; }
    public void setIdCategoria(String idCategoria) { this.idCategoria = idCategoria; }

    public String getIdSubcategoria() { return idSubcategoria; }
    public void setIdSubcategoria(String idSubcategoria) { this.idSubcategoria = idSubcategoria; }

    public String getUnidadMedida() { return unidadMedida; }
    public void setUnidadMedida(String unidadMedida) { this.unidadMedida = unidadMedida; }

    public String getPrecioCompra() { return precioCompra; }
    public void setPrecioCompra(String precioCompra) { this.precioCompra = formatearDecimal(precioCompra); }

    public String getPrecioVenta() { return precioVenta; }
    public void setPrecioVenta(String precioVenta) { this.precioVenta = formatearDecimal(precioVenta); }

    public String getTasaImpuesto() { return tasaImpuesto; }
    public void setTasaImpuesto(String tasaImpuesto) { this.tasaImpuesto = formatearDecimal(tasaImpuesto); }

    public String getStockActual() { return stockActual; }
    public void setStockActual(String stockActual) { this.stockActual = formatearEntero(stockActual); }

    public String getStockMinimo() { return stockMinimo; }
    public void setStockMinimo(String stockMinimo) { this.stockMinimo = formatearEntero(stockMinimo); }

    public String getRutaImagen() { return rutaImagen; }
    public void setRutaImagen(String rutaImagen) { this.rutaImagen = rutaImagen; }

    public double obtenerPrecioVentaNumerico() {
        try { return Double.parseDouble(precioVenta); } catch (Exception e) { return 0.0; }
    }

    public double obtenerPrecioCompraNumerico() {
        try { return Double.parseDouble(precioCompra); } catch (Exception e) { return 0.0; }
    }

    public int obtenerStockActualNumerico() {
        try { return Integer.parseInt(stockActual); } catch (Exception e) { return 0; }
    }

    public int obtenerStockMinimoNumerico() {
        try { return Integer.parseInt(stockMinimo); } catch (Exception e) { return 0; }
    }

    public boolean tieneBajoStock() {
        return estaActivo() && obtenerStockActualNumerico() <= obtenerStockMinimoNumerico();
    }

    public String getAlertaStock() {
        if (!estaActivo()) return "INACTIVO";
        return tieneBajoStock() ? "BAJO STOCK" : "NORMAL";
    }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            id, codigoBarras, nombre, descripcion, idCategoria, idSubcategoria,
            unidadMedida, precioCompra, precioVenta, tasaImpuesto,
            stockActual, stockMinimo, rutaImagen, estado
        };
    }

    @Override
    public String toString() {
        return id + " | " + codigoBarras + " - " + nombre + " ($" + precioVenta + ")";
    }
}
