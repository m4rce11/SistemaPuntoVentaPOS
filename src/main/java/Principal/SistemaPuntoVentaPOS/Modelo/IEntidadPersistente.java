package Principal.SistemaPuntoVentaPOS.Modelo;

public interface IEntidadPersistente {
    String getIdentificador();
    String getEstadoRegistro();
    String[] aArregloSQL();
}
