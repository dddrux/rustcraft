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
struct Light { x: f32, y: f32, r: f32, halo: f32, rays: f32, ring: f32, amp: f32, dark: f32 }
fn space(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, l: Light) {
    let (gs, gc) = (-0.3f32).sin_cos();
    field(b, [0.0, 0.0, w, h], 96, 54, |x, y| {
        let (u, v) = (x / h, y / h);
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

/// Plasma turbulento jorrando da fenda e a nuvem de poeira do estouro, por cima da lua.
fn plasma(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, power: f32, q: f32, t: f32) {
    let dust = if q > 0.0 { (q * 6.0).min(1.0) * (-q * 0.75).exp() } else { 0.0 };
    let reach = 1.0 - (-q * 1.8).exp();
    field(b, [cx - r * 4.5, cy - r * 3.0, cx + r * 4.5, cy + r * 3.0], 80, 56, |x, y| {
        let (px, py) = ((x - cx) / r, (y - cy) / r);
        let fade = smooth((4.5 - px.abs()) / 1.2) * smooth((3.0 - py.abs()) / 0.8);
        if fade <= 0.0 { return 0 }
        // turbulência que escorre para fora da fenda
        let w = fbm(px * 2.0 - px.signum() * t * 0.9, py * 2.6 + t * 0.4);
        let n = fbm(px * 3.4 - px.signum() * t * 2.4 + w * 2.0, py * 3.8 + w * 2.0);
        let ax = (px - 0.08).abs();
        let jet = (-ax / (0.07 + open.min(1.0) * 0.3 + n * n * 0.55)).exp() * (-(py / 1.25).powi(6)).exp();
        let e = jet * (0.25 + n * n * 2.4) * power * fade;
        let glowc = [e * 0.30 + (e - 0.55).max(0.0) * 1.3, e * 0.68 + (e - 0.55).max(0.0), e * 1.15];
        // poeira lunar: frente irregular que se expande para os lados, iluminada pelo centro
        let (mut d, mut rock) = (0.0, [0.0; 3]);
        if dust > 0.0 {
            let dist = (px * px * 0.55 + py * py * 1.7).sqrt();
            let k = dist / (0.5 + 2.6 * reach);
            let puff = fbm(px * 1.9 / (0.6 + reach) + w * 1.6, py * 1.9 / (0.6 + reach) - w);
            d = smooth((puff - 0.36) * 3.2) * smooth((1.15 - k) * 2.5) * smooth(k * 1.6) * dust * fade;
            let lit = (-dist * 0.9).exp() * (0.4 + power);
            let tone = 0.2 + puff * 0.35;
            rock = [tone + lit * 0.25, tone * 0.96 + lit * 0.45, tone * 0.98 + lit * 0.7];
        }
        let ea = glowc[2].max(glowc[0]).min(1.0);
        let al = ea + d * (1.0 - ea);
        if al <= 0.004 { return 0 }
        col(std::array::from_fn(|i| (glowc[i] + rock[i] * d * (1.0 - ea)) / al), al)
    });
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
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let w = r * (0.006 + rnd(i, 86) * 0.014);
        let (nx, ny) = (-dy / l * w, dx / l * w);
        let c = col([0.45 + life, 0.75 + life * 0.4, 1.0], life * 1.6);
        tri(b, [(h.0 + nx, h.1 + ny, c), (h.0 - nx, h.1 - ny, c), (tail.0, tail.1, c & !255)]);
    }
}
/// Reflexos de lente: risco anamórfico e discos ao longo do eixo até o centro da tela.
fn flare(b: &mut Batch, w: f32, h: f32, x: f32, y: f32, r: f32, k: f32) {
    if k <= 0.01 { return }
    glow(b, x, y, w * 0.6, r * 0.06, a(0xBFE4FFF0, k));
    glow(b, x, y, w * 0.25, r * 0.025, a(0xFFFFFFFF, k));
    glow(b, x, y, r * 0.9, r * 0.9, a(0xE8F6FFC0, k));
    for (p, size, c) in [(0.55, 0.16, 0x6FA8FF50u32), (1.5, 0.3, 0x9C7CFF38), (2.1, 0.12, 0x7FF0E050)] {
        let (gx, gy) = (x + (w / 2.0 - x) * p, y + (h / 2.0 - y) * p * 2.0);
        glow(b, gx, gy, r * size * 2.0, r * size * 2.0, a(c, k));
    }
}
/// Onde fica a lua: (cx, cy, meio-lado). `main` = menu inicial (grande, no alto).
fn place(w: f32, h: f32, s: f32, main: bool) -> (f32, f32, f32) {
    let oy = (h - 240.0 * s) / 2.0;
    if main { (w / 2.0, oy + 52.0 * s, 30.0 * s) } else { (w - 34.0 * s, 34.0 * s, 13.0 * s) }
}
/// Fundo dos menus.
pub fn background(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, main: bool) {
    let (x, y, r) = place(w, h, s, main);
    let y = y + (t * 0.7).sin() * 2.0 * s;
    let pulse = 0.5 + 0.5 * (t * 1.8).sin();
    space(b, w, h, s, t, Light { x, y, r, halo: 0.22 + 0.08 * pulse, rays: 0.05, ..Default::default() });
    moon(b, x, y, r, 0.0, 0.25 + 0.3 * pulse, if main { 1.0 } else { 0.7 }, t);
    let k = (t / 5.0).fract() * 5.0;   // estrela cadente a cada 5 s
    if k < 0.9 {
        let n = (t / 5.0) as u32;
        let (mx, my) = (w * (0.35 + rnd(n, 8) * 0.65) - k * w * 0.35, h * rnd(n, 9) * 0.4 + k * h * 0.22);
        tri(b, [(mx, my, a(0xFFFFFFFF, 1.0 - k)), (mx + 60.0 * s, my - 38.0 * s, 0x88AAFF00), (mx + s, my + 1.5 * s, a(0xFFFFFFFF, 1.0 - k))]);
    }
}
/// Fundo com a lua já partida (tela de carregamento).
pub fn broken(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    let (x, y, r) = place(w, h, s, true);
    space(b, w, h, s, t, Light { x, y, r, halo: 0.3, rays: 0.12, ..Default::default() });
    moon(b, x, y, r, 1.0, 0.5, 1.0, t);
    plasma(b, x, y, r, 1.0, 0.35, 0.0, t);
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
    let light = if boom { Light { x, y, r, halo: 0.25 + fade * 1.1, rays: 0.12 + fade * 0.6, ring: 1.0 + 9.0 * (1.0 - (-q * 1.6).exp()), amp: 0.9 * (-q * 1.9).exp(), dark: 0.0 } }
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
    moon(&mut b, x, y, r, open, if boom { 0.5 + fade * 0.5 } else { 0.3 + charge * 0.7 }, 1.0 + hold * 0.15, t);
    plasma(&mut b, x, y, r, open, if boom { 0.3 + fade * 1.3 } else { c3 * (1.0 - hold * 0.6) }, q, k);
    if boom {
        debris(&mut b, x, y, r, q, t);
        flare(&mut b, fw, fh, x, y, r, (-q * 2.6).exp());
        if q < 0.28 { quad(&mut b, 0.0, 0.0, fw, fh, a(0xEEF8FFFF, 1.0 - q / 0.28)) }   // clarão
    } else { flare(&mut b, fw, fh, x, y, r, hold * 0.8) }
    if k > BREAK - 0.5 { quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, (k - (BREAK - 0.5)) / 0.5)) }
    b
}
