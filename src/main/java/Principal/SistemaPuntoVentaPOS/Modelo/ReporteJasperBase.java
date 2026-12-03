package Principal.SistemaPuntoVentaPOS.Modelo;

import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.InputStream;
import java.sql.Connection;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.HashMap;
import java.util.Map;

import javax.imageio.ImageIO;

import Principal.SistemaPuntoVentaPOS.Librerias.GeneradorImagenProducto;
import javafx.scene.image.Image;
import net.sf.jasperreports.engine.JasperCompileManager;
import net.sf.jasperreports.engine.JasperExportManager;
import net.sf.jasperreports.engine.JasperFillManager;
import net.sf.jasperreports.engine.JasperPrint;
import net.sf.jasperreports.engine.JasperPrintManager;
import net.sf.jasperreports.engine.JasperReport;

public abstract class ReporteJasperBase implements IGeneradorReporte {

    protected final String tituloReporte;
    protected final String archivoJrxml;
    protected final String categoriaReporte;

    public ReporteJasperBase(String categoriaReporte, String tituloReporte, String archivoJrxml) {
        this.categoriaReporte = categoriaReporte;
        this.tituloReporte = tituloReporte;
        this.archivoJrxml = archivoJrxml;
    }

    @Override
    public String getTituloReporte() {
        return tituloReporte;
    }

    @Override
    public String getArchivoJrxml() {
        return archivoJrxml;
    }

    public String getCategoriaReporte() {
        return categoriaReporte;
    }

    protected abstract void configurarParametrosPorDefecto(Map<String, Object> parametros);

    @Override
    public JasperPrint generarDocumento(Connection conexion, Map<String, Object> parametrosExtra) throws Exception {
        GeneradorImagenProducto.asegurarImagenesBase();
        String rutaJrxmlRecurso = "/Principal/SistemaPuntoVentaPOS/Reportes/" + archivoJrxml;

        try (InputStream stream = getClass().getResourceAsStream(rutaJrxmlRecurso)) {
            if (stream == null) {
                throw new IllegalStateException("No se encontró la plantilla JRXML: " + rutaJrxmlRecurso);
            }
            JasperReport reporteCompilado = JasperCompileManager.compileReport(stream);

            Map<String, Object> params = new HashMap<>();
            params.put("TITULO_REPORTE", tituloReporte);
            params.put("SUBTITULO_NEGOCIO", "Minisúper y Abarrotes 'El Progreso' — Sistema POS");
            params.put("FECHA_GENERACION", LocalDateTime.now().format(DateTimeFormatter.ofPattern("dd/MM/yyyy HH:mm:ss")));
            File logo = new File("imagenes/logo_pos.png");
            params.put("LOGO_PATH", logo.exists() ? "imagenes/logo_pos.png" : "");

            configurarParametrosPorDefecto(params);
            if (parametrosExtra != null) {
                params.putAll(parametrosExtra);
            }

            return JasperFillManager.fillReport(reporteCompilado, params, conexion);
        }
    }

    @Override
    public Image renderizarPaginaVistaPrevia(JasperPrint documento, int indicePagina, float zoom) throws Exception {
        if (documento == null || documento.getPages() == null || documento.getPages().isEmpty()) {
            return null;
        }
        int pagSegura = Math.max(0, Math.min(indicePagina, documento.getPages().size() - 1));
        BufferedImage awtImage = (BufferedImage) JasperPrintManager.printPageToImage(documento, pagSegura, zoom);
        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        ImageIO.write(awtImage, "png", baos);
        return new Image(new ByteArrayInputStream(baos.toByteArray()));
    }

    @Override
    public void exportarAPdf(JasperPrint documento, String rutaArchivoPdf) throws Exception {
        if (documento == null) {
            throw new IllegalArgumentException("Primero genere la vista previa del reporte.");
        }
        JasperExportManager.exportReportToPdfFile(documento, rutaArchivoPdf);
    }

    @Override
    public String toString() {
        return "[" + categoriaReporte + "] " + tituloReporte;
    }
}
