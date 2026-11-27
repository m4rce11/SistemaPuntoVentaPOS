package Principal.SistemaPuntoVentaPOS.Modelo;

public class Subcategoria extends EntidadCatalogo {
    private String idCategoria;

    public Subcategoria(String idSubcategoria, String idCategoria, String nombreSubcategoria, String descripcion, String estado) {
        super(idSubcategoria, nombreSubcategoria, descripcion, estado);
        this.idCategoria = idCategoria;
    }

    public String getIdSubcategoria() { return id; }
    public void setIdSubcategoria(String idSubcategoria) { this.id = idSubcategoria; }

    public String getIdCategoria() { return idCategoria; }
    public void setIdCategoria(String idCategoria) { this.idCategoria = idCategoria; }

    public String getNombreSubcategoria() { return nombre; }
    public void setNombreSubcategoria(String nombreSubcategoria) { this.nombre = nombreSubcategoria; }

    @Override
    public String[] aArregloSQL() {
        return new String[] { id, idCategoria, nombre, descripcion, estado };
    }

    @Override
    public String toString() {
        return id + " - " + nombre;
    }
}
