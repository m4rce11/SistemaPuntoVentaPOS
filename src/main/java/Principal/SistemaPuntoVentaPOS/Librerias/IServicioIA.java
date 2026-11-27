package Principal.SistemaPuntoVentaPOS.Librerias;

import java.util.List;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleVenta;

public interface IServicioIA {
    String generarReabastecimientoSugerido();
    String generarAnalisisVentasYDemanda();
    String generarResumenEjecutivoAutomatico();
    String recomendarProductosParaCarrito(List<DetalleVenta> carritoActual);
    String responderConsultaEmpresarial(String preguntaUsuario, String apiKeyGeminiOpcional);
}
