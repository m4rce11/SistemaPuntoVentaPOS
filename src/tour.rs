use crate::app::{Panel, PosApp};
use crate::models::{PaletaColores, UsuarioPOS};
use eframe::egui;
use std::path::PathBuf;

pub struct TourApp {
    inner: PosApp,
    out_dir: PathBuf,
    step: usize,
    frame_wait: u8,
    requested: bool,
    sizes: Vec<(f32, f32, &'static str)>,
    size_idx: usize,
    start_time: std::time::Instant,
}

impl TourApp {
    pub fn new(out_dir: PathBuf) -> Self {
        let t0 = std::time::Instant::now();
        let inner = PosApp::new();
        eprintln!("TOUR: PosApp::new() took {:?}", t0.elapsed());
        let _ = std::fs::create_dir_all(&out_dir);
        Self {
            inner,
            out_dir,
            step: 0,
            frame_wait: 0,
            requested: false,
            sizes: vec![
                (1280.0, 760.0, "1280x760"),
                (1024.0, 680.0, "1024x680"),
            ],
            size_idx: 0,
            start_time: std::time::Instant::now(),
        }
    }

    fn admin_dummy(&self) -> UsuarioPOS {
        self.inner
            .usuarios
            .iter()
            .find(|u| u.es_administrador())
            .cloned()
            .unwrap_or_else(|| UsuarioPOS {
                id_usuario: "USR-01".into(),
                usuario: "admin".into(),
                nombre_completo: "Administrador Principal".into(),
                clave_hash: String::new(),
                rol: "Administrador".into(),
                perm_ventas: true,
                perm_descuento: true,
                perm_productos: true,
                perm_inventario: true,
                perm_devoluciones: true,
                perm_reportes: true,
                perm_ia: true,
                perm_corte: true,
                perm_admin: true,
                perm_baja_productos: true,
                perm_editar_fondo_caja: true,
                estado: "Activo".into(),
            })
    }

    fn preparar_estado(&mut self) -> Option<&'static str> {
        let admin = self.admin_dummy();
        match self.step {
            0 => {
                self.inner.usuario_actual = None;
                self.inner.panel = Panel::Setup;
                Some("01_setup")
            }
            1 => {
                self.inner.usuario_actual = None;
                self.inner.panel = Panel::Login;
                Some("02_login")
            }
            2 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.paleta = PaletaColores::EleventaAzul;
                self.inner.panel = Panel::Ventas;
                self.inner.venta_tab_derecha = 0;
                if self.inner.venta_carrito.is_empty() {
                    if let Some(p) = self.inner.productos.first().cloned() {
                        crate::panels::agregar_al_carrito_cant(&mut self.inner, &p, 2);
                    }
                }
                Some("03_f1_ventas")
            }
            3 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Productos;
                self.inner.prod_tab = 0;
                Some("04_f2_productos")
            }
            4 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Productos;
                self.inner.prod_tab = 1;
                Some("05_f2_categorias")
            }
            5 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Inventario;
                Some("06_f3_inventario")
            }
            6 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Devoluciones;
                Some("07_f4_devoluciones")
            }
            7 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Reportes;
                Some("08_f5_reportes")
            }
            8 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Ia;
                Some("09_f6_ia")
            }
            9 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.regenerar_resumen_corte();
                self.inner.panel = Panel::Corte;
                Some("10_f7_corte")
            }
            10 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Admin;
                self.inner.admin_tab = 0;
                Some("11_f8_usuarios")
            }
            11 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.panel = Panel::Admin;
                self.inner.admin_tab = 1;
                Some("12_f8_paletas")
            }
            12 => {
                self.inner.usuario_actual = Some(admin);
                self.inner.paleta = PaletaColores::GrafitoOscuro;
                self.inner.panel = Panel::Ventas;
                Some("13_f1_oscuro")
            }
            _ => None,
        }
    }
}

fn guardar_bmp(path: &std::path::Path, img: &egui::ColorImage) {
    let w = img.size[0] as u32;
    let h = img.size[1] as u32;
    let row_stride = ((w * 3 + 3) / 4) * 4;
    let pixel_bytes = row_stride * h;
    let file_size = 54 + pixel_bytes;

    let mut data = Vec::with_capacity(file_size as usize);
    data.extend_from_slice(b"BM");
    data.extend_from_slice(&file_size.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&54u32.to_le_bytes());
    // DIB header (BITMAPINFOHEADER)
    data.extend_from_slice(&40u32.to_le_bytes());
    data.extend_from_slice(&(w as i32).to_le_bytes());
    data.extend_from_slice(&(h as i32).to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&24u16.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&pixel_bytes.to_le_bytes());
    data.extend_from_slice(&2835i32.to_le_bytes());
    data.extend_from_slice(&2835i32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());

    let pad = (row_stride - w * 3) as usize;
    for y in (0..h as usize).rev() {
        for x in 0..w as usize {
            let c = img.pixels[y * (w as usize) + x];
            data.push(c.b());
            data.push(c.g());
            data.push(c.r());
        }
        for _ in 0..pad {
            data.push(0);
        }
    }
    let _ = std::fs::write(path, data);
}

impl eframe::App for TourApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Some(shot) = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            if let Some(nombre) = self.preparar_estado() {
                let (_, _, sz_lbl) = self.sizes[self.size_idx];
                let fname = format!("{}_{}.bmp", sz_lbl, nombre);
                guardar_bmp(&self.out_dir.join(fname), &shot);
            }
            self.requested = false;
            self.frame_wait = 0;
            self.step += 1;
            if self.preparar_estado().is_none() {
                self.size_idx += 1;
                if self.size_idx >= self.sizes.len() {
                    eprintln!("TOUR: finished all screenshots in {:?}", self.start_time.elapsed());
                    self.inner.permitir_cerrar_ahora = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
                self.step = 0;
                let (w, h, _) = self.sizes[self.size_idx];
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                self.frame_wait = 0;
            }
        }

        if let Some(_) = self.preparar_estado() {
            self.inner.update(ctx, frame);
            ctx.request_repaint();
            if !self.requested {
                if self.frame_wait < 4 {
                    self.frame_wait += 1;
                } else {
                    self.requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
                }
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::db::cerrar_conexion_cacheada();
    }
}
