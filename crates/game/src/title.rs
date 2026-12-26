//! Menus e entrada no mundo, em 2D: céu (nebulosa + galáxia), a lua quadrada do jogo (`sky::moon_texel`) e os
//! efeitos. Luz, plasma e poeira são "shaders" na CPU: grades com ruído por vértice, somando luz de verdade
//! e pintando a tela uma vez só (barato até no Soft).
use crate::hud::quad;
use crate::sky::moon_texel;
use rc_gfx::{Batch, Pipeline, Vertex};
use std::f32::consts::TAU;

/// Duração da quebra ao entrar no jogo (segundos).
pub const BREAK: f32 = 4.2;
/// Instante do estouro (casado com `assets/sounds/explosion/lua.wav`).
const BLAST: f32 = 1.85;

fn rnd(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(374761393) ^ k.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}
fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let h = |a: i32, b: i32| rnd((ix as i32 + a) as u32, (iy as i32 + b) as u32);
    let (p, q) = (h(0, 0) + (h(1, 0) - h(0, 0)) * sx, h(0, 1) + (h(1, 1) - h(0, 1)) * sx);
    p + (q - p) * sy
}
fn fbm(x: f32, y: f32) -> f32 { noise(x, y) * 0.55 + noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3 + noise(x * 4.3 + 1.7, y * 4.3 + 9.2) * 0.15 }
fn smooth(v: f32) -> f32 { let v = v.clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) }
/// Cor 0..1 + alfa → RGBA.
fn col(c: [f32; 3], al: f32) -> u32 { let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32; q(c[0]) << 24 | q(c[1]) << 16 | q(c[2]) << 8 | q(al) }
fn a(c: u32, k: f32) -> u32 { (c & !255) | ((c & 255) as f32 * k.clamp(0.0, 1.0)) as u32 }

fn batch() -> Batch { Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] } }
fn vert(b: &mut Batch, x: f32, y: f32, rgba: u32) { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
fn poly(b: &mut Batch, p: [(f32, f32, u32); 4]) {
    let i = b.vertices.len() as u32;
    for (x, y, c) in p { vert(b, x, y, c) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
fn tri(b: &mut Batch, p: [(f32, f32, u32); 3]) {
    let i = b.vertices.len() as u32;
    for (x, y, c) in p { vert(b, x, y, c) }
    b.indices.extend([i, i + 1, i + 2]);
}
/// Brilho elíptico que some na borda.
fn glow(b: &mut Batch, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
    for i in 0..16 {
        let p = |k: i32| { let (s, co) = (k as f32 / 16.0 * TAU).sin_cos(); (x + co * rx, y + s * ry, c & !255) };
        tri(b, [(x, y, c), p(i), p(i + 1)]);
    }
}
/// Grade `nx`×`ny` sobre o retângulo, com a cor calculada por vértice.
fn field(b: &mut Batch, [x0, y0, x1, y1]: [f32; 4], nx: u32, ny: u32, f: impl Fn(f32, f32) -> u32) {
    let base = b.vertices.len() as u32;
    for j in 0..=ny { for i in 0..=nx { let (x, y) = (x0 + (x1 - x0) * i as f32 / nx as f32, y0 + (y1 - y0) * j as f32 / ny as f32); vert(b, x, y, f(x, y)) } }
    for j in 0..ny { for i in 0..nx { let k = base + j * (nx + 1) + i; b.indices.extend([k, k + 1, k + nx + 2, k, k + nx + 2, k + nx + 1]) } }
}

/// Luz da cena sobre o céu: centro e tamanho da lua, halo, raios, anel de choque (raio em `r`) e escurecimento.
#[derive(Clone, Copy, Default)]
struct Light { x: f32, y: f32, r: f32, halo: f32, rays: f32, ring: f32, amp: f32, dark: f32, split: f32 }
fn space(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, l: Light) {
    let (gs, gc) = (-0.3f32).sin_cos();
    field(b, [0.0, 0.0, w, h], 96, 54, |x, y| {
        let (u, v) = (x / h, (y + if x < l.x { l.split } else { -l.split }) / h);
        // nebulosa: ruído distorcido por ruído (filamentos) e faixas escuras de poeira
        let warp = fbm(u * 2.2 + t * 0.012, v * 2.2);
        let n = fbm(u * 3.0 + warp * 2.4, v * 3.0 + warp * 1.6 - t * 0.008);
        let cloud = smooth((n - 0.38) * 2.6);
        let hue = smooth((noise(u * 1.3 + 4.0, v * 1.3) - 0.3) * 2.2);
        let mut c = [0.014 + cloud * (0.20 - 0.14 * hue), 0.014 + cloud * (0.05 + 0.13 * hue), 0.045 + cloud * (0.27 - 0.02 * hue)];
        // galáxia espiral inclinada em volta da lua
        let (dx, dy) = ((x - l.x) / h, (y - l.y) / h);
        let (gx, gy) = (dx * gc - dy * gs, (dx * gs + dy * gc) / 0.34);
        let d = (gx * gx + gy * gy).sqrt();
        let arm = (0.5 + 0.5 * (2.0 * gy.atan2(gx) - d * 11.0 + t * 0.15).cos()).powi(3);
        let g = (-d * 3.2).exp() * (0.15 + arm) * (0.35 + n * 1.2);
        for (c, k) in c.iter_mut().zip([0.55, 0.45, 0.75]) { *c += g * k }
        // luz da lua/estouro: halo, raios volumétricos e onda de choque
        let (px, py) = ((x - l.x) / l.r.max(1.0), (y - l.y) / l.r.max(1.0));
        let dist = (px * px + py * py).sqrt();
        let mut e = l.halo * (-dist * 0.85).exp();
        if l.rays > 0.0 && dist > 0.01 {
            let (ax, ay) = (px / dist, py / dist);
            let ray = noise(ax * 7.0 + t * 0.7, ay * 7.0 - t * 0.5).powi(4) * 2.2;
            e += l.rays * ray * (-dist * 0.28).exp() * (0.35 + 0.65 * ax.abs());
        }
        if l.amp > 0.0 {
            let rd = (px * px + py * py * 2.6).sqrt() * (1.0 + (noise(px * 2.0, py * 2.0 + t) - 0.5) * 0.16);
            let k = (rd - l.ring) / (0.25 + l.ring * 0.07);
            e += l.amp * ((-k * k).exp() + if k < 0.0 { 0.25 * (k * 0.45).exp() } else { 0.0 });
        }
        for (c, k) in c.iter_mut().zip([0.45, 0.68, 1.0]) { *c = *c * (1.0 - l.dark) + e * k + (e - 0.7).max(0.0) * 0.6 }
        col(c, 1.0)
    });
    for i in 0..190u32 {   // estrelas em 3 profundidades; as maiores ganham cruz de difração
        let z = 1.0 + (i % 3) as f32;
        let (x, y) = ((rnd(i, 2) * w + t * z * 0.9 * s).rem_euclid(w), rnd(i, 3) * h);
        let tw = (0.6 + 0.4 * (t * (1.0 + rnd(i, 4) * 2.5) + i as f32).sin()) * (1.0 - l.dark * 0.6);
        let c = a([0xBCD0FFFF, 0xFFFFFFFF, 0xFFE2C0FF][(i % 3) as usize], tw);
        let d = s * 0.3 * z;
        quad(b, x, y, x + d, y + d, c);
        if i % 23 == 0 {
            let (e, m) = (5.0 * s * tw, d / 2.0);
            for (ex, ey) in [(e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)] { tri(b, [(x + m - ey.signum() * m * (ex == 0.0) as u8 as f32, y + m - m * (ey == 0.0) as u8 as f32, c), (x + m + ex, y + m + ey, c & !255), (x + m + m * (ex == 0.0) as u8 as f32, y + m + m * (ey == 0.0) as u8 as f32, c)]) }
        }
    }
}

/// Lua quadrada de meio-lado `r` px. `open`: 0 = inteira, 1 = partida (pose do céu); `crack`: calor da fenda.
pub fn moon(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, crack: f32, dim: f32, t: f32) {
    let (u, p) = (r / 7.0, 0.875);
    let tex: [(u32, bool); 256] = std::array::from_fn(|n| moon_texel(n as u32 % 16, n as u32 / 16));
    let bob = |i: f32| (t * 1.1 + i).sin() * 0.22 * open;
    let pose = [(0.0f32, -3.5, -1.8 * open, 0.3 * open + bob(0.0)), (-0.42 * open, 3.5, 3.6 * open, -1.6 * open + bob(1.9))];
    let at = |right: bool, x: f32, y: f32| {
        let (ang, pv, mx, my) = pose[right as usize];
        let (sn, cs) = ang.sin_cos();
        (cx + (pv + mx + (x - pv) * cs - y * sn) * u, cy + (my + (x - pv) * sn + y * cs) * u)
    };
    for n in 0..256 {
        let (i, j) = (n % 16, n / 16);
        let (c, right) = tex[n];
        let (x, y) = (-7.0 + i as f32 * p, -7.0 + j as f32 * p);
        // distância (em pixels) até a fenda, na linha
        let edge = (0..16).filter(|&k| tex[j * 16 + k].1 != right).map(|k| (k as i32 - i as i32).abs()).min().unwrap_or(9);
        let heat = crack * if edge == 1 { 0.75 } else if edge == 2 { 0.3 } else if edge == 3 { 0.1 } else { 0.0 };
        let v = [(c >> 24) & 255, (c >> 16) & 255, (c >> 8) & 255].map(|v| v as f32 / 255.0);
        // volume: luz vinda de cima à esquerda
        let corner = |dx: f32, dy: f32| {
            let shade = (1.06 - (i as f32 + dx + (j as f32 + dy) * 1.4) * 0.011) * dim;
            let q = at(right, x + dx * (p + 0.03), y + dy * (p + 0.03));
            (q.0, q.1, col([v[0] * shade + heat * 0.15, v[1] * shade + heat * 0.55, v[2] * shade + heat * 0.9], 1.0))
        };
        poly(b, [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)]);
        if edge == 1 && crack > 0.0 {   // borda em brasa azul com halo, seguindo o serrilhado
            let (side, ex) = if right { (-1.0, x) } else { (1.0, x + p) };
            let flick = crack * (0.8 + 0.2 * noise(j as f32 * 0.7, t * 7.0));
            for (wd, c) in [(0.22, a(0xF2FCFFFF, flick)), (1.3 * (0.3 + open.min(1.0)), a(0x4FB0FF90, flick))] {
                let (p0, p1, p2, p3) = (at(right, ex, y), at(right, ex + side * wd, y), at(right, ex + side * wd, y + p), at(right, ex, y + p));
                poly(b, [(p0.0, p0.1, c), (p1.0, p1.1, c & !255), (p2.0, p2.1, c & !255), (p3.0, p3.1, c)]);
            }
        }
    }
}

/// Pedras da lua (quadradas, com as cores da textura) e faíscas com rastro saindo da fenda.
fn debris(b: &mut Batch, cx: f32, cy: f32, r: f32, q: f32, t: f32) {
    let fly = |i: u32, k: u32, speed: f32, q: f32| {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let ang = (rnd(i, k) - 0.5) * 2.3;
        let drag = 1.4 + rnd(i, k + 1);
        let d = r * speed * (1.0 - (-q.max(0.0) * drag).exp()) / drag;
        (cx + side * ang.cos() * d, cy + (rnd(i, k + 2) - 0.5) * r * 1.8 + ang.sin() * d)
    };
    for i in 0..46u32 {
        let (x, y) = fly(i, 50, 1.0 + rnd(i, 53).powi(2) * 6.0, q);
        let big = rnd(i, 54).powi(3);
        let (sn, cs) = (rnd(i, 55) * TAU + q.min(3.0) * (rnd(i, 56) - 0.5) * 9.0 + t * 0.3).sin_cos();
        let w = r * (0.025 + big * 0.11);
        let c = moon_texel(i % 16, (i * 7) % 16).0;
        let p = [(-1.0, -1.0, 1.0), (1.0, -1.0, 0.85), (1.0, 1.0, 0.45), (-1.0, 1.0, 0.65)].map(|(a, b, k): (f32, f32, f32)| {
            (x + (a * cs - b * sn) * w, y + (a * sn + b * cs) * w, col([24, 16, 8].map(|sh| ((c >> sh) & 255) as f32 / 255.0 * k), 1.0))
        });
        poly(b, p);
    }
    for i in 0..170u32 {
        let life = 1.0 - q / (0.5 + rnd(i, 85) * 1.7);
        if life <= 0.0 { continue }
        let sp = 3.0 + rnd(i, 83).powi(2) * 10.0;
        let (h, tail) = (fly(i, 60, sp, q), fly(i, 60, sp, q - 0.05));
        let (dx, dy) = (h.0 - tail.0, h.1 - tail.1);
        let w = r * (0.012 + rnd(i, 86) * 0.02);
        for n in 0..3 {   // rastro de pixels
            let f = n as f32 / 3.0;
            let (px, py, e) = (h.0 - dx * f, h.1 - dy * f, w * (1.0 - f));
            quad(b, px - e, py - e, px + e, py + e, col([0.45 + life, 0.75 + life * 0.4, 1.0], life * 1.6 * (1.0 - f)));
        }
    }
}
/// Logo do jogo (retângulos gerados de um PNG: u16 largura, altura; depois x, y, w, h, RGBA), com um brilho que passa.
pub fn logo(b: &mut Batch, cx: f32, y: f32, width: f32) {
    let d: &[u8] = include_bytes!("../../../assets/logo.bin");
    let n = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]) as f32;
    let k = width / n(0);
    let x = cx - width / 2.0;
    for i in (4..d.len()).step_by(12) {
        quad(b, x + n(i) * k, y + n(i + 2) * k, x + (n(i) + n(i + 4)) * k, y + (n(i + 2) + n(i + 6)) * k, u32::from_be_bytes([d[i + 8], d[i + 9], d[i + 10], d[i + 11]]));
    }
}
/// Estrelas cadentes: 3 camadas em tempos próprios; rastro curvo que afina, cabeça com halo e brasas soltas.
fn meteors(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, dim: f32) {
    for (lane, period) in [2.9f32, 4.3, 7.7].into_iter().enumerate() {
        let tt = t + lane as f32 * 1.7;
        let (n, age) = ((tt / period) as u32 * 3 + lane as u32, tt % period);
        let life = 0.9 + rnd(n, 12) * 0.6;
        if age > life { continue }
        let big = if lane == 2 { 1.8 } else { 0.7 + rnd(n, 13) * 0.5 };
        let (x0, y0) = (w * (0.25 + rnd(n, 8) * 0.9), h * (rnd(n, 9) * 0.45 - 0.05));
        let (vx, vy) = (-w * (0.28 + rnd(n, 10) * 0.25), h * (0.18 + rnd(n, 11) * 0.3));
        let at = |a: f32| (x0 + vx * a, y0 + vy * a + h * 0.05 * a * a);
        let fade = dim * smooth(age * 6.0) * smooth((life - age) * 2.5);
        let tint = if lane == 2 { [1.0, 0.62, 0.3] } else { [0.45, 0.68, 1.0] };
        let mut prev = at(age);
        for i in 1..=14 {
            let k = 1.0 - i as f32 / 14.0;
            let p = at((age - i as f32 * 0.022).max(0.0));
            let (dx, dy) = (prev.0 - p.0, prev.1 - p.1);
            let l = (dx * dx + dy * dy).sqrt().max(0.01);
            let edge = |k: f32| (-dy / l * s * big * 1.3 * k, dx / l * s * big * 1.3 * k);
            let (a0, a1) = (edge(k + 1.0 / 14.0), edge(k));
            let color = |k: f32| col(std::array::from_fn(|c| tint[c] + (1.0 - tint[c]) * k * k * k), k * k * fade);
            poly(b, [(prev.0 + a0.0, prev.1 + a0.1, color(k + 1.0 / 14.0)), (p.0 + a1.0, p.1 + a1.1, color(k)), (p.0 - a1.0, p.1 - a1.1, color(k)), (prev.0 - a0.0, prev.1 - a0.1, color(k + 1.0 / 14.0))]);
            prev = p;
        }
        for i in 0..10u32 {   // brasas que ficam para trás
            let born = age - rnd(i, n) * 0.5;
            if born <= 0.0 { continue }
            let (p, old) = (at(born), age - born);
            let (x, y) = (p.0 + (rnd(i, n + 1) - 0.5) * 30.0 * s * old, p.1 + (rnd(i, n + 2) - 0.3) * 30.0 * s * old);
            quad(b, x, y, x + s * big, y + s * big, col(tint, (1.0 - old * 2.0) * fade));
        }
        let head = at(age);
        glow(b, head.0, head.1, 7.0 * s * big, 7.0 * s * big, col(tint, 0.8 * fade));
        glow(b, head.0, head.1, 2.2 * s * big, 2.2 * s * big, col([1.0; 3], fade));
    }
}
/// O rasgo no céu: a mesma linha serrilhada da fenda da lua, prolongada até as bordas da tela.
fn tear(b: &mut Batch, x: f32, y: f32, r: f32, h: f32, reach: f32, al: f32, t: f32) {
    if al <= 0.01 { return }
    let p = r / 8.0;
    let cut = |j: i32| (0..16).find(|&i| moon_texel(i, j.rem_euclid(16) as u32).1).unwrap_or(8) as f32 - 8.0;
    for (from, dir) in [(y - r, -1.0f32), (y + r, 1.0)] {
        let len = reach * if dir < 0.0 { from.max(0.0) } else { (h - from).max(0.0) };
        for j in 0..(len / p) as i32 {
            let (px, py) = (x + cut(j) * p, from + dir * j as f32 * p - if dir < 0.0 { p } else { 0.0 });
            let k = al * (1.0 - j as f32 * p / len.max(1.0)) * (0.65 + 0.35 * noise(j as f32 * 0.6, t * 18.0));
            quad(b, px - p, py, px + p, py + p, a(0x3D8BFF70, k));
            quad(b, px - p * 0.3, py, px + p * 0.3, py + p, a(0xF4FDFFFF, k * 1.4));
        }
    }
}
/// Ondas de choque feitas de blocos: losangos quadrados que crescem girando.
fn voxel_waves(b: &mut Batch, x: f32, y: f32, r: f32, q: f32) {
    for (w, (delay, c)) in [(0.0, 0xF4FDFFFFu32), (0.14, 0x66C8FFFF), (0.3, 0x8A6CFFFF)].into_iter().enumerate() {
        let p = (q - delay) / 1.2;
        if !(0.0..1.0).contains(&p) { continue }
        let d = r * (1.0 + 7.0 * (1.0 - (1.0 - p).powi(3)));
        let (sn, cs) = (0.785 + p * (w as f32 - 1.0) * 0.9).sin_cos();
        let size = r * 0.13 * (1.0 - p);
        for side in 0..4 { for i in 0..22 {
            let u = i as f32 / 11.0 - 1.0;
            let (lx, ly) = match side { 0 => (u, -1.0), 1 => (1.0, u), 2 => (-u, 1.0), _ => (-1.0, -u) };
            let (px, py) = (x + (lx * cs - ly * sn) * d * 0.75, y + (lx * sn + ly * cs) * d * 0.6);
            quad(b, px - size, py - size, px + size, py + size, a(c, 1.0 - p));
        } }
    }
}
/// Fogo lunar em pixels do tamanho dos da lua, em 4 tons (no estilo do jogo).
fn voxel_fire(b: &mut Batch, x: f32, y: f32, r: f32, power: f32, q: f32, t: f32) {
    let p = r / 8.0;
    let spread = 0.12 + (1.0 - (-q * 2.0).exp()) * 0.35;
    for j in -18..18 { for i in -30..30 {
        let (u, v) = ((i as f32 + 0.5) / 8.0, (j as f32 + 0.5) / 8.0);
        let w = noise(u * 2.0 - u.signum() * t * 1.5, v * 2.0 + t);
        let n = fbm(u * 2.6 - u.signum() * t * 3.0 + w, v * 3.2 + w);
        let e = power * (-(u - 0.08).abs() / (spread + n * n)).exp() * (-(v / 1.3).powi(4)).exp() * (n * n * 3.2);
        if e < 0.16 { continue }
        let c = if e > 0.9 { 0xF4FDFFF0u32 } else if e > 0.55 { 0x7FE0FFD0 } else if e > 0.32 { 0x3D8BFFA8 } else { 0x5B3FC870 };
        let (px, py) = (x + i as f32 * p, y + j as f32 * p);
        quad(b, px, py, px + p, py + p, c);
    } }
}
/// Onde fica a lua: (cx, cy, meio-lado). `main` = menu inicial (grande, no alto).
fn place(w: f32, h: f32, s: f32, main: bool) -> (f32, f32, f32) {
    let oy = (h - 240.0 * s) / 2.0;
    if main { (w / 2.0, oy + 44.0 * s, 27.0 * s) } else { (w - 34.0 * s, 34.0 * s, 13.0 * s) }
}
/// Fundo dos menus.
pub fn background(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, main: bool) {
    let (x, y, r) = place(w, h, s, main);
    let y = y + (t * 0.7).sin() * 2.0 * s;
    let pulse = 0.5 + 0.5 * (t * 1.8).sin();
    space(b, w, h, s, t, Light { x, y, r, halo: 0.22 + 0.08 * pulse, rays: 0.05, ..Default::default() });
    moon(b, x, y, r, 0.0, 0.25 + 0.3 * pulse, if main { 1.0 } else { 0.7 }, t);
    meteors(b, w, h, s, t, 1.0);
}
/// Fundo com a lua já partida (tela de carregamento).
pub fn broken(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    let (x, y, r) = place(w, h, s, true);
    space(b, w, h, s, t, Light { x, y, r, halo: 0.3, rays: 0.12, ..Default::default() });
    meteors(b, w, h, s, t, 0.8);
    moon(b, x, y, r, 1.0, 0.5, 1.0, t);
    voxel_fire(b, x, y, r, 0.35, 9.0, t);
}
/// Quadro da quebra; `k` = segundos desde o clique (0..BREAK).
pub fn breaking(w: u32, h: u32, t: f32, k: f32) -> Batch {
    let mut b = batch();
    let (fw, fh, s) = (w as f32, h as f32, rc_core::settings::gui_scale(h));
    let (x, y, r) = place(fw, fh, s, true);
    let charge = (k / 1.6).min(1.0);                        // 0–1,6 s: a fenda carrega e a lua treme
    let near = 1.0 - (1.0 - (k / 1.7).min(1.0)).powi(3);    // câmera se aproxima
    let q = (k - BLAST).max(0.0);
    let boom = k >= BLAST;
    let hold = if boom { 0.0 } else { smooth((k - 1.55) / (BLAST - 1.55)) };   // silêncio: tudo é sugado
    let y = y + (fh * 0.47 - y) * near;
    let r = r * (1.0 + 0.3 * near) * (1.0 - 0.08 * hold);
    let shake = if boom { 10.0 * s * (-q * 4.0).exp() } else { charge * charge * 2.2 * s * (1.0 - hold) };
    let (x, y) = (x + (noise(k * 34.0, 0.0) - 0.5) * 2.0 * shake, y + (noise(0.0, k * 34.0) - 0.5) * 2.0 * shake);
    let fade = (-q * 1.7).exp();
    let open = if boom { 1.0 - (-q * 3.6).exp() * (q * 5.0).cos() } else { 0.0 };   // salta e assenta
    let c3 = charge * charge * charge;
    let light = if boom { Light { x, y, r, halo: 0.25 + fade * 1.1, rays: fade * 0.15, split: h as f32 * 0.07 * (-q * 2.2).exp(), ..Default::default() } }
        else { Light { x, y, r, halo: 0.25 + c3 * 0.55, rays: c3 * 0.5, dark: 0.55 * charge + 0.3 * hold, ..Default::default() } };
    space(&mut b, fw, fh, s, t, light);
    if !boom {
        for i in 0..60u32 {   // detritos de luz sugados para a fenda
            let f = (rnd(i, 98) - k * (0.7 + charge)).rem_euclid(1.0);
            let (sn, cs) = (rnd(i, 99) * TAU).sin_cos();
            let (d0, d1) = (r * (1.1 + f * 3.0), r * (1.3 + f * 3.5));
            tri(&mut b, [(x + cs * d0, y + sn * d0, a(0xDDF2FFFF, charge * (1.0 - f))), (x + cs * d1 - sn * s * 0.7, y + sn * d1 + cs * s * 0.7, 0x4488FF00), (x + cs * d1 + sn * s * 0.7, y + sn * d1 - cs * s * 0.7, 0x4488FF00)]);
        }
    }
    let heat = if boom { 0.5 + fade * 0.5 } else { 0.3 + charge * 0.7 };
    if boom { voxel_waves(&mut b, x, y, r, q); tear(&mut b, x, y, r, fh, 1.0, fade, k) } else { tear(&mut b, x, y, r, fh, c3, c3, k) }
    moon(&mut b, x, y, r, open, heat, 1.0 + hold * 0.15, t);
    if boom {
        voxel_fire(&mut b, x, y, r, 0.25 + fade * 1.2, q, k);
        debris(&mut b, x, y, r, q, t);
        if q < 0.22 { quad(&mut b, 0.0, 0.0, fw, fh, a(0xEEF8FFFF, 1.0 - q / 0.22)) }   // clarão
    } else { voxel_fire(&mut b, x, y, r, c3 * (1.0 - hold * 0.6), 0.0, k) }
    if k > BREAK - 0.5 { quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, (k - (BREAK - 0.5)) / 0.5)) }
    b
}
