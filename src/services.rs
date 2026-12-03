use crate::models::{Categoria, DetalleVenta, Devolucion, Producto, Venta};
use chrono::Local;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct SugerenciaEscaneo {
    pub encontrado_externo: bool,
    pub nombre_sugerido: String,
    pub descripcion_sugerida: String,
    pub unidad_sugerida: String,
}

pub fn consultar_codigo_barras_externo(codigo_barras: &str) -> SugerenciaEscaneo {
    let limpio = codigo_barras.trim();
    if limpio.len() < 6 {
        return SugerenciaEscaneo {
            encontrado_externo: false,
            nombre_sugerido: String::new(),
            descripcion_sugerida: String::new(),
            unidad_sugerida: "Pieza".to_string(),
        };
    }

    let url = format!(
        "https://world.openfoodfacts.org/api/v2/product/{}.json?fields=product_name,product_name_es,brands,quantity,categories",
        limpio
    );

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(1800))
        .timeout_read(Duration::from_millis(2500))
        .build();

    if let Ok(resp) = agent
        .get(&url)
        .set("User-Agent", "NavarroPOS-Rust/2.0")
        .call()
    {
        if let Ok(root) = resp.into_json::<Value>() {
            if root.get("status").and_then(|v| v.as_i64()).unwrap_or(0) == 1 {
                let prod = &root["product"];
                let nom_es = prod["product_name_es"].as_str().unwrap_or("").trim();
                let nom_gen = prod["product_name"].as_str().unwrap_or("").trim();
                let marca = prod["brands"].as_str().unwrap_or("").trim();
                let cantidad = prod["quantity"].as_str().unwrap_or("").trim();
                let cats = prod["categories"].as_str().unwrap_or("").trim();

                let base_nombre = if !nom_es.is_empty() { nom_es } else { nom_gen };
                if !base_nombre.is_empty() {
                    let mut titulo = base_nombre.to_string();
                    if !marca.is_empty() {
                        let primera_marca = marca.split(',').next().unwrap_or("").trim();
                        if !primera_marca.is_empty()
                            && !base_nombre
                                .to_lowercase()
                                .contains(&primera_marca.to_lowercase())
                        {
                            titulo.push(' ');
                            titulo.push_str(primera_marca);
                        }
                    }
                    if !cantidad.is_empty()
                        && !titulo.to_lowercase().contains(&cantidad.to_lowercase())
                    {
                        titulo.push(' ');
                        titulo.push_str(cantidad);
                    }

                    let unidad = inferir_unidad(cantidad);
                    let desc = if !cats.is_empty() {
                        format!("Código EAN {} — {}", limpio, recortar(cats, 150))
                    } else {
                        format!("Producto identificado por escáner EAN {}", limpio)
                    };

                    return SugerenciaEscaneo {
                        encontrado_externo: true,
                        nombre_sugerido: recortar(&titulo, 110),
                        descripcion_sugerida: desc,
                        unidad_sugerida: unidad,
                    };
                }
            }
        }
    }

    SugerenciaEscaneo {
        encontrado_externo: false,
        nombre_sugerido: String::new(),
        descripcion_sugerida: String::new(),
        unidad_sugerida: "Pieza".to_string(),
    }
}

fn inferir_unidad(cantidad: &str) -> String {
    let q = cantidad.to_lowercase();
    if q.contains("l") && !q.contains("ml") && !q.contains("g") {
        "Litro".to_string()
    } else if q.contains("kg") {
        "Kilogramo".to_string()
    } else if q.contains("pack") || q.contains("pzas") {
        "Paquete".to_string()
    } else {
        "Pieza".to_string()
    }
}

pub fn sin_cero_neg(v: f64) -> f64 {
    if v == 0.0 || v.abs() < 0.0005 {
        0.0
    } else {
        v
    }
}

pub fn recortar(txt: &str, max: usize) -> String {
    let chars: Vec<char> = txt.chars().collect();
    if chars.len() <= max {
        txt.to_string()
    } else {
        let mut s: String = chars[..max.saturating_sub(3)].iter().collect();
        s.push_str("...");
        s
    }
}

// =========================================================================
// MOTOR DE INTELIGENCIA ARTIFICIAL LOCAL + RESUMEN EJECUTIVO
// =========================================================================

fn unidades_vendidas_por_producto(detalles: &[DetalleVenta]) -> HashMap<String, i32> {
    let mut mapa = HashMap::new();
    for d in detalles {
        let neto = (d.cantidad - d.cantidad_devuelta).max(0);
        *mapa.entry(d.codigo_producto.clone()).or_insert(0) += neto;
    }
    mapa
}

pub fn generar_resumen_ejecutivo_ia(
    productos: &[Producto],
    ventas: &[Venta],
    devoluciones: &[Devolucion],
    categorias: &[Categoria],
) -> String {
    let mut activos = 0;
    let mut inactivos = 0;
    let mut alertas_stock = 0;
    let mut valor_costo = 0.0;
    let mut valor_venta = 0.0;

    for p in productos {
        if p.esta_activo() {
            activos += 1;
            if p.tiene_bajo_stock() {
                alertas_stock += 1;
            }
            valor_costo += (p.stock_actual as f64) * p.precio_compra;
            valor_venta += (p.stock_actual as f64) * p.precio_venta;
        } else {
            inactivos += 1;
        }
    }

    let ingresos_totales = sin_cero_neg(ventas.iter().map(|v| v.total).sum());
    let total_reembolsado = sin_cero_neg(devoluciones.iter().map(|d| d.total_reembolsado).sum());

    format!(
        "========================================================================\n\
         RESUMEN EJECUTIVO AUTOMÁTICO DEL POS (MOTOR IA LOCAL)\n\
         ========================================================================\n\
         • Categorías Oficiales     : {}\n\
         • Productos Activos / Baja : {} activos / {} inactivos\n\
         • Alertas de Stock Bajo    : {} producto(s)\n\
         • Valor Inventario (Costo) : ${:.2} MXN\n\
         • Valor Inventario (Venta) : ${:.2} MXN (Utilidad pot.: ${:.2})\n\
         • Ventas Registradas       : {} ticket(s) — ${:.2} MXN\n\
         • Devoluciones Aplicadas   : {} — ${:.2} MXN reembolsados\n\
         ========================================================================",
        categorias.len(),
        activos,
        inactivos,
        alertas_stock,
        valor_costo,
        valor_venta,
        sin_cero_neg((valor_venta - valor_costo).max(0.0)),
        ventas.len(),
        ingresos_totales,
        devoluciones.len(),
        total_reembolsado
    )
}

pub fn generar_plan_reabastecimiento_ia(productos: &[Producto], detalles: &[DetalleVenta]) -> String {
    let mut sb = String::from(
        "========================================================================\n\
         MOTOR IA — PLAN INTELIGENTE DE REABASTECIMIENTO Y PREDICCIÓN DE COMPRA\n\
         ========================================================================\n",
    );
    if productos.is_empty() {
        sb.push_str("Aún no hay productos registrados en el catálogo.\n");
        sb.push_str("Sugerencia IA: Agregue productos en F2 Productos para habilitar la predicción.\n");
        return sb;
    }

    let demanda = unidades_vendidas_por_producto(detalles);
    let mut candidatos: Vec<&Producto> = productos
        .iter()
        .filter(|p| p.esta_activo() && (p.tiene_bajo_stock() || *demanda.get(&p.codigo_producto).unwrap_or(&0) >= 5))
        .collect();

    candidatos.sort_by(|a, b| {
        a.stock_actual.cmp(&b.stock_actual).then_with(|| {
            demanda
                .get(&b.codigo_producto)
                .unwrap_or(&0)
                .cmp(demanda.get(&a.codigo_producto).unwrap_or(&0))
        })
    });

    if candidatos.is_empty() {
        sb.push_str("✅ Estado Óptimo: Todos los productos activos superan su stock mínimo.\n");
        sb.push_str(&format!("Total de productos monitoreados: {}\n", productos.len()));
        return sb;
    }

    let mut inversion_total = 0.0;
    for p in candidatos.iter().take(15) {
        let dem = *demanda.get(&p.codigo_producto).unwrap_or(&0);
        let sugerido = ((p.stock_minimo * 2 + dem) - p.stock_actual).max(p.stock_minimo);
        let costo = (sugerido as f64) * p.precio_compra;
        inversion_total += costo;
        let prioridad = if p.stock_actual <= p.stock_minimo / 2 {
            "[URGENTE]"
        } else if p.stock_actual <= p.stock_minimo {
            "[BAJO STOCK]"
        } else {
            "[ALTA ROTACIÓN]"
        };
        sb.push_str(&format!(
            "{} {} | {}\n   Stock: {} (Mín: {}) | Vendidos: {} | Pedir: {} u. | Costo Est.: ${:.2}\n",
            prioridad, p.codigo_producto, p.nombre, p.stock_actual, p.stock_minimo, dem, sugerido, costo
        ));
    }
    sb.push_str("------------------------------------------------------------------------\n");
    sb.push_str(&format!(
        "Inversión total estimada de reposición prioritaria: ${:.2} MXN\n",
        inversion_total
    ));
    sb
}

pub fn generar_analisis_ventas_ia(productos: &[Producto], ventas: &[Venta], detalles: &[DetalleVenta]) -> String {
    let mut sb = String::from(
        "========================================================================\n\
         MOTOR IA — ANÁLISIS DE VENTAS, TENDENCIAS Y PREDICCIÓN DE DEMANDA\n\
         ========================================================================\n",
    );
    if ventas.is_empty() {
        sb.push_str("Todavía no se registran ventas en la caja.\n");
        sb.push_str("En cuanto realice cobros en F1 Ventas, la IA calculará proyecciones y top productos.\n");
        return sb;
    }

    let suma_ventas: f64 = ventas.iter().map(|v| v.total).sum();
    let mut dias = HashSet::new();
    let mut metodos: HashMap<&str, usize> = HashMap::new();
    for v in ventas {
        dias.insert(v.fecha.as_str());
        *metodos.entry(v.metodo_pago.as_str()).or_insert(0) += 1;
    }

    let ticket_prom = suma_ventas / (ventas.len() as f64);
    let prom_diario = suma_ventas / (dias.len().max(1) as f64);
    let metodo_top = metodos
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .map(|(m, _)| m)
        .unwrap_or("Efectivo");

    sb.push_str(&format!(
        "• Total de Tickets Analizados : {} ventas en {} día(s)\n\
         • Ingreso Bruto Acumulado     : ${:.2} MXN\n\
         • Ticket Promedio por Cliente : ${:.2} MXN\n\
         • Método de Pago Preferido    : {}\n\n\
         PROYECCIÓN PREDICTIVA DE DEMANDA E INGRESOS:\n\
           -> Promedio Diario Observado : ${:.2} MXN / día\n\
           -> Pronóstico Próximos 7 Días: ${:.2} MXN\n\
           -> Pronóstico Próximos 30 Días: ${:.2} MXN\n\n\
         TOP 5 PRODUCTOS LÍDERES EN ROTACIÓN:\n",
        ventas.len(),
        dias.len(),
        suma_ventas,
        ticket_prom,
        metodo_top,
        prom_diario,
        prom_diario * 7.0,
        prom_diario * 30.0
    ));

    let ranking = unidades_vendidas_por_producto(detalles);
    let mut pares: Vec<(String, i32)> = ranking.into_iter().collect();
    pares.sort_by(|a, b| b.1.cmp(&a.1));
    for (cod, cant) in pares.into_iter().take(5) {
        let nom = productos
            .iter()
            .find(|p| p.codigo_producto == cod)
            .map(|p| p.nombre.as_str())
            .unwrap_or(&cod);
        sb.push_str(&format!("  ★ {} — {} unidades vendidas\n", nom, cant));
    }
    sb
}

pub fn responder_consulta_ia(
    pregunta: &str,
    productos: &[Producto],
    ventas: &[Venta],
    detalles: &[DetalleVenta],
    devoluciones: &[Devolucion],
    categorias: &[Categoria],
) -> String {
    let q = pregunta.trim().to_lowercase();
    if q.is_empty() {
        return generar_resumen_ejecutivo_ia(productos, ventas, devoluciones, categorias);
    }
    if q.contains("stock") || q.contains("falt") || q.contains("reabast") || q.contains("pedir") {
        return generar_plan_reabastecimiento_ia(productos, detalles);
    }
    if q.contains("venta") || q.contains("proyecc") || q.contains("top") || q.contains("demanda") {
        return generar_analisis_ventas_ia(productos, ventas, detalles);
    }
    format!(
        "Respuesta IA para: \"{}\"\n\n{}\n\n{}",
        pregunta.trim(),
        generar_resumen_ejecutivo_ia(productos, ventas, devoluciones, categorias),
        generar_plan_reabastecimiento_ia(productos, detalles)
    )
}

pub fn recomendar_para_carrito(productos: &[Producto], carrito: &[DetalleVenta]) -> String {
    if carrito.is_empty() {
        return "Escanea un código de barras o busca un producto para iniciar la venta.".to_string();
    }
    let en_carrito: HashSet<&str> = carrito.iter().map(|c| c.codigo_producto.as_str()).collect();
    if let Some(sug) = productos
        .iter()
        .find(|p| p.esta_activo() && p.stock_actual > 0 && !en_carrito.contains(p.codigo_producto.as_str()))
    {
        format!(
            "Sugerencia IA: Ofrecer también \"{}\" (${:.2} MXN, {} disp.)",
            sug.nombre, sug.precio_venta, sug.stock_actual
        )
    } else {
        "Carrito listo para cobro sin IVA.".to_string()
    }
}

// =========================================================================
// REPORTES Y EXPORTACIÓN (CSV / HTML IMPRIMIBLE)
// =========================================================================

pub fn generar_reporte_texto(
    tipo: &str,
    nombre_tienda: &str,
    productos: &[Producto],
    ventas: &[Venta],
    devoluciones: &[Devolucion],
    categorias: &[Categoria],
) -> String {
    let fecha = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let mut sb = format!(
        "{}\nREPORTE OFICIAL: {}\nGenerado: {}\n========================================================================\n",
        nombre_tienda.to_uppercase(),
        tipo.to_uppercase(),
        fecha
    );

    match tipo {
        "Ventas" => {
            let total_v = sin_cero_neg(ventas.iter().map(|v| v.total).sum());
            let total_com = sin_cero_neg(ventas.iter().map(|v| v.impuestos).sum());
            sb.push_str(&format!(
                "Tickets: {} | Total Vendido: ${:.2} | Com. Tarjeta: ${:.2}\n------------------------------------------------------------------------\n",
                ventas.len(), total_v, total_com
            ));
            for v in ventas {
                sb.push_str(&format!(
                    "{} | {} {} | {:<14} | {:<12} | Total: ${:>8.2} | {}\n",
                    v.folio_venta, v.fecha, v.hora, recortar(&v.cajero, 14), v.metodo_pago, v.total, v.estado
                ));
            }
        }
        "Inventario" => {
            let valor = sin_cero_neg(
                productos
                    .iter()
                    .filter(|p| p.esta_activo())
                    .map(|p| (p.stock_actual as f64) * p.precio_venta)
                    .sum(),
            );
            sb.push_str(&format!(
                "Productos: {} | Valor Venta Total: ${:.2}\n------------------------------------------------------------------------\n",
                productos.len(), valor
            ));
            for p in productos {
                sb.push_str(&format!(
                    "{} | {:<28} | Stock: {:>4} (Mín: {:>3}) | Venta: ${:>7.2} | {}\n",
                    p.codigo_producto,
                    recortar(&p.nombre, 28),
                    p.stock_actual,
                    p.stock_minimo,
                    p.precio_venta,
                    p.estado
                ));
            }
        }
        "Devoluciones" => {
            let total_d = sin_cero_neg(devoluciones.iter().map(|d| d.total_reembolsado).sum());
            sb.push_str(&format!(
                "Devoluciones: {} | Total Reembolsado: ${:.2}\n------------------------------------------------------------------------\n",
                devoluciones.len(), total_d
            ));
            for d in devoluciones {
                sb.push_str(&format!(
                    "{} | Venta: {} | {} {} | {:<8} | ${:>8.2} | {}\n",
                    d.folio_devolucion, d.folio_venta, d.fecha, d.hora, d.tipo_devolucion, d.total_reembolsado, d.motivo
                ));
            }
        }
        _ => {
            sb.push_str(&generar_resumen_ejecutivo_ia(
                productos,
                ventas,
                devoluciones,
                categorias,
            ));
        }
    }
    sb
}

pub fn exportar_reporte_archivo(tipo: &str, contenido_txt: &str) -> std::io::Result<PathBuf> {
    let dir = PathBuf::from("reportes_exportados");
    fs::create_dir_all(&dir)?;
    let marca = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let nombre_base = tipo.replace(' ', "_");
    let ruta_html = dir.join(format!("Reporte_{}_{}.html", nombre_base, marca));
    let html = format!(
        "<!DOCTYPE html><html lang='es'><head><meta charset='utf-8'><title>Reporte {}</title>\
         <style>body{{font-family:Consolas,monospace;background:#f8fafc;padding:24px;}}\
         pre{{background:#fff;border:1px solid #cbd5e1;padding:18px;border-radius:8px;}}</style>\
         </head><body><pre>{}</pre></body></html>",
        tipo,
        contenido_txt
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    );
    fs::write(&ruta_html, html)?;
    Ok(ruta_html)
}

pub fn imprimir_ticket_windows(nombre_base: &str, contenido: &str) -> Result<PathBuf, String> {
    if contenido.trim().is_empty() {
        return Err("No hay contenido de ticket para imprimir.".to_string());
    }
    let dir = PathBuf::from("tickets");
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear carpeta tickets: {}", e))?;
    let marca = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let ruta = dir.join(format!("{}_{}.txt", nombre_base, marca));
    fs::write(&ruta, contenido).map_err(|e| format!("No se pudo guardar ticket: {}", e))?;

    let ruta_abs = fs::canonicalize(&ruta).unwrap_or_else(|_| ruta.clone());
    let ruta_limpia = ruta_abs
        .display()
        .to_string()
        .trim_start_matches(r"\\?\")
        .replace('\'', "''");
    let cmd = format!(
        "Get-Content -LiteralPath '{}' -Raw -Encoding UTF8 | Out-Printer",
        ruta_limpia
    );
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &cmd])
        .output()
        .map_err(|e| format!("No se pudo ejecutar impresión en Windows: {}", e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "Ticket guardado en {}, pero falló la impresora predeterminada: {}",
            ruta.display(),
            err.trim()
        ));
    }
    Ok(ruta)
}
