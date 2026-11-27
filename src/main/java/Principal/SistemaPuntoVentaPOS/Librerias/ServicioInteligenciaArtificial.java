package Principal.SistemaPuntoVentaPOS.Librerias;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;

import Principal.SistemaPuntoVentaPOS.Modelo.Categoria;
import Principal.SistemaPuntoVentaPOS.Modelo.DetalleVenta;
import Principal.SistemaPuntoVentaPOS.Modelo.Devolucion;
import Principal.SistemaPuntoVentaPOS.Modelo.Producto;
import Principal.SistemaPuntoVentaPOS.Modelo.Venta;

public class ServicioInteligenciaArtificial implements IServicioIA {

    private final ListCrud<Categoria> categorias;
    private final ListCrud<Producto> productos;
    private final ListCrud<Venta> ventas;
    private final ListCrud<DetalleVenta> detallesVenta;
    private final ListCrud<Devolucion> devoluciones;

    public ServicioInteligenciaArtificial(ListCrud<Categoria> categorias,
                                          ListCrud<Producto> productos,
                                          ListCrud<Venta> ventas,
                                          ListCrud<DetalleVenta> detallesVenta,
                                          ListCrud<Devolucion> devoluciones) {
        this.categorias = categorias;
        this.productos = productos;
        this.ventas = ventas;
        this.detallesVenta = detallesVenta;
        this.devoluciones = devoluciones;
    }

    @Override
    public String generarReabastecimientoSugerido() {
        StringBuilder sb = new StringBuilder();
        sb.append("========================================================================\n");
        sb.append("  MOTOR IA — PLAN INTELIGENTE DE REABASTECIMIENTO Y PREDICCIÓN DE COMPRA\n");
        sb.append("========================================================================\n");

        if (productos.cantidad() == 0) {
            sb.append("Aún no hay productos registrados en el catálogo.\n");
            sb.append("Sugerencia IA: Utilice el módulo 'Productos (Escáner)' con su lector de\n");
            sb.append("códigos de barras para dar de alta sus primeros artículos y habilitar\n");
            sb.append("el cálculo predictivo de existencias y punto de reorden.\n");
            return sb.toString();
        }

        Map<String, Integer> demandaPorProducto = calcularUnidadesVendidasPorProducto();
        List<Producto> candidatos = new ArrayList<>();
        for (Producto p : productos.obtenerTodos()) {
            if (p.estaActivo()) {
                int vendidos = demandaPorProducto.getOrDefault(p.getCodigoProducto(), 0);
                if (p.tieneBajoStock() || vendidos >= 5) {
                    candidatos.add(p);
                }
            }
        }

        candidatos.sort(Comparator
                .comparingInt(Producto::obtenerStockActualNumerico)
                .thenComparing((Producto p) -> -demandaPorProducto.getOrDefault(p.getCodigoProducto(), 0)));

        if (candidatos.isEmpty()) {
            sb.append("✅ Estado Óptimo: Todos los productos activos superan su stock mínimo.\n");
            sb.append("Total de productos monitoreados: ").append(productos.cantidad()).append("\n");
            return sb.toString();
        }

        double inversionTotal = 0.0;
        int mostrados = 0;
        for (Producto p : candidatos) {
            if (mostrados >= 15) break;
            int stock = p.obtenerStockActualNumerico();
            int min = p.obtenerStockMinimoNumerico();
            int demanda = demandaPorProducto.getOrDefault(p.getCodigoProducto(), 0);
            int sugerido = Math.max(min, (min * 2 + demanda) - stock);
            double costo = sugerido * p.obtenerPrecioCompraNumerico();
            inversionTotal += costo;

            String prioridad = (stock <= min / 2) ? "[URGENTE]"
                    : (stock <= min ? "[BAJO STOCK]" : "[ALTA ROTACIÓN]");

            sb.append(String.format(Locale.US,
                    "%s %s | %s\n   Stock: %d (Mín: %d) | Vendidos: %d | Pedir: %d u. | Costo Est.: $%.2f\n",
                    prioridad, p.getCodigoProducto(), p.getNombre(),
                    stock, min, demanda, sugerido, costo));
            mostrados++;
        }

        sb.append("------------------------------------------------------------------------\n");
        sb.append(String.format(Locale.US, "Inversión total estimada de reposición prioritaria: $%.2f MXN\n", inversionTotal));
        return sb.toString();
    }

    @Override
    public String generarAnalisisVentasYDemanda() {
        StringBuilder sb = new StringBuilder();
        sb.append("========================================================================\n");
        sb.append("  MOTOR IA — ANÁLISIS DE VENTAS, TENDENCIAS Y PREDICCIÓN DE DEMANDA\n");
        sb.append("========================================================================\n");

        if (ventas.cantidad() == 0) {
            sb.append("Todavía no se registran ventas en la caja.\n");
            sb.append("En cuanto realice cobros en 'Punto de Venta (Caja)', la IA analizará:\n");
            sb.append("  • Ticket promedio y proyección de ingresos a 7 y 30 días.\n");
            sb.append("  • Productos estrella (Top rotación) y productos de lento desplazamiento.\n");
            sb.append("  • Método de pago dominante y margen comercial estimado.\n");
            return sb.toString();
        }

        double sumaVentas = 0.0;
        Map<String, Integer> conteoMetodos = new HashMap<>();
        Set<String> diasConVenta = new HashSet<>();

        for (Venta v : ventas.obtenerTodos()) {
            sumaVentas += v.calcularMontoTotal();
            diasConVenta.add(v.getFecha());
            conteoMetodos.merge(v.getMetodoPago(), 1, Integer::sum);
        }

        double ticketPromedio = sumaVentas / ventas.cantidad();
        double promedioDiario = sumaVentas / Math.max(1, diasConVenta.size());
        double proyeccionSemanal = promedioDiario * 7.0;
        double proyeccionMensual = promedioDiario * 30.0;

        String metodoTop = conteoMetodos.entrySet().stream()
                .max(Map.Entry.comparingByValue())
                .map(Map.Entry::getKey).orElse("Efectivo");

        sb.append(String.format(Locale.US, "• Total de Tickets Analizados : %d ventas en %d día(s) operativo(s)\n",
                ventas.cantidad(), diasConVenta.size()));
        sb.append(String.format(Locale.US, "• Ingreso Bruto Acumulado     : $%.2f MXN\n", sumaVentas));
        sb.append(String.format(Locale.US, "• Ticket Promedio por Cliente : $%.2f MXN\n", ticketPromedio));
        sb.append("• Método de Pago Preferido    : ").append(metodoTop).append("\n\n");

        sb.append("PROYECCIÓN PREDICTIVA DE DEMANDA E INGRESOS:\n");
        sb.append(String.format(Locale.US, "  ➔ Promedio Diario Observado : $%.2f MXN / día\n", promedioDiario));
        sb.append(String.format(Locale.US, "  ➔ Pronóstico Próximos 7 Días: $%.2f MXN\n", proyeccionSemanal));
        sb.append(String.format(Locale.US, "  ➔ Pronóstico Próximos 30 Días: $%.2f MXN\n\n", proyeccionMensual));

        Map<String, Integer> ranking = calcularUnidadesVendidasPorProducto();
        sb.append("TOP 5 PRODUCTOS LÍDERES EN ROTACIÓN:\n");
        ranking.entrySet().stream()
                .sorted((a, b) -> Integer.compare(b.getValue(), a.getValue()))
                .limit(5)
                .forEach(e -> {
                    Producto prod = buscarProductoPorCodigo(e.getKey());
                    String nom = prod != null ? prod.getNombre() : e.getKey();
                    sb.append("  ★ ").append(nom).append(" — ").append(e.getValue()).append(" unidades vendidas\n");
                });

        return sb.toString();
    }

    @Override
    public String generarResumenEjecutivoAutomatico() {
        int activos = 0;
        int inactivos = 0;
        int alertasStock = 0;
        double valorCosto = 0.0;
        double valorVenta = 0.0;

        for (Producto p : productos.obtenerTodos()) {
            if (p.estaActivo()) {
                activos++;
                if (p.tieneBajoStock()) alertasStock++;
                valorCosto += p.obtenerStockActualNumerico() * p.obtenerPrecioCompraNumerico();
                valorVenta += p.obtenerStockActualNumerico() * p.obtenerPrecioVentaNumerico();
            } else {
                inactivos++;
            }
        }

        double ventasBrutas = 0.0;
        String hoy = LocalDate.now().toString();
        double ventasHoy = 0.0;
        for (Venta v : ventas.obtenerTodos()) {
            ventasBrutas += v.calcularMontoTotal();
            if (hoy.equals(v.getFecha())) {
                ventasHoy += v.calcularMontoTotal();
            }
        }

        double totalDevuelto = 0.0;
        for (Devolucion d : devoluciones.obtenerTodos()) {
            totalDevuelto += d.calcularMontoTotal();
        }
        double ingresoNeto = ventasBrutas - totalDevuelto;
        double utilidadPotencialInventario = valorVenta - valorCosto;

        StringBuilder sb = new StringBuilder();
        sb.append("========================================================================\n");
        sb.append("  RESUMEN EJECUTIVO AUTOMÁTICO IA — MINISÚPER Y ABARROTES 'EL PROGRESO'\n");
        sb.append("========================================================================\n");
        sb.append("1. ESTADO DEL CATÁLOGO E INVENTARIO:\n");
        sb.append("   • Categorías activas      : ").append(categorias.cantidad()).append(" (meta rúbrica: 20)\n");
        sb.append("   • Productos activos       : ").append(activos).append(" | En baja lógica: ").append(inactivos).append("\n");
        sb.append("   • Progreso meta catálogo  : ").append(productos.cantidad()).append(" / 400 productos registrados\n");
        sb.append("   • Alertas de bajo stock   : ").append(alertasStock).append(" producto(s)\n");
        sb.append(String.format(Locale.US, "   • Valor inventario (Costo): $%.2f MXN | (Precio Venta): $%.2f MXN\n", valorCosto, valorVenta));
        sb.append(String.format(Locale.US, "   • Utilidad bruta potencial: $%.2f MXN\n\n", utilidadPotencialInventario));

        sb.append("2. DESEMPEÑO FINANCIERO Y OPERATIVO:\n");
        sb.append(String.format(Locale.US, "   • Ventas del día (%s): $%.2f MXN\n", hoy, ventasHoy));
        sb.append(String.format(Locale.US, "   • Ventas brutas históricas: $%.2f MXN (%d tickets)\n", ventasBrutas, ventas.cantidad()));
        sb.append(String.format(Locale.US, "   • Devoluciones aplicadas  : $%.2f MXN (%d devoluciones)\n", totalDevuelto, devoluciones.cantidad()));
        sb.append(String.format(Locale.US, "   • INGRESO NETO REAL       : $%.2f MXN\n\n", ingresoNeto));

        sb.append("3. DIAGNÓSTICO ESTRATÉGICO IA:\n");
        if (productos.cantidad() == 0) {
            sb.append("   ➔ Inicie el escaneo de productos con el lector de códigos de barras para poblar el inventario.\n");
        } else if (alertasStock > 0) {
            sb.append("   ➔ Atención prioritaria: Existen ").append(alertasStock).append(" productos en nivel crítico de stock. Revise el plan de reabastecimiento.\n");
        } else {
            sb.append("   ➔ Operación saludable: Niveles de inventario estables y margen positivo.\n");
        }
        return sb.toString();
    }

    @Override
    public String recomendarProductosParaCarrito(List<DetalleVenta> carritoActual) {
        if (productos.cantidad() == 0) {
            return "IA Sugerencia: Registre productos con el lector de barras para activar recomendaciones en caja.";
        }
        if (carritoActual == null || carritoActual.isEmpty()) {
            // Recomendar el producto más vendido o con mayor disponibilidad
            Map<String, Integer> top = calcularUnidadesVendidasPorProducto();
            for (Map.Entry<String, Integer> e : top.entrySet()) {
                Producto p = buscarProductoPorCodigo(e.getKey());
                if (p != null && p.estaActivo() && p.obtenerStockActualNumerico() > 0) {
                    return "IA Sugiere ofrecer producto estrella: " + p.getNombre() + " ($" + p.getPrecioVenta() + ")";
                }
            }
            for (Producto p : productos.obtenerTodos()) {
                if (p.estaActivo() && p.obtenerStockActualNumerico() > 0) {
                    return "IA Sugiere ofrecer en caja: " + p.getNombre() + " ($" + p.getPrecioVenta() + ")";
                }
            }
            return "IA: Sin existencias disponibles para recomendar.";
        }

        Set<String> enCarrito = new HashSet<>();
        Set<String> categoriasEnCarrito = new HashSet<>();
        for (DetalleVenta dv : carritoActual) {
            enCarrito.add(dv.getCodigoProducto());
            Producto p = buscarProductoPorCodigo(dv.getCodigoProducto());
            if (p != null) categoriasEnCarrito.add(p.getIdCategoria());
        }

        // 1. Market Basket Analysis real sobre DetalleVentas históricos
        Set<String> foliosRelacionados = new HashSet<>();
        for (DetalleVenta hist : detallesVenta.obtenerTodos()) {
            if (enCarrito.contains(hist.getCodigoProducto())) {
                foliosRelacionados.add(hist.getFolioVenta());
            }
        }

        Map<String, Integer> frecuenciaConjunta = new HashMap<>();
        for (DetalleVenta hist : detallesVenta.obtenerTodos()) {
            if (foliosRelacionados.contains(hist.getFolioVenta()) && !enCarrito.contains(hist.getCodigoProducto())) {
                frecuenciaConjunta.merge(hist.getCodigoProducto(), 1, Integer::sum);
            }
        }

        Producto mejorAsociado = frecuenciaConjunta.entrySet().stream()
                .sorted((a, b) -> Integer.compare(b.getValue(), a.getValue()))
                .map(e -> buscarProductoPorCodigo(e.getKey()))
                .filter(p -> p != null && p.estaActivo() && p.obtenerStockActualNumerico() > 0)
                .findFirst().orElse(null);

        if (mejorAsociado != null) {
            return "IA Compra Cruzada (frecuente con tu carrito): " + mejorAsociado.getNombre()
                    + " ($" + mejorAsociado.getPrecioVenta() + ") [" + mejorAsociado.getCodigoProducto() + "]";
        }

        // 2. Si aún no hay historial suficiente, recomendar complemento de la misma categoría o impulso
        for (Producto p : productos.obtenerTodos()) {
            if (p.estaActivo() && p.obtenerStockActualNumerico() > 0 && !enCarrito.contains(p.getCodigoProducto())) {
                if (categoriasEnCarrito.contains(p.getIdCategoria())) {
                    return "IA Sugiere complemento: " + p.getNombre() + " ($" + p.getPrecioVenta() + ") [" + p.getCodigoProducto() + "]";
                }
            }
        }
        for (Producto p : productos.obtenerTodos()) {
            if (p.estaActivo() && p.obtenerStockActualNumerico() > 0 && !enCarrito.contains(p.getCodigoProducto())) {
                return "IA Sugiere llevar también: " + p.getNombre() + " ($" + p.getPrecioVenta() + ") [" + p.getCodigoProducto() + "]";
            }
        }
        return "IA: Todos los productos disponibles ya están en el carrito.";
    }

    @Override
    public String responderConsultaEmpresarial(String preguntaUsuario, String apiKeyGeminiOpcional) {
        if (preguntaUsuario == null || preguntaUsuario.isBlank()) {
            return "Por favor escriba una pregunta empresarial (ej. '¿Cuáles productos tienen bajo stock?', '¿Cuánto hemos vendido?', 'Dame un resumen ejecutivo').";
        }

        String contextoDatos = generarResumenEjecutivoAutomatico();

        // Si el usuario proporcionó una API Key de Gemini, consultar Gemini 2.5 Flash con datos reales del negocio
        if (apiKeyGeminiOpcional != null && !apiKeyGeminiOpcional.trim().isEmpty()) {
            String respuestaRemota = consultarGeminiAPI(preguntaUsuario.trim(), contextoDatos, apiKeyGeminiOpcional.trim());
            if (respuestaRemota != null && !respuestaRemota.isBlank()) {
                return "[Modo Híbrido — Gemini AI conectado a BD PuntoVentaPOS]\n\n" + respuestaRemota;
            }
        }

        // Motor Inteligente Local (siempre disponible sin internet ni API Key)
        String q = preguntaUsuario.toLowerCase(Locale.ROOT);
        if (q.contains("stock") || q.contains("reabastec") || q.contains("faltan") || q.contains("comprar") || q.contains("agot")) {
            return "[Asistente IA Local]\n" + generarReabastecimientoSugerido();
        }
        if (q.contains("venta") || q.contains("vendid") || q.contains("ingreso") || q.contains("ganancia") || q.contains("demanda") || q.contains("pronostic")) {
            return "[Asistente IA Local]\n" + generarAnalisisVentasYDemanda();
        }
        if (q.contains("devoluc") || q.contains("reembols")) {
            double tot = devoluciones.obtenerTodos().stream().mapToDouble(Devolucion::calcularMontoTotal).sum();
            return String.format(Locale.US,
                    "[Asistente IA Local — Análisis de Devoluciones]\nSe han registrado %d devolución(es) por un monto total reembolsado de $%.2f MXN.\nRecomendación: Verifique empaques y fechas de caducidad al recibir mercancía.",
                    devoluciones.cantidad(), tot);
        }
        if (q.contains("categor") || q.contains("catalogo") || q.contains("producto")) {
            return "[Asistente IA Local — Estado del Catálogo]\n"
                    + "Actualmente existen " + categorias.cantidad() + " categorías y " + productos.cantidad()
                    + " productos registrados en la base de datos SQL.\n"
                    + "Recuerde que puede escanear cualquier código EAN-13 en la pestaña 'Productos (Escáner)' para alta inmediata.";
        }
        return "[Asistente IA Local — Resumen Inteligente]\n" + contextoDatos;
    }

    private String consultarGeminiAPI(String pregunta, String contextoNegocio, String apiKey) {
        try {
            ObjectMapper mapper = new ObjectMapper();
            ObjectNode root = mapper.createObjectNode();
            ArrayNode contents = root.putArray("contents");
            ObjectNode content = contents.addObject();
            ArrayNode parts = content.putArray("parts");
            parts.addObject().put("text",
                    "Eres el asesor empresarial inteligente del sistema POS 'Minisúper y Abarrotes El Progreso'. "
                    + "Responde en español de forma clara, concisa y accionable usando estos datos reales en vivo de la base de datos SQL:\n\n"
                    + contextoNegocio + "\n\nPregunta del administrador: " + pregunta);

            String url = "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key=" + apiKey;
            HttpClient client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build();
            HttpRequest req = HttpRequest.newBuilder()
                    .uri(URI.create(url))
                    .timeout(Duration.ofSeconds(12))
                    .header("Content-Type", "application/json")
                    .POST(HttpRequest.BodyPublishers.ofString(mapper.writeValueAsString(root)))
                    .build();

            HttpResponse<String> resp = client.send(req, HttpResponse.BodyHandlers.ofString());
            if (resp.statusCode() == 200) {
                JsonNode json = mapper.readTree(resp.body());
                JsonNode candidates = json.path("candidates");
                if (candidates.isArray() && !candidates.isEmpty()) {
                    return candidates.get(0).path("content").path("parts").get(0).path("text").asText("");
                }
            }
        } catch (Exception e) {
            System.err.println("Aviso API Gemini (usando motor IA local de respaldo): " + e.getMessage());
        }
        return null;
    }

    private Map<String, Integer> calcularUnidadesVendidasPorProducto() {
        Map<String, Integer> mapa = new HashMap<>();
        for (DetalleVenta dv : detallesVenta.obtenerTodos()) {
            int neto = Math.max(0, dv.obtenerCantidadNumerica() - dv.obtenerCantidadDevueltaNumerica());
            mapa.merge(dv.getCodigoProducto(), neto, Integer::sum);
        }
        return mapa;
    }

    private Producto buscarProductoPorCodigo(String codigo) {
        for (Producto p : productos.obtenerTodos()) {
            if (p.getCodigoProducto().equalsIgnoreCase(codigo)) {
                return p;
            }
        }
        return null;
    }
}
