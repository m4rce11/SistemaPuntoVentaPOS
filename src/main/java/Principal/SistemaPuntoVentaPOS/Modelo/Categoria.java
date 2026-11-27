package Principal.SistemaPuntoVentaPOS.Modelo;

public class Categoria extends EntidadCatalogo {
    private String pasillo;

    public Categoria(String idCategoria, String nombreCategoria, String descripcion, String pasillo, String estado) {
        super(idCategoria, nombreCategoria, descripcion, estado);
        this.pasillo = pasillo;
    }

    public String getIdCategoria() { return id; }
    public void setIdCategoria(String idCategoria) { this.id = idCategoria; }

    public String getNombreCategoria() { return nombre; }
    public void setNombreCategoria(String nombreCategoria) { this.nombre = nombreCategoria; }

    public String getPasillo() { return pasillo; }
    public void setPasillo(String pasillo) { this.pasillo = pasillo; }

    @Override
    public String[] aArregloSQL() {
        return new String[] { id, nombre, descripcion, pasillo, estado };
    }

    @Override
    public String toString() {
        return id + " - " + nombre;
    }
}
