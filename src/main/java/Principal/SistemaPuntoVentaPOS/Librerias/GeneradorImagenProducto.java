package Principal.SistemaPuntoVentaPOS.Librerias;

import java.awt.BasicStroke;
import java.awt.Color;
import java.awt.Font;
import java.awt.FontMetrics;
import java.awt.GradientPaint;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.io.File;
import java.io.InputStream;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.time.Duration;

import javax.imageio.ImageIO;

public class GeneradorImagenProducto {

    private static final Color[] PALETA_CATEGORIAS = {
        new Color(37, 99, 235),   // Azul
        new Color(5, 150, 105),   // Esmeralda
        new Color(220, 38, 38),   // Rojo
        new Color(217, 119, 6),   // Ámbar
        new Color(124, 58, 237),  // Violeta
        new Color(8, 145, 178),   // Cian
        new Color(190, 24, 93),   // Rosa oscuro
        new Color(22, 163, 74),   // Verde
        new Color(147, 51, 234),  // Púrpura
        new Color(180, 83, 9)     // Café
    };

    public static void asegurarImagenesBase() {
        try {
            new File("imagenes/productos").mkdirs();
            File logo = new File("imagenes/logo_pos.png");
            if (!logo.exists()) {
                generarLogotipoNegocio(logo);
            }
            File sinImagen = new File("imagenes/productos/sin_imagen.png");
            if (!sinImagen.exists()) {
                generarTarjetaProducto(
                        sinImagen.getPath(),
                        "PROD-NUEVO",
                        "7500000000000",
                        "Escanee código de barras",
                        "Minisúper El Progreso",
                        "Pieza"
                );
            }
        } catch (Exception e) {
            System.err.println("Aviso al inicializar imagenes base: " + e.getMessage());
        }
    }

    public static void generarLogotipoNegocio(File destino) {
        try {
            destino.getParentFile().mkdirs();
            int w = 280;
            int h = 90;
            BufferedImage img = new BufferedImage(w, h, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = img.createGraphics();
            configurarCalidad(g);

            GradientPaint gp = new GradientPaint(0, 0, new Color(15, 23, 42), w, h, new Color(30, 64, 175));
            g.setPaint(gp);
            g.fillRoundRect(0, 0, w, h, 18, 18);

            // Icono de carrito / tienda estilizado
            g.setColor(new Color(16, 185, 129));
            g.fillRoundRect(14, 15, 60, 60, 14, 14);
            g.setColor(Color.WHITE);
            g.setStroke(new BasicStroke(3.2f, BasicStroke.CAP_ROUND, BasicStroke.JOIN_ROUND));
            g.drawLine(24, 30, 31, 30);
            g.drawLine(31, 30, 37, 52);
            g.drawLine(37, 52, 58, 52);
            g.drawLine(58, 52, 63, 35);
            g.drawLine(33, 35, 63, 35);
            g.fillOval(37, 56, 7, 7);
            g.fillOval(53, 56, 7, 7);

            // Texto corporativo
            g.setColor(Color.WHITE);
            g.setFont(new Font("SansSerif", Font.BOLD, 19));
            g.drawString("EL PROGRESO", 86, 38);

            g.setColor(new Color(147, 197, 253));
            g.setFont(new Font("SansSerif", Font.BOLD, 12));
            g.drawString("MINISÚPER Y ABARROTES POS", 86, 57);

            g.setColor(new Color(134, 239, 172));
            g.setFont(new Font("SansSerif", Font.PLAIN, 10));
            g.drawString("Punto de Venta Inteligente", 86, 73);

            g.dispose();
            ImageIO.write(img, "png", destino);
        } catch (Exception e) {
            System.err.println("No se pudo crear logotipo: " + e.getMessage());
        }
    }

    public static String generarTarjetaProducto(String rutaDestino, String codigoProducto,
                                                String codigoBarras, String nombreProducto,
                                                String categoriaTexto, String unidad) {
        try {
            File archivo = new File(rutaDestino);
            if (archivo.getParentFile() != null) {
                archivo.getParentFile().mkdirs();
            }

            int size = 320;
            BufferedImage img = new BufferedImage(size, size, BufferedImage.TYPE_INT_ARGB);
            Graphics2D g = img.createGraphics();
            configurarCalidad(g);

            int idxColor = Math.abs((categoriaTexto != null ? categoriaTexto.hashCode() : 0)) % PALETA_CATEGORIAS.length;
            Color colorPrimario = PALETA_CATEGORIAS[idxColor];
            Color colorOscuro = colorPrimario.darker();

            // Fondo tarjeta
            g.setColor(Color.WHITE);
            g.fillRoundRect(0, 0, size, size, 24, 24);

            // Cabecera con gradiente
            GradientPaint gp = new GradientPaint(0, 0, colorOscuro, size, 105, colorPrimario);
            g.setPaint(gp);
            g.fillRoundRect(0, 0, size, 105, 24, 24);
            g.fillRect(0, 80, size, 25);

            // Etiqueta categoría y código
            g.setColor(new Color(255, 255, 255, 225));
            g.setFont(new Font("SansSerif", Font.BOLD, 12));
            String catCorta = recortar(categoriaTexto != null ? categoriaTexto.toUpperCase() : "CATÁLOGO", 28);
            g.drawString(catCorta, 18, 32);

            g.setColor(Color.WHITE);
            g.setFont(new Font("SansSerif", Font.BOLD, 20));
            g.drawString(codigoProducto != null ? codigoProducto : "PROD", 18, 62);

            // Insignia unidad
            String uTxt = (unidad == null || unidad.isBlank()) ? "PIEZA" : unidad.toUpperCase();
            g.setColor(new Color(255, 255, 255, 50));
            g.fillRoundRect(18, 72, 110, 22, 10, 10);
            g.setColor(Color.WHITE);
            g.setFont(new Font("SansSerif", Font.BOLD, 11));
            g.drawString(recortar(uTxt, 14), 28, 87);

            // Nombre del producto centrado en 2-3 líneas
            g.setColor(new Color(30, 41, 59));
            g.setFont(new Font("SansSerif", Font.BOLD, 17));
            dibujarTextoMultilinea(g, nombreProducto != null ? nombreProducto : "Producto Registrado", 22, 145, size - 44, 24, 3);

            // Simulación limpia de barras EAN en la parte inferior
            int barY = 232;
            int barH = 44;
            g.setColor(new Color(248, 250, 252));
            g.fillRoundRect(22, barY - 8, size - 44, 72, 12, 12);
            g.setColor(new Color(203, 213, 225));
            g.drawRoundRect(22, barY - 8, size - 44, 72, 12, 12);

            String barras = (codigoBarras == null || codigoBarras.isBlank()) ? "7500000000000" : codigoBarras;
            g.setColor(new Color(15, 23, 42));
            int x = 42;
            for (int i = 0; i < 46 && x < size - 46; i++) {
                char c = barras.charAt(i % barras.length());
                int grosor = ((c + i) % 3) + 1;
                int espacio = ((c * 3 + i) % 3) + 2;
                g.fillRect(x, barY, grosor, barH);
                x += grosor + espacio;
            }

            g.setFont(new Font("Monospaced", Font.BOLD, 13));
            FontMetrics fm = g.getFontMetrics();
            int tw = fm.stringWidth(barras);
            g.drawString(barras, (size - tw) / 2, barY + barH + 16);

            // Borde exterior sutil
            g.setColor(new Color(203, 213, 225));
            g.setStroke(new BasicStroke(2f));
            g.drawRoundRect(1, 1, size - 2, size - 2, 24, 24);

            g.dispose();
            ImageIO.write(img, "png", archivo);
            return rutaDestino.replace('\\', '/');
        } catch (Exception e) {
            System.err.println("Error al generar imagen de producto: " + e.getMessage());
            return "imagenes/productos/sin_imagen.png";
        }
    }

    public static String copiarImagenExterna(File origen, String codigoProducto) {
        try {
            new File("imagenes/productos").mkdirs();
            String nombreOrig = origen.getName().toLowerCase();
            String ext = nombreOrig.endsWith(".jpg") || nombreOrig.endsWith(".jpeg") ? ".jpg" : ".png";
            String destinoStr = "imagenes/productos/" + codigoProducto + ext;
            Path destino = Path.of(destinoStr);
            Files.copy(origen.toPath(), destino, StandardCopyOption.REPLACE_EXISTING);
            return destinoStr;
        } catch (Exception e) {
            System.err.println("Error al copiar imagen: " + e.getMessage());
            return "imagenes/productos/" + codigoProducto + ".png";
        }
    }

    public static String descargarImagenRemota(String urlImagen, String codigoProducto) {
        if (urlImagen == null || urlImagen.isBlank()) {
            return null;
        }
        try {
            new File("imagenes/productos").mkdirs();
            HttpClient client = HttpClient.newBuilder()
                    .connectTimeout(Duration.ofSeconds(2))
                    .followRedirects(HttpClient.Redirect.NORMAL)
                    .build();
            HttpRequest req = HttpRequest.newBuilder()
                    .uri(URI.create(urlImagen))
                    .timeout(Duration.ofSeconds(3))
                    .header("User-Agent", "SistemaPuntoVentaPOS/1.0")
                    .GET()
                    .build();
            HttpResponse<InputStream> resp = client.send(req, HttpResponse.BodyHandlers.ofInputStream());
            if (resp.statusCode() == 200) {
                BufferedImage descargada = ImageIO.read(resp.body());
                if (descargada != null) {
                    String ruta = "imagenes/productos/" + codigoProducto + ".png";
                    ImageIO.write(descargada, "png", new File(ruta));
                    return ruta;
                }
            }
        } catch (Exception ignore) {
        }
        return null;
    }

    private static void configurarCalidad(Graphics2D g) {
        g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
        g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_LCD_HRGB);
        g.setRenderingHint(RenderingHints.KEY_RENDERING, RenderingHints.VALUE_RENDER_QUALITY);
    }

    private static String recortar(String txt, int max) {
        if (txt == null) return "";
        return txt.length() <= max ? txt : txt.substring(0, max - 1) + "…";
    }

    private static void dibujarTextoMultilinea(Graphics2D g, String texto, int x, int yInicial,
                                               int anchoMax, int altoLinea, int maxLineas) {
        FontMetrics fm = g.getFontMetrics();
        String[] palabras = texto.split("\\s+");
        StringBuilder lineaActual = new StringBuilder();
        int linea = 0;

        for (String palabra : palabras) {
            String prueba = lineaActual.isEmpty() ? palabra : lineaActual + " " + palabra;
            if (fm.stringWidth(prueba) <= anchoMax) {
                lineaActual.setLength(0);
                lineaActual.append(prueba);
            } else {
                dibujarCentrado(g, lineaActual.toString(), x, anchoMax, yInicial + linea * altoLinea);
                linea++;
                if (linea >= maxLineas - 1) {
                    lineaActual.setLength(0);
                    lineaActual.append(palabra);
                    break;
                }
                lineaActual.setLength(0);
                lineaActual.append(palabra);
            }
        }
        if (!lineaActual.isEmpty() && linea < maxLineas) {
            dibujarCentrado(g, recortar(lineaActual.toString(), 28), x, anchoMax, yInicial + linea * altoLinea);
        }
    }

    private static void dibujarCentrado(Graphics2D g, String linea, int x, int anchoMax, int y) {
        FontMetrics fm = g.getFontMetrics();
        int w = fm.stringWidth(linea);
        int posX = x + Math.max(0, (anchoMax - w) / 2);
        g.drawString(linea, posX, y);
    }
}
