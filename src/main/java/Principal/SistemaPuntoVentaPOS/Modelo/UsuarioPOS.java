package Principal.SistemaPuntoVentaPOS.Modelo;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

public class UsuarioPOS implements IEntidadPersistente {

    private String idUsuario;
    private String usuario;
    private String nombreCompleto;
    private String claveHash;
    private String rol;
    private String permVentas;
    private String permDescuento;
    private String permProductos;
    private String permInventario;
    private String permDevoluciones;
    private String permReportes;
    private String permIA;
    private String permCorte;
    private String permAdmin;
    private String permBajaProductos;
    private String permEditarFondoCaja;
    private String estado;

    public UsuarioPOS(String idUsuario, String usuario, String nombreCompleto, String claveHash, String rol,
                      String permVentas, String permDescuento, String permProductos, String permInventario,
                      String permDevoluciones, String permReportes, String permIA, String permCorte,
                      String permAdmin, String estado) {
        this(idUsuario, usuario, nombreCompleto, claveHash, rol,
                permVentas, permDescuento, permProductos, permInventario,
                permDevoluciones, permReportes, permIA, permCorte, permAdmin,
                "Administrador".equalsIgnoreCase(rol) ? "1" : "0",
                "Administrador".equalsIgnoreCase(rol) ? "1" : "0",
                estado);
    }

    public UsuarioPOS(String idUsuario, String usuario, String nombreCompleto, String claveHash, String rol,
                      String permVentas, String permDescuento, String permProductos, String permInventario,
                      String permDevoluciones, String permReportes, String permIA, String permCorte,
                      String permAdmin, String permBajaProductos, String permEditarFondoCaja, String estado) {
        this.idUsuario = idUsuario;
        this.usuario = usuario;
        this.nombreCompleto = nombreCompleto;
        this.claveHash = claveHash;
        this.rol = rol;
        this.permVentas = normPerm(permVentas);
        this.permDescuento = normPerm(permDescuento);
        this.permProductos = normPerm(permProductos);
        this.permInventario = normPerm(permInventario);
        this.permDevoluciones = normPerm(permDevoluciones);
        this.permReportes = normPerm(permReportes);
        this.permIA = normPerm(permIA);
        this.permCorte = normPerm(permCorte);
        this.permAdmin = normPerm(permAdmin);
        this.permBajaProductos = normPerm(permBajaProductos);
        this.permEditarFondoCaja = normPerm(permEditarFondoCaja);
        this.estado = (estado == null || estado.isBlank()) ? "Activo" : estado;
    }

    private String normPerm(String v) {
        if (v == null) return "0";
        String t = v.trim().toLowerCase();
        return ("1".equals(t) || "true".equals(t) || "si".equals(t) || "sí".equals(t)) ? "1" : "0";
    }

    public static String boolAPerm(boolean valor) {
        return valor ? "1" : "0";
    }

    public static String hashClave(String textoPlano) {
        if (textoPlano == null) textoPlano = "";
        try {
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            byte[] hash = md.digest(textoPlano.getBytes(StandardCharsets.UTF_8));
            StringBuilder sb = new StringBuilder();
            for (byte b : hash) {
                sb.append(String.format("%02x", b));
            }
            return sb.toString();
        } catch (Exception e) {
            return textoPlano;
        }
    }

    public boolean verificarClave(String claveIngresada) {
        if (claveIngresada == null) return false;
        String hashIngresado = hashClave(claveIngresada);
        return hashIngresado.equalsIgnoreCase(claveHash) || claveIngresada.equals(claveHash);
    }

    public boolean esAdministrador() {
        return "Administrador".equalsIgnoreCase(rol);
    }

    public boolean estaActivo() {
        return "Activo".equalsIgnoreCase(estado);
    }

    public void darBajaLogica() {
        this.estado = "Inactivo";
    }

    public void reactivar() {
        this.estado = "Activo";
    }

    public boolean puedeVentas() { return "1".equals(permVentas) || esAdministrador(); }
    public boolean puedeDescuento() { return "1".equals(permDescuento) || esAdministrador(); }
    public boolean puedeProductos() { return "1".equals(permProductos) || esAdministrador(); }
    public boolean puedeInventario() { return "1".equals(permInventario) || esAdministrador(); }
    public boolean puedeDevoluciones() { return "1".equals(permDevoluciones) || esAdministrador(); }
    public boolean puedeReportes() { return "1".equals(permReportes) || esAdministrador(); }
    public boolean puedeIA() { return "1".equals(permIA) || esAdministrador(); }
    public boolean puedeCorte() { return "1".equals(permCorte) || esAdministrador(); }
    public boolean puedeAdmin() { return "1".equals(permAdmin) || esAdministrador(); }
    public boolean puedeBajaProductos() { return "1".equals(permBajaProductos) || esAdministrador(); }
    public boolean puedeEditarFondoCaja() { return "1".equals(permEditarFondoCaja) || esAdministrador(); }

    public String getPermisosResumen() {
        if (esAdministrador()) {
            return "Acceso Total (Administrador)";
        }
        List<String> lista = new ArrayList<>();
        if (puedeVentas()) lista.add("Ventas");
        if (puedeDescuento()) lista.add("Desc.");
        if (puedeProductos()) lista.add("Productos");
        if (puedeInventario()) lista.add("Inventario");
        if (puedeDevoluciones()) lista.add("Devoluc.");
        if (puedeReportes()) lista.add("Reportes");
        if (puedeIA()) lista.add("IA");
        if (puedeCorte()) lista.add("Corte");
        if (puedeBajaProductos()) lista.add("Baja Prod.");
        if (puedeEditarFondoCaja()) lista.add("Fondo Caja");
        if (puedeAdmin()) lista.add("Admin");
        return lista.isEmpty() ? "Sin permisos" : String.join(", ", lista);
    }

    @Override
    public String getIdentificador() { return idUsuario; }

    @Override
    public String getEstadoRegistro() { return estado; }

    @Override
    public String[] aArregloSQL() {
        return new String[] {
            idUsuario, usuario, nombreCompleto, claveHash, rol,
            permVentas, permDescuento, permProductos, permInventario,
            permDevoluciones, permReportes, permIA, permCorte, permAdmin,
            permBajaProductos, permEditarFondoCaja, estado
        };
    }

    public String getIdUsuario() { return idUsuario; }
    public void setIdUsuario(String idUsuario) { this.idUsuario = idUsuario; }

    public String getUsuario() { return usuario; }
    public void setUsuario(String usuario) { this.usuario = usuario; }

    public String getNombreCompleto() { return nombreCompleto; }
    public void setNombreCompleto(String nombreCompleto) { this.nombreCompleto = nombreCompleto; }

    public String getClaveHash() { return claveHash; }
    public void setClaveHash(String claveHash) { this.claveHash = claveHash; }

    public String getRol() { return rol; }
    public void setRol(String rol) { this.rol = rol; }

    public String getPermVentas() { return permVentas; }
    public void setPermVentas(String permVentas) { this.permVentas = normPerm(permVentas); }

    public String getPermDescuento() { return permDescuento; }
    public void setPermDescuento(String permDescuento) { this.permDescuento = normPerm(permDescuento); }

    public String getPermProductos() { return permProductos; }
    public void setPermProductos(String permProductos) { this.permProductos = normPerm(permProductos); }

    public String getPermInventario() { return permInventario; }
    public void setPermInventario(String permInventario) { this.permInventario = normPerm(permInventario); }

    public String getPermDevoluciones() { return permDevoluciones; }
    public void setPermDevoluciones(String permDevoluciones) { this.permDevoluciones = normPerm(permDevoluciones); }

    public String getPermReportes() { return permReportes; }
    public void setPermReportes(String permReportes) { this.permReportes = normPerm(permReportes); }

    public String getPermIA() { return permIA; }
    public void setPermIA(String permIA) { this.permIA = normPerm(permIA); }

    public String getPermCorte() { return permCorte; }
    public void setPermCorte(String permCorte) { this.permCorte = normPerm(permCorte); }

    public String getPermAdmin() { return permAdmin; }
    public void setPermAdmin(String permAdmin) { this.permAdmin = normPerm(permAdmin); }

    public String getPermBajaProductos() { return permBajaProductos; }
    public void setPermBajaProductos(String permBajaProductos) { this.permBajaProductos = normPerm(permBajaProductos); }

    public String getPermEditarFondoCaja() { return permEditarFondoCaja; }
    public void setPermEditarFondoCaja(String permEditarFondoCaja) { this.permEditarFondoCaja = normPerm(permEditarFondoCaja); }

    public String getEstado() { return estado; }
    public void setEstado(String estado) { this.estado = estado; }

    @Override
    public String toString() {
        return nombreCompleto + " (" + usuario + " · " + rol + ")";
    }

    @Override
    public int hashCode() { return Objects.hash(idUsuario); }

    @Override
    public boolean equals(Object obj) {
        if (this == obj) return true;
        if (obj == null || getClass() != obj.getClass()) return false;
        UsuarioPOS other = (UsuarioPOS) obj;
        return Objects.equals(idUsuario, other.idUsuario);
    }
}
