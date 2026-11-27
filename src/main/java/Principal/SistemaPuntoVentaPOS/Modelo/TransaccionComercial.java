package Principal.SistemaPuntoVentaPOS.Modelo;

import java.util.Objects;

public abstract class TransaccionComercial implements IEntidadPersistente {
    protected String folio;
    protected String fecha;
    protected String hora;
    protected String estado;

    public TransaccionComercial(String folio, String fecha, String hora, String estado) {
        this.folio = folio;
        this.fecha = fecha;
        this.hora = hora;
        this.estado = estado;
    }

    public abstract double calcularMontoTotal();

    @Override
    public String getIdentificador() { return folio; }

    @Override
    public String getEstadoRegistro() { return estado; }

    public String getFolio() { return folio; }
    public void setFolio(String folio) { this.folio = folio; }

    public String getFecha() { return fecha; }
    public void setFecha(String fecha) { this.fecha = fecha; }

    public String getHora() { return hora; }
    public void setHora(String hora) { this.hora = hora; }

    public String getEstado() { return estado; }
    public void setEstado(String estado) { this.estado = estado; }

    @Override
    public int hashCode() {
        return Objects.hash(folio);
    }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        TransaccionComercial other = (TransaccionComercial) obj;
        return Objects.equals(folio, other.folio);
    }
}
