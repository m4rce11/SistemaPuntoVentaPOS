package Principal.SistemaPuntoVentaPOS.Librerias;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;

public class ServicioCodigoBarras {

    public static class SugerenciaEscaneo {
        private final boolean encontradoEnCatalogoExterno;
        private final String nombreSugerido;
        private final String descripcionSugerida;
        private final String unidadSugerida;
        private final String urlImagenExterna;

        public SugerenciaEscaneo(boolean encontradoEnCatalogoExterno, String nombreSugerido,
                                 String descripcionSugerida, String unidadSugerida, String urlImagenExterna) {
            this.encontradoEnCatalogoExterno = encontradoEnCatalogoExterno;
            this.nombreSugerido = nombreSugerido;
            this.descripcionSugerida = descripcionSugerida;
            this.unidadSugerida = unidadSugerida;
            this.urlImagenExterna = urlImagenExterna;
        }

        public boolean isEncontradoEnCatalogoExterno() { return encontradoEnCatalogoExterno; }
        public String getNombreSugerido() { return nombreSugerido; }
        public String getDescripcionSugerida() { return descripcionSugerida; }
        public String getUnidadSugerida() { return unidadSugerida; }
        public String getUrlImagenExterna() { return urlImagenExterna; }
    }

    public static SugerenciaEscaneo consultarCodigoBarrasExterno(String codigoBarras) {
        if (codigoBarras == null || codigoBarras.trim().length() < 6) {
            return new SugerenciaEscaneo(false, "", "", "Pieza", null);
        }
        String limpio = codigoBarras.trim();
        try {
            HttpClient client = HttpClient.newBuilder()
                    .connectTimeout(Duration.ofMillis(1800))
                    .followRedirects(HttpClient.Redirect.NORMAL)
                    .build();

            String url = "https://world.openfoodfacts.org/api/v2/product/" + limpio
                    + ".json?fields=product_name,product_name_es,brands,quantity,categories,image_front_small_url,image_url";

            HttpRequest request = HttpRequest.newBuilder()
                    .uri(URI.create(url))
                    .timeout(Duration.ofMillis(2500))
                    .header("User-Agent", "SistemaPuntoVentaPOS-JavaFX/1.0")
                    .GET()
                    .build();

            HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
            if (response.statusCode() == 200 && response.body() != null) {
                ObjectMapper mapper = new ObjectMapper();
                JsonNode root = mapper.readTree(response.body());
                if (root.path("status").asInt(0) == 1) {
                    JsonNode prod = root.path("product");
                    String nomEs = prod.path("product_name_es").asText("").trim();
                    String nomGen = prod.path("product_name").asText("").trim();
                    String marca = prod.path("brands").asText("").trim();
                    String cantidad = prod.path("quantity").asText("").trim();
                    String cats = prod.path("categories").asText("").trim();
                    String imgUrl = prod.path("image_front_small_url").asText("").trim();
                    if (imgUrl.isEmpty()) {
                        imgUrl = prod.path("image_url").asText("").trim();
                    }

                    String baseNombre = !nomEs.isEmpty() ? nomEs : nomGen;
                    if (!baseNombre.isEmpty()) {
                        StringBuilder titulo = new StringBuilder(baseNombre);
                        if (!marca.isEmpty() && !baseNombre.toLowerCase().contains(marca.split(",")[0].trim().toLowerCase())) {
                            titulo.append(" ").append(marca.split(",")[0].trim());
                        }
                        if (!cantidad.isEmpty() && !titulo.toString().toLowerCase().contains(cantidad.toLowerCase())) {
                            titulo.append(" ").append(cantidad);
                        }

                        String unidad = inferirUnidad(cantidad);
                        String desc = !cats.isEmpty()
                                ? "Código EAN " + limpio + " — " + recortar(cats, 160)
                                : "Producto identificado por escáner EAN " + limpio;

                        return new SugerenciaEscaneo(
                                true,
                                recortar(titulo.toString(), 110),
                                desc,
                                unidad,
                                imgUrl.isEmpty() ? null : imgUrl
                        );
                    }
                }
            }
        } catch (Exception ignore) {
            // Sin conexión o tiempo de espera agotado: continúa captura manual sin interrumpir
        }
        return new SugerenciaEscaneo(false, "", "", "Pieza", null);
    }

    private static String inferirUnidad(String cantidad) {
        if (cantidad == null) return "Pieza";
        String q = cantidad.toLowerCase();
        if (q.contains("l") && !q.contains("ml")) return "Litro";
        if (q.contains("ml")) return "Botella";
        if (q.contains("kg")) return "Kilogramo";
        if (q.contains("pack") || q.contains("paq")) return "Paquete";
        return "Pieza";
    }

    private static String recortar(String s, int max) {
        if (s == null) return "";
        return s.length() <= max ? s : s.substring(0, max);
    }
}
