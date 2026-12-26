//! Fundo dos menus: galáxia espiral + lua. No menu ela está inteira (só trincada);
//! ao entrar num mundo ela se parte (mesma pose da lua do céu, `sky::moon`). Só quads coloridos, ~1,2 mil por quadro.
use crate::hud::quad;
use rc_gfx::{Batch, Pipeline, Vertex};
use std::f32::consts::TAU;

/// Duração da quebra ao entrar no jogo (segundos).
pub const BREAK: f32 = 2.6;

pub fn batch() -> Batch { Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] } }
fn rnd(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(374761393) ^ k.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}
fn poly(b: &mut Batch, p: [(f32, f32, u32); 4]) {
    let i = b.vertices.len() as u32;
    for (x, y, rgba) in p { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
fn a(c: u32, k: f32) -> u32 { (c & !255) | ((c & 255) as f32 * k.clamp(0.0, 1.0)) as u32 }
/// Brilho redondo (ou elíptico) que some na borda.
fn glow(b: &mut Batch, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
    for i in 0..20 {
        let p = |k: f32| { let (s, co) = (k / 20.0 * TAU).sin_cos(); (x + co * rx, y + s * ry, c & !255) };
        let n = b.vertices.len() as u32;   // só um triângulo (o degenerado riscava o Soft)
        for (x, y, rgba) in [(x, y, c), p(i as f32), p(i as f32 + 1.0)] { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
        b.indices.extend([n, n + 1, n + 2]);
    }
}
fn dot(b: &mut Batch, x: f32, y: f32, w: f32, c: u32) { quad(b, x, y, x + w, y + w, c) }

fn galaxy(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    poly(b, [(0.0, 0.0, 0x04040DFF), (w, 0.0, 0x0A0720FF), (w, h, 0x140A2AFF), (0.0, h, 0x070B1CFF)]);
    for (i, c) in [0x5B2A8C50u32, 0x1E4E8C48, 0x8C2A6A30, 0x20707830].into_iter().enumerate() {   // nebulosas
        let k = i as f32;
        glow(b, w * (0.15 + 0.25 * k) + (t * 0.05 + k).sin() * 8.0 * s, h * (0.25 + 0.5 * rnd(i as u32, 1)), w * 0.3, h * 0.28, c);
    }
    for i in 0..220 {   // estrelas: deriva lenta em 3 profundidades + cintilação
        let z = 1.0 + (i % 3) as f32;
        let x = (rnd(i, 2) * w + t * z * 1.2 * s).rem_euclid(w);
        let tw = 0.55 + 0.45 * (t * (1.0 + rnd(i, 4) * 2.0) + i as f32).sin();
        dot(b, x, rnd(i, 3) * h, s * 0.35 * z, a([0xAFC4FFFF, 0xFFFFFFFF, 0xFFE3C0FF][(i % 3) as usize], tw));
    }
    // galáxia espiral inclinada, girando atrás da lua
    let (cx, cy, rr, (sn, cs)) = (w / 2.0, h * 0.28, w.min(h * 1.6) * 0.46, (-0.28f32).sin_cos());
    glow(b, cx, cy, rr * 0.9, rr * 0.4, 0x6A4FB040);
    for i in 0..300 {
        let d = rnd(i, 5).sqrt();
        let ang = (i % 2) as f32 * TAU / 2.0 + d * 4.6 + (rnd(i, 6) - 0.5) * 0.8 + t * 0.05;
        let (x, y) = (ang.cos() * d * rr, ang.sin() * d * rr * 0.34);
        let c = if d < 0.35 { 0xFFE8D0D0 } else if i % 5 == 0 { 0xFF8FC8B0 } else { 0x9DB4FFA0 };
        dot(b, cx + x * cs - y * sn, cy + x * sn + y * cs, s * (0.8 + rnd(i, 7) * 1.1), a(c, 1.5 - d * 0.6));
    }
    let k = (t / 4.0).fract() * 4.0;   // estrela cadente a cada 4 s
    if k < 0.8 {
        let n = (t / 4.0) as u32;
        let (x, y, l) = (w * (0.3 + rnd(n, 8) * 0.7) - k * w * 0.35, h * rnd(n, 9) * 0.4 + k * h * 0.25, 46.0 * s);
        poly(b, [(x, y, 0xFFFFFFE0), (x + l, y - l * 0.45, 0xFFFFFF00), (x + l, y - l * 0.45 + s, 0xFFFFFF00), (x, y + s, 0xFFFFFFE0)]);
    }
}

const CUT: [u32; 16] = [8, 8, 7, 7, 8, 9, 9, 8, 7, 7, 8, 8, 9, 8, 8, 7];
const HOLES: [(i32, i32, i32); 6] = [(3, 3, 2), (12, 4, 1), (4, 11, 1), (11, 11, 2), (2, 7, 0), (13, 14, 0)];
/// Lua 16×16 centrada em (cx, cy), meio-lado `r`. `open`: 0 = inteira, 1 = partida; `crack`: brilho da trinca.
pub fn moon(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, crack: f32, dim: f32, t: f32) {
    let (p, u) = (r / 8.0, r / 7.0);
    glow(b, cx, cy, r * 2.3, r * 2.3, a(0xB9C8FF48, dim));
    let half = |right: bool| -> (f32, f32, f32, f32, f32) {   // (ângulo, pivô x, dx, dy, balanço)
        let bob = (t * 0.9 + if right { 1.7 } else { 0.0 }).sin() * u * 0.25 * open;
        if right { (0.42 * open, cx + r * 0.5, 3.0 * u * open, 1.4 * u * open, bob) } else { (-0.05 * open, cx - r * 0.5, -1.5 * u * open, -0.3 * u * open, bob) }
    };
    let h = [half(false), half(true)];
    let mut px = |x: f32, y: f32, w: f32, right: bool, c: u32| {
        let (ang, ox, dx, dy, bob) = h[right as usize];
        let (sn, cs) = ang.sin_cos();
        let q = |x: f32, y: f32| { let (ix, iy) = (x - ox, y - cy); (ox + dx + ix * cs - iy * sn, cy + dy + bob + ix * sn + iy * cs, c) };
        poly(b, [q(x, y), q(x + w, y), q(x + w, y + w), q(x, y + w)]);
    };
    for j in 0..16u32 {
        for i in 0..16u32 {
            let cut = CUT[j as usize];
            let mut l = 188.0 + (rnd(i + j * 16, 70) * 4.0).floor() * 13.0;
            for &(hx, hy, hr) in &HOLES {
                let k = (i as i32 - hx).abs().max((j as i32 - hy).abs());
                if k <= hr { l -= if k == hr && hr > 0 { 40.0 } else { 62.0 } }
            }
            l -= (i as f32 + j as f32) * 2.2;   // sombreado diagonal
            let mut c = [l, l, l + 14.0].map(|v| (v.clamp(60.0, 245.0) * dim) as u32);
            if (i == cut || i + 1 == cut) && crack > 0.0 {   // magma azul na trinca
                for (v, g) in c.iter_mut().zip([120.0, 220.0, 255.0]) { *v = (*v as f32 + (g * dim - *v as f32) * crack) as u32 }
            }
            px(cx - r + i as f32 * p, cy - r + j as f32 * p, p + 0.5, i >= cut, c[0] << 24 | c[1] << 16 | c[2] << 8 | 255);
        }
    }
}
/// Cacos em órbita; com `open` > 0 eles saltam da fenda.
fn shards(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, dim: f32, t: f32) {
    for i in 0..44u32 {
        let l = (100.0 + rnd(i, 93) * 120.0) * dim;
        let c = (l as u32) << 24 | (l as u32) << 16 | (l as u32 + 10) << 8 | 255;
        let w = r * if i < 8 { 0.09 } else { 0.035 };
        // órbita (anel inclinado) → nuvem na fenda
        let ang = i as f32 / 44.0 * TAU + t * (0.12 + rnd(i, 94) * 0.1);
        let ring = (cx + ang.cos() * r * (1.7 + rnd(i, 95) * 0.3), cy + ang.sin() * r * 0.42 + ang.cos() * r * 0.3);
        if open == 0.0 {
            if i % 2 == 0 || ang.sin() > 0.0 { dot(b, ring.0, ring.1, w * if i < 8 { 0.8 } else { 1.3 }, c) }
        } else {
            let gap = (cx + (rnd(i, 91) - 0.5) * r * 0.8 + (t * 0.5 + i as f32).sin() * r * 0.04, cy + (rnd(i, 90) - 0.5) * r * 2.3 + (t * 0.4 + i as f32 * 2.0).cos() * r * 0.05);
            let burst = (open * (1.0 - open)) * r * 7.0;
            let dir = rnd(i, 96) * TAU;
            dot(b, gap.0 + dir.cos() * burst, gap.1 + dir.sin() * burst * 0.6, w, c);
        }
    }
}
/// Onde fica a lua: (cx, cy, meio-lado). `main` = menu inicial (grande, no alto).
fn place(w: f32, h: f32, s: f32, main: bool) -> (f32, f32, f32) {
    let oy = (h - 240.0 * s) / 2.0;
    if main { (w / 2.0, oy + 54.0 * s, 34.0 * s) } else { (w - 40.0 * s, 34.0 * s, 17.0 * s) }
}
/// Fundo dos menus.
pub fn background(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, main: bool) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, main);
    let (y, dim) = (y + (t * 0.7).sin() * 2.0 * s, if main { 1.0 } else { 0.6 });
    moon(b, x, y, r, 0.0, 0.25 + 0.25 * (t * 1.8).sin(), dim, t);
    shards(b, x, y, r, 0.0, dim, t);
}
/// Fundo com a lua já partida (tela de carregamento).
pub fn broken(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, true);
    moon(b, x, y, r, 1.0, 0.5, 1.0, t);
    shards(b, x, y, r, 1.0, 1.0, t);
}
/// Quadro da quebra; `k` = segundos desde o clique (0..BREAK).
pub fn breaking(w: u32, h: u32, t: f32, k: f32) -> Batch {
    let mut b = batch();
    let (fw, fh, s) = (w as f32, h as f32, rc_core::settings::gui_scale(h));
    galaxy(&mut b, fw, fh, s, t);
    let (x, y, r) = place(fw, fh, s, true);
    let charge = (k / 0.8).min(1.0);                       // 0–0,8 s: trinca acende e treme
    let open = ((k - 0.8) / 1.3).clamp(0.0, 1.0);          // 0,8–2,1 s: parte
    let open = 1.0 - (1.0 - open).powi(3);
    let grow = 1.0 + 0.25 * charge * charge * (3.0 - 2.0 * charge);
    let (y, r) = (y + (fh * 0.46 - y) * charge * (2.0 - charge), r * grow);   // câmera se aproxima
    let shake = if k < 0.8 { charge * charge * 2.5 * s } else { (1.0 - open) * 4.0 * s };
    let (x, y) = (x + (k * 71.0).sin() * shake, y + (k * 93.0).cos() * shake);
    moon(&mut b, x, y, r, open, charge.max(0.5), 1.0, t);
    shards(&mut b, x, y, r, open, 1.0, t);
    if k >= 0.8 {   // onda de choque e clarão
        let q = ((k - 0.8) / 0.9).min(1.0);
        for i in 0..64 {
            let (sn, cs) = (i as f32 / 64.0 * TAU).sin_cos();
            let d = r * (1.0 + q * 4.5);
            dot(&mut b, x + cs * d, y + sn * d * 0.45, 2.0 * s, a(0xBFE4FFFF, 1.0 - q));
        }
        glow(&mut b, x, y, r * 3.0, r * 3.0, a(0xDDF2FFF0, 1.0 - q * 1.6));
    }
    quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, (k - (BREAK - 0.4)) / 0.4));
    b
}
