//! Fundo dos menus: galáxia espiral + a lua quadrada do jogo (`sky::moon_texel`) em 3D. No menu ela está inteira
//! (só trincada); ao entrar num mundo ela se parte ao meio, na mesma pose da lua do céu.
use crate::hud::quad;
use rc_gfx::{Batch, Pipeline, Vertex};
use std::f32::consts::TAU;
use crate::sky::moon_texel;

/// Duração da quebra ao entrar no jogo (segundos).
pub const BREAK: f32 = 4.2;
/// Instante do estouro (casado com `assets/sounds/explosion/lua.wav`).
const BLAST: f32 = 1.85;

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

fn rgb(c: u32, k: f32, add: [f32; 3]) -> u32 {
    let q = |sh: u32, p: f32| (((c >> sh) & 255) as f32 * k + p).clamp(0.0, 255.0) as u32;
    q(24, add[0]) << 24 | q(16, add[1]) << 16 | q(8, add[2]) << 8 | 255
}
fn tri(b: &mut Batch, p: [(f32, f32, u32); 3]) {
    let n = b.vertices.len() as u32;
    for (x, y, rgba) in p { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([n, n + 1, n + 2]);
}
/// Pose de uma metade, nas unidades do céu (meio-lado = 7, y para baixo).
#[derive(Clone, Copy)]
struct Half { ang: f32, pivot: f32, mx: f32, my: f32, tumble: f32 }
struct Cam { cx: f32, cy: f32, u: f32, yaw: f32, pitch: f32 }
impl Cam {
    /// Leva um ponto de uma metade à tela: (x, y, z).
    fn at(&self, h: &Half, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let (sn, cs) = h.ang.sin_cos();
        let (dx, dy) = (x - h.pivot, y);
        let (x, y) = (dx * cs - dy * sn, dx * sn + dy * cs);
        let (sn, cs) = h.tumble.sin_cos();   // cambalhota em torno do próprio eixo vertical
        let (x, z) = (x * cs + z * sn + h.pivot + h.mx, z * cs - x * sn);
        let y = y + h.my;
        let (sn, cs) = self.yaw.sin_cos();
        let (x, z) = (x * cs + z * sn, z * cs - x * sn);
        let (sn, cs) = self.pitch.sin_cos();
        let (y, z) = (y * cs + z * sn, z * cs - y * sn);
        let k = 60.0 / (60.0 - z);
        (self.cx + x * self.u * k, self.cy + y * self.u * k, z)
    }
}
/// Lua quadrada de meio-lado `r` px. `open`: 0 = inteira, 1 = partida (pose do céu); `crack`: brilho da fenda.
pub fn moon(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, crack: f32, dim: f32, t: f32) {
    const P: f32 = 7.0 / 8.0;   // lado de um pixel
    const D: f32 = 1.7;         // meia espessura
    let cam = Cam { cx, cy, u: r / 7.0, yaw: (t * 0.6).sin() * (0.34 - 0.18 * open.min(1.0)), pitch: -0.14 };
    let spin = (1.0 - open).max(0.0) * open * 3.2;
    let bob = |i: f32| (t * 1.1 + i).sin() * 0.25 * open;
    let halves = [Half { ang: 0.0, pivot: -3.5, mx: -1.8 * open, my: 0.3 * open + bob(0.0), tumble: -spin }, Half { ang: -0.42 * open, pivot: 3.5, mx: 3.6 * open, my: -1.6 * open + bob(1.9), tumble: spin }];
    glow(b, cx, cy, r * 2.1, r * 2.1, a(0xC9D8FF44, dim));
    let tex: [(u32, bool); 256] = std::array::from_fn(|n| moon_texel(n as u32 % 16, n as u32 / 16));
    let side = |i: i32, j: i32| if (0..16).contains(&i) && (0..16).contains(&j) { Some(tex[(j * 16 + i) as usize].1) } else { None };
    let mut q: Vec<(f32, [(f32, f32, u32); 4])> = Vec::with_capacity(360);
    let mut face = |p: [(f32, f32, f32); 4], c: [u32; 4]| {
        // área com sinal: descarta faces de costas
        if (p[1].0 - p[0].0) * (p[3].1 - p[0].1) - (p[1].1 - p[0].1) * (p[3].0 - p[0].0) <= 0.0 { return }
        q.push(((p[0].2 + p[1].2 + p[2].2 + p[3].2) / 4.0, std::array::from_fn(|k| (p[k].0, p[k].1, c[k]))));
    };
    for j in 0..16i32 {
        for i in 0..16i32 {
            let (col, right) = tex[(j * 16 + i) as usize];
            let h = &halves[right as usize];
            let (x, y) = (-7.0 + i as f32 * P, -7.0 + j as f32 * P);
            let (x1, y1) = (x + P + 0.02, y + P + 0.02);
            let at = |x, y, z| cam.at(h, x, y, z);
            // frente: a textura do jogo; a beira da fenda pega o calor do magma
            let near = side(i - 1, j) == Some(!right) || side(i + 1, j) == Some(!right);
            let heat = if near { crack } else { 0.0 };
            let c = rgb(col, dim * (1.0 - heat * 0.55), [heat * 60.0, heat * 150.0, heat * 190.0]);
            face([at(x, y, D), at(x1, y, D), at(x1, y1, D), at(x, y1, D)], [c; 4]);
            // laterais só onde não há vizinho da mesma metade
            for (di, dj, e) in [(0, -1, [(x1, y), (x, y)]), (1, 0, [(x1, y1), (x1, y)]), (0, 1, [(x, y1), (x1, y1)]), (-1, 0, [(x, y), (x, y1)])] {
                let n = side(i + di, j + dj);
                if n == Some(right) || (n.is_some() && open <= 0.001) { continue }
                let (front, back) = if n.is_some() {   // fratura: magma que esfria para o fundo
                    let k = (0.35 + crack * 0.65) * (0.9 + 0.1 * (t * 5.0 + (i + j) as f32).sin());
                    (rgb(col, 0.35 * dim, [220.0 * k, 190.0 * k, 190.0 * k]), rgb(col, 0.18 * dim, [150.0 * k, 45.0 * k, 10.0]))
                } else { let k = if dj < 0 { 0.72 } else if di < 0 { 0.55 } else { 0.34 }; (rgb(col, k * dim, [0.0; 3]), rgb(col, k * 0.6 * dim, [0.0; 3])) };
                face([at(e[0].0, e[0].1, D), at(e[0].0, e[0].1, -D), at(e[1].0, e[1].1, -D), at(e[1].0, e[1].1, D)], [front, back, back, front]);
            }
        }
    }
    q.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (_, p) in q { poly(b, p) }
    // fragmentos quadrados flutuando na fenda, como no céu
    if open > 0.05 {
        for i in 0..26u32 {
            let k = open.min(1.0);
            let x = ((rnd(i, 91) - 0.5) * 4.0 + 0.6 + (t * 0.5 + i as f32).sin() * 0.3) * k;
            let y = ((rnd(i, 90) - 0.5) * 15.4 + (t * 0.4 + i as f32 * 2.0).cos() * 0.4) * k;
            let w = P * if i < 5 { 0.9 } else { 0.4 };
            let (sn, cs) = (i as f32 + t * (rnd(i, 92) - 0.5) * 2.0).sin_cos();
            let l = 110.0 + rnd(i, 93) * 90.0;
            let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (cx + (x + (a * cs - b * sn) * w / 2.0) * cam.u, cy + (y + (a * sn + b * cs) * w / 2.0) * cam.u));
            poly(b, p.map(|(x, y)| (x, y, rgb(0xFFFFFFFF, l * dim / 255.0, [0.0, 0.0, 6.0]))));
        }
    }
}
/// Onde fica a lua: (cx, cy, meio-lado). `main` = menu inicial (grande, no alto).
fn place(w: f32, h: f32, s: f32, main: bool) -> (f32, f32, f32) {
    let oy = (h - 240.0 * s) / 2.0;
    if main { (w / 2.0, oy + 52.0 * s, 30.0 * s) } else { (w - 34.0 * s, 34.0 * s, 13.0 * s) }
}
/// Fundo dos menus.
pub fn background(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, main: bool) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, main);
    let y = y + (t * 0.7).sin() * 2.0 * s;
    moon(b, x, y, r, 0.0, 0.3 + 0.2 * (t * 1.8).sin(), if main { 1.0 } else { 0.65 }, t);
}
/// Fundo com a lua já partida (tela de carregamento).
pub fn broken(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, true);
    moon(b, x, y, r, 1.0, 0.45, 1.0, t);
}
/// Raios de luz e arcos elétricos saindo da fenda (vertical) da lua.
fn rift(b: &mut Batch, cx: f32, cy: f32, r: f32, k: f32, t: f32) {
    for i in 0..14u32 {
        let y = cy + (rnd(i, 40) - 0.5) * r * 1.9;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let ang = (rnd(i, 41) - 0.5) * 1.1 + (t * 1.3 + i as f32).sin() * 0.12;
        let len = r * (1.2 + rnd(i, 42) * 2.4) * k;
        let (ex, ey) = (cx + side * ang.cos() * len, y + ang.sin() * len);
        let wd = r * (0.05 + rnd(i, 43) * 0.12);
        tri(b, [(cx, y, a(0xD8F2FF90, k)), (ex, ey - wd, 0x66AAFF00), (ex, ey + wd, 0x66AAFF00)]);
    }
    let step = (t * 14.0) as u32;   // os arcos saltam 14x por segundo
    for arc in 0..4u32 {
        let mut p = (cx, cy + (rnd(arc, step) - 0.5) * r * 1.8);
        let side = if arc % 2 == 0 { 1.0 } else { -1.0 };
        for n in 0..7u32 {
            let q = (p.0 + side * r * 0.2 * (0.5 + rnd(n + arc * 9, step + 1)), p.1 + (rnd(n + arc * 9, step + 2) - 0.5) * r * 0.45);
            let (w, c) = (r * 0.022, a(0xCFEAFFFF, k * (1.0 - n as f32 / 8.0)));
            poly(b, [(p.0, p.1 - w, c), (q.0, q.1 - w, c), (q.0, q.1 + w, c), (p.0, p.1 + w, c)]);
            p = q;
        }
    }
}
/// Faíscas com rastro e gravidade zero, jorrando da fenda.
fn sparks(b: &mut Batch, cx: f32, cy: f32, r: f32, q: f32) {
    for i in 0..150u32 {
        let life = 1.0 - q / (0.6 + rnd(i, 85) * 1.6);
        if life <= 0.0 { continue }
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let ang = (rnd(i, 81) - 0.5) * 2.4;
        let (vx, vy, drag) = (side * ang.cos(), ang.sin(), 1.6 + rnd(i, 84));
        let sp = r * (2.0 + rnd(i, 83).powi(2) * 8.0);
        let at = |q: f32| { let d = sp * (1.0 - (-q.max(0.0) * drag).exp()) / drag; (cx + vx * d, cy + (rnd(i, 82) - 0.5) * r * 1.8 + vy * d) };
        let (h, tail) = (at(q), at(q - 0.06));
        let w = r * (0.008 + rnd(i, 86) * 0.016);
        let c = rgb(0xFFFFFFFF, 1.0, [0.0, -175.0 * (1.0 - life), -235.0 * (1.0 - life)]);
        tri(b, [(h.0 - vy * w, h.1 + vx * w, a(c, life * 1.5)), (h.0 + vy * w, h.1 - vx * w, a(c, life * 1.5)), (tail.0, tail.1, c & !255)]);
    }
}
/// Anel de choque fino e inclinado.
fn ring3d(b: &mut Batch, cx: f32, cy: f32, rad: f32, wd: f32, tilt: f32, c: u32) {
    let (ts, tc) = tilt.sin_cos();
    let at = |i: u32, d: f32| { let (s, co) = (i as f32 / 72.0 * TAU).sin_cos(); let (x, y) = (co * d, s * d * 0.3); (cx + x * tc - y * ts, cy + x * ts + y * tc) };
    for i in 0..72 {
        let (a0, a1, b1, b0) = (at(i, rad), at(i + 1, rad), at(i + 1, rad - wd), at(i, rad - wd));
        poly(b, [(a0.0, a0.1, c), (a1.0, a1.1, c), (b1.0, b1.1, c & !255), (b0.0, b0.1, c & !255)]);
    }
}
/// Quadro da quebra; `k` = segundos desde o clique (0..BREAK).
pub fn breaking(w: u32, h: u32, t: f32, k: f32) -> Batch {
    let mut b = batch();
    let (fw, fh, s) = (w as f32, h as f32, rc_core::settings::gui_scale(h));
    galaxy(&mut b, fw, fh, s, t);
    let (x, y, r) = place(fw, fh, s, true);
    let charge = (k / 1.6).min(1.0);                        // 0–1,6 s: a fenda acende e a lua treme
    let near = 1.0 - (1.0 - (k / 1.7).min(1.0)).powi(3);    // câmera se aproxima
    let q = (k - BLAST).max(0.0);
    let boom = k >= BLAST;
    let hold = if boom { 0.0 } else { ((k - 1.6) / (BLAST - 1.6)).clamp(0.0, 1.0) };   // silêncio antes do estouro
    let y = y + (fh * 0.46 - y) * near;
    let r = r * (1.0 + 0.25 * near) * (1.0 - 0.09 * hold);
    let shake = if boom { 8.0 * s * (-q * 4.0).exp() } else { charge * charge * 2.0 * s * (1.0 - hold) };
    let (x, y) = (x + (k * 71.0).sin() * shake, y + (k * 97.0).cos() * shake);
    quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, 0.5 * charge * (1.0 - q)));   // o céu escurece antes
    if !boom {
        glow(&mut b, x, y, r * 2.2, r * 2.6, a(0x5FB4FF70, charge * charge));
        rift(&mut b, x, y, r, charge * charge * charge * (1.0 - hold * 0.7), k);
        for i in 0..50u32 {   // poeira sugada para a fenda, em riscos
            let f = (rnd(i, 98) - k * 1.2).rem_euclid(1.0);
            let (sn, cs) = (rnd(i, 99) * TAU).sin_cos();
            let (d0, d1) = (r * (1.2 + f * 2.6), r * (1.35 + f * 2.9));
            tri(&mut b, [(x + cs * d0, y + sn * d0, a(0xCFEAFFFF, charge * (1.0 - f))), (x + cs * d1 - sn * s, y + sn * d1 + cs * s, 0x66AAFF00), (x + cs * d1 + sn * s, y + sn * d1 - cs * s, 0x66AAFF00)]);
        }
        moon(&mut b, x, y, r, 0.0, charge, 1.0 + hold * 0.2, t);
    } else {
        let open = 1.0 - (-q * 3.6).exp() * (q * 5.0).cos();   // salta, passa um pouco do ponto e assenta
        let fade = (-q * 1.6).exp();
        glow(&mut b, x, y, r * 1.4, r * (2.4 + q), a(0x8FCBFFC0, 0.25 + fade));
        rift(&mut b, x, y, r * (1.0 + q * 0.4), fade, k);
        for (delay, tilt, c) in [(0.0, -0.16, 0xFFF4E0E0u32), (0.16, 0.22, 0x8FB8FFB0)] {
            let p = ((q - delay) / 1.1).clamp(0.0, 1.0);
            if p > 0.0 && p < 1.0 { ring3d(&mut b, x, y, r * (1.0 + 6.0 * (1.0 - (1.0 - p).powi(3))), r * (0.5 - 0.35 * p), tilt, a(c, 1.0 - p)) }
        }
        moon(&mut b, x, y, r, open, 0.45 + fade * 0.55, 1.0, t);
        sparks(&mut b, x, y, r, q);
        glow(&mut b, x, y, fw * 0.55, r * 0.07, a(0xE8F6FFF0, 1.0 - q * 1.4));   // risco de lente
        if q < 0.3 { quad(&mut b, 0.0, 0.0, fw, fh, a(0xF4FAFFFF, 1.0 - q / 0.3)) }   // clarão
    }
    if k > BREAK - 0.5 { quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, (k - (BREAK - 0.5)) / 0.5)) }
    b
}
