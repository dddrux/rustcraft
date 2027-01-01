//! Celular com câmera (inspirado no do GTA VI): seta para cima tira do bolso, R vira para selfie, clique fotografa.
//! Animações próprias: bolso → braço estendido. Fotos em `fotos/*.png`.
use crate::{hud, model::V3};
use rc_world::flate::{crc32, zlib_compress};
use std::f32::consts::PI;

pub const POSES: [&str; 6] = ["NORMAL", "HANG LOOSE", "PAZ", "JOINHA", "ACENO", "APONTAR"];
const FILTERS: [(&str, u32); 6] = [("SEM FILTRO", 0), ("QUENTE", 0xFF90_2030), ("FRIO", 0x3080_FF30), ("SÉPIA", 0x9060_2060), ("NOITE", 0x0010_4070), ("ROSA", 0xFF50_B030)];

#[derive(Default)]
pub struct Phone {
    pub on: bool,
    pub selfie: bool,
    t: f32, prev: f32,
    pub pose: u8,
    pub zoom: f32,
    filter: usize, grid: bool, pub light: bool,
    /// Pede a foto no próximo quadro (desenhado sem os textos).
    pub shot: bool,
    flash: u8, msg: (String, u8),
}

impl Phone {
    pub fn open(&mut self) { self.on = true; self.selfie = true; self.zoom = 1.0; self.shot = false }
    pub fn close(&mut self) { self.on = false; self.shot = false }
    /// 20 TPS: ~0,45 s para tirar ou guardar.
    pub fn tick(&mut self) {
        self.prev = self.t;
        self.t = (self.t + if self.on { 0.11 } else { -0.14 }).clamp(0.0, 1.0);
        self.flash = self.flash.saturating_sub(1);
        self.msg.1 = self.msg.1.saturating_sub(1);
    }
    pub fn at(&self, a: f32) -> f32 { self.prev + (self.t - self.prev) * a }
    /// Teclas do celular aberto; `false` = deixa o jogo tratar (andar, olhar...).
    pub fn key(&mut self, c: u32) -> bool {
        let step = |v: u8, d: usize, n: usize| ((v as usize + d) % n) as u8;
        match c {
            38 | 8 => self.close(),
            82 => self.selfie = !self.selfie,                          // R
            81 => self.pose = step(self.pose, POSES.len() - 1, POSES.len()),   // Q / E
            69 => self.pose = step(self.pose, 1, POSES.len()),
            84 => self.filter = (self.filter + 1) % FILTERS.len(),     // T
            71 => self.grid = !self.grid,                              // G
            76 => self.light = !self.light,                            // L
            _ => return false,
        }
        true
    }
    pub fn scroll(&mut self, d: i32) { self.zoom = (self.zoom - d.signum() as f32 * 0.2).clamp(1.0, 3.0) }

    /// Visor. Na hora da foto (`shot`) só entram os efeitos que saem na imagem.
    pub fn draw(&self, w: u32, h: u32) -> rc_gfx::Batch {
        let s = rc_core::settings::gui_scale(h);
        let (w, h) = (w as f32, h as f32);
        let mut b = hud::empty_ui();
        if FILTERS[self.filter].1 != 0 { hud::quad(&mut b, 0.0, 0.0, w, h, FILTERS[self.filter].1) }
        for i in 0..4 {   // vinheta leve
            let k = i as f32 * h * 0.012;
            let e = h * 0.012;
            for [x0, y0, x1, y1] in [[k, k, w - k, k + e], [k, h - k - e, w - k, h - k], [k, k + e, k + e, h - k - e], [w - k - e, k + e, w - k, h - k - e]] {
                hud::quad(&mut b, x0, y0, x1, y1, 0x0000_0048 - i * 0x10);
            }
        }
        if self.shot { return b }
        if self.grid {
            for i in 1..3 {
                let (x, y) = (w * i as f32 / 3.0, h * i as f32 / 3.0);
                hud::quad(&mut b, x, 0.0, x + s.max(1.0), h, 0xFFFF_FF50);
                hud::quad(&mut b, 0.0, y, w, y + s.max(1.0), 0xFFFF_FF50);
            }
        }
        let mut lines = vec!["CLIQUE: FOTO".to_string(), format!("R: {}", if self.selfie { "CÂMERA TRASEIRA" } else { "SELFIE" })];
        if self.selfie { lines.push(format!("Q/E: POSE {}/6 {}", self.pose + 1, POSES[self.pose as usize])) }
        lines.push(format!("RODA: ZOOM {:.1}X", self.zoom));
        lines.push(format!("T: {}", FILTERS[self.filter].0));
        lines.push(format!("G: GRADE  L: LUZ {}", if self.light { "ON" } else { "OFF" }));
        lines.push("CIMA: GUARDAR".to_string());
        if cfg!(not(any(target_os = "android", target_os = "ios"))) {
            for (i, l) in lines.iter().enumerate() { hud::put_text(&mut b, 6.0 * s, h - (lines.len() - i) as f32 * 10.0 * s - 4.0 * s, s, l, 0xFFFF_FFFF) }
        }
        if self.msg.1 > 0 { hud::put_text(&mut b, 6.0 * s, 6.0 * s, s, &self.msg.0, 0xFFFF_80FF) }
        if self.flash > 0 { hud::quad(&mut b, 0.0, 0.0, w, h, 0xFFFF_FF00 | (self.flash as u32 * 40).min(255)) }
        b
    }

    /// Salva o quadro capturado (ARGB, de cima para baixo) em `fotos/`.
    pub fn save(&mut self, img: Option<(u32, u32, Vec<u32>)>, dir: &std::path::Path) {
        self.shot = false;
        self.flash = 6;
        let r = img.ok_or(()).and_then(|(w, h, px)| {
            let _ = std::fs::create_dir_all(dir);
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let name = format!("foto_{stamp}.png");
            std::fs::write(dir.join(&name), png(w, h, &px)).map(|_| name).map_err(|_| ())
        });
        self.msg = (match r { Ok(n) => format!("FOTO SALVA: fotos/{n}"), Err(()) => "NÃO FOI POSSÍVEL SALVAR A FOTO".into() }, 60);
    }
}

fn png(w: u32, h: u32, px: &[u32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((w * 3 + 1) * h) as usize);
    for row in px.chunks(w.max(1) as usize) {
        raw.push(0);
        for p in row { raw.extend_from_slice(&p.to_be_bytes()[1..]) }
    }
    let mut head = [w.to_be_bytes(), h.to_be_bytes()].concat();
    head.extend([8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (tag, data) in [(b"IHDR", head), (b"IDAT", zlib_compress(&raw)), (b"IEND", vec![])] {
        out.extend((data.len() as u32).to_be_bytes());
        let mut c = tag.to_vec();
        c.extend(data);
        out.extend_from_slice(&c);
        out.extend(crc32(&c).to_be_bytes());
    }
    out
}

/// Braços `[x, y, z, cotovelo]` com o celular: direito segura, esquerdo faz a pose.
/// `t` 0..1: a mão vai ao bolso (até 0,4) e sobe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn arms(t: f32, selfie: bool, pose: u8, pitch: f32, yaw: f32, age: f32, ra: &mut V3, la: &mut V3, elbow: &mut [f32; 2]) {
    let hold = [-PI / 2.0 + 0.12 + pitch, yaw + 0.48, 0.04, -0.05];
    let (r, l) = if !selfie {
        ([-1.35 + pitch, yaw - 0.35, 0.0, -0.5], Some([-1.35 + pitch, yaw + 0.35, 0.0, -0.5]))
    } else {
        (hold, match pose {
            1 => Some([-1.05, yaw + 0.25, 0.0, -1.35]),                    // hang loose junto ao queixo
            2 => Some([-1.3, yaw + 0.05, 0.0, -1.15]),                     // paz
            3 => Some([-1.15, yaw + 0.15, -0.15, -0.6]),                    // joinha
            4 => Some([-1.35, yaw + 0.05, 0.25 * (age * 0.8).sin(), -1.15]),  // aceno
            5 => Some([-1.55 + pitch, yaw + 0.3, 0.0, 0.0]),                // apontar
            _ => None,
        })
    };
    let pocket = [0.25, 0.0, 0.12, -0.6];
    let ease = |k: f32| k * k * (3.0 - 2.0 * k);
    let from = [ra[0], ra[1], ra[2], elbow[0]];
    let v: [f32; 4] = std::array::from_fn(|i| if t < 0.4 { from[i] + (pocket[i] - from[i]) * ease(t / 0.4) } else { pocket[i] + (r[i] - pocket[i]) * ease((t - 0.4) / 0.6) });
    *ra = [v[0], v[1], v[2]];
    elbow[0] = v[3];
    if let Some(l) = l {
        let k = ease(((t - 0.4) / 0.6).max(0.0));
        for i in 0..3 { la[i] += (l[i] - la[i]) * k }
        elbow[1] += (l[3] - elbow[1]) * k;
    }
}

/// Mão esquerda `(min, max, dobrado)` no espaço do braço, com a anatomia do mod `Fingers1_0`:
/// dedos de 1x1x3 empilhados em z (indicador na frente, mínimo atrás), dobrados por cima da palma;
/// polegar de 1x1x2 por dentro. Esticar = girar o dedo no nó (coluna de fora) até ficar reto.
pub(crate) fn hand(pose: u8) -> Vec<(V3, V3, bool)> {
    let (up, thumb) = match pose { 1 => ([false, false, false, true], true), 2 => ([true, true, false, false], false), 3 => ([false; 4], true), 4 => ([true; 4], true), _ => ([true, false, false, false], false) };
    let mut v = vec![([-1.0, 7.0, -2.0], [3.0, 9.0, 2.0], false), ([-1.0, 9.0, -2.0], [0.0, 10.0, -1.0], false)];
    for (i, up) in up.into_iter().enumerate() {
        let z = -2.0 + i as f32;
        if !up { v.push(([0.0, 9.0, z + 0.04], [3.0, 10.0, z + 0.96], i % 2 == 1)); continue }
        let lean = match (pose, i) { (2, 0) => -0.5, (2, 1) => 0.5, _ => 0.0 };   // paz abre em V
        let tip = if i == 3 { 11.6 } else { 12.0 };
        v.push(([2.0, 9.0, z + 0.08 + lean * 0.3], [3.0, 10.5, z + 0.92 + lean * 0.3], false));
        v.push(([2.0, 10.5, z + 0.08 + lean], [3.0, tip, z + 0.92 + lean], false));
    }
    match (pose, thumb) {
        (3, _) => v.push(([0.0, 7.6, -4.2], [1.0, 8.6, -2.0], false)),      // joinha: para cima
        (_, true) => v.push(([-3.0, 7.8, -2.0], [-1.0, 8.8, -1.0], false)), // aberto para dentro
        _ => v.push(([-1.0, 9.0, -1.0], [0.0, 10.0, 0.0], false)),          // recolhido (como no mod)
    }
    // mão erguida: gira o punho para a palma olhar para a lente
    if matches!(pose, 1 | 2 | 4) { for (a, b, _) in &mut v { (*a, *b) = ([1.0 + a[2], a[1], 1.0 - b[0]], [1.0 + b[2], b[1], 1.0 - a[0]]) } }
    v
}
