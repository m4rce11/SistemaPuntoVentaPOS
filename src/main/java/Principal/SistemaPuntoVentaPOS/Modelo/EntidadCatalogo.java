package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Objects;

public abstract class EntidadCatalogo implements IEntidadPersistente {
    protected String id;
    protected String nombre;
    protected String descripcion;
    protected String estado;

    public EntidadCatalogo(String id, String nombre, String descripcion, String estado) {
        this.id = id;
        this.nombre = nombre;
        this.descripcion = descripcion;
        this.estado = (estado == null || estado.isBlank()) ? "Activo" : estado;
    }

    @Override
    public String getIdentificador() {
        return id;
    }

    @Override
    public String getEstadoRegistro() {
        return estado;
    }

    public String getId() { return id; }
    public void setId(String id) { this.id = id; }

    public String getNombre() { return nombre; }
    public void setNombre(String nombre) { this.nombre = nombre; }

    public String getDescripcion() { return descripcion; }
    public void setDescripcion(String descripcion) { this.descripcion = descripcion; }

    public String getEstado() { return estado; }
    public void setEstado(String estado) { this.estado = estado; }

    public boolean estaActivo() {
        return "Activo".equalsIgnoreCase(estado);
    }

    public void darBajaLogica() {
        this.estado = "Inactivo";
    }

    public void reactivar() {
        this.estado = "Activo";
    }

    @Override
    public int hashCode() {
        return Objects.hash(id);
    }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        EntidadCatalogo other = (EntidadCatalogo) obj;
        return Objects.equals(id, other.id);
    }
}
