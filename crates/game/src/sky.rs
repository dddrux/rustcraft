//! Céu do vanilla: ciclo de 24000 ticks (20 min), degradê, alvorada/pôr do sol, sol, lua e estrelas.
//! Desenhado antes de tudo, sem z-write e a menos de 180 blocos (não pega névoa). 0 = nascer do sol, 6000 = meio-dia, 18000 = meia-noite.
use rc_gfx::{Batch, Pipeline, Vertex};

const HORIZON: [f32; 3] = [192.0, 216.0, 255.0];
const ZENITH: [f32; 3] = [120.0, 167.0, 255.0];

fn quad(b: &mut Batch, e: [f32; 3], p: [([f32; 3], u32); 4]) {
    let q = b.vertices.len() as u32;
    for (d, rgba) in p { b.vertices.push(Vertex { pos: [e[0] + d[0], e[1] + d[1], e[2] + d[2]], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}

/// Ângulo celeste do vanilla em radianos (0 = meio-dia).
fn angle(t: f32) -> f32 {
    let f = (t / 24000.0 - 0.25).rem_euclid(1.0);
    let g = 1.0 - ((f * std::f32::consts::PI).cos() + 1.0) / 2.0;
    (f + (g - f) / 3.0) * std::f32::consts::TAU
}
/// 0 = noite, 1 = dia.
fn daylight(t: f32) -> f32 { (angle(t).cos() * 2.0 + 0.5).clamp(0.0, 1.0) }
/// Brilho da luz do céu sobre o mundo (noite nunca fica preta).
pub fn light(t: f32) -> f32 { 0.24 + 0.76 * daylight(t) }

/// Cor do céu (0..255) na altura `k` (0 = horizonte) e azimute `az`.
fn tone(t: f32, k: f32, az: f32) -> [f32; 3] {
    let (s, c) = angle(t).sin_cos();
    let day = daylight(t);
    // laranja no horizonte, mais forte do lado do sol
    let side = az.cos() * -s.signum();
    let warm = (1.0 - c.abs() / 0.4).max(0.0) * (1.0 - k) * (0.55 + 0.45 * side);
    std::array::from_fn(|n| {
        let base = HORIZON[n] + (ZENITH[n] - HORIZON[n]) * k;
        let x = [6.0, 8.0, 18.0][n] + (base - [6.0, 8.0, 18.0][n]) * day;
        x + ([240.0, 116.0, 50.0][n] - x) * warm
    })
}
/// Cor da névoa: o horizonte na direção do olhar (0..1).
pub fn fog_color(t: f32, yaw: f32) -> [f32; 3] { tone(t, 0.0, yaw.cos().atan2(-yaw.sin())).map(|x| x / 255.0) }

pub fn mesh(e: [f32; 3], ticks: f32) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let (s, c) = angle(ticks).sin_cos();
    let day = daylight(ticks);
    // anéis (elevação em graus, quanto de azul)
    let rings: [(f32, f32); 7] = [(-90.0, 0.0), (0.0, 0.0), (5.0, 0.25), (12.0, 0.6), (22.0, 0.85), (35.0, 1.0), (90.0, 1.0)];
    let at = |el: f32, i: u32| { let (el, az) = (el.to_radians(), i as f32 / 16.0 * std::f32::consts::TAU); [100.0 * el.cos() * az.cos(), 100.0 * el.sin(), 100.0 * el.cos() * az.sin()] };
    let color = |k: f32, i: u32| {
        let v = tone(ticks, k, i as f32 / 16.0 * std::f32::consts::TAU).map(|x| x as u32);
        v[0] << 24 | v[1] << 16 | v[2] << 8 | 255
    };
    for w in rings.windows(2) { for i in 0..16 {
        let ((a, ka), (d, kd)) = (w[0], w[1]);
        quad(&mut b, e, [(at(a, i), color(ka, i)), (at(a, i + 1), color(ka, i + 1)), (at(d, i + 1), color(kd, i + 1)), (at(d, i), color(kd, i))]);
    } }
    night(&mut b, e, ticks, (s, c), (1.0 - day * 1.5).max(0.0));
    // corpo celeste na direção (-s, c): distância `r`, meio-lado `h`, deslocado (u, z)
    let mut square = |dir: f32, r: f32, u: f32, z: f32, h: f32, rgba: u32| {
        let (dx, dy) = (-s * dir, c * dir);
        let p = |a: f32, k: f32| { let (v, z) = (u + a * h, z + k * h); ([r * dx - dy * v, r * dy + dx * v, z], rgba) };
        quad(&mut b, e, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    };
    square(1.0, 90.0, 0.0, 0.0, 11.0, 0xFFF4_B060);
    square(1.0, 90.0, 0.0, 0.0, 7.0, 0xFFFF_E8FF);
    square(-1.0, 90.0, 0.0, 0.0, 5.0, 0xD8DC_E4FF);
    square(-1.0, 89.5, -1.5, 1.0, 1.5, 0xA8AE_BCFF);
    square(-1.0, 89.5, 2.0, -2.0, 1.0, 0xA8AE_BCFF);
    b
}

type D = [f32; 3];
fn norm(v: D) -> D { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6); v.map(|x| x / l) }
fn cross(a: D, b: D) -> D { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn mix(a: D, u: D, x: f32, v: D, y: f32) -> D { std::array::from_fn(|i| a[i] + u[i] * x + v[i] * y) }
/// Sorteio fixo em 0..1.
fn rnd(i: u32, n: u32) -> f32 {
    let mut x = i.wrapping_mul(374761393) ^ n.wrapping_mul(668265263);
    x = (x ^ (x >> 13)).wrapping_mul(1274126177);
    ((x ^ (x >> 16)) & 0xFFFF) as f32 / 65535.0
}
fn sphere(i: u32, n: u32) -> D {
    let (y, a) = (rnd(i, n) * 2.0 - 1.0, rnd(i, n + 1) * std::f32::consts::TAU);
    let r = (1.0 - y * y).sqrt();
    [r * a.cos(), y, r * a.sin()]
}

/// Céu noturno: via láctea, nebulosas, estrelas cintilantes, galáxias quadradas e estrelas cadentes.
fn night(b: &mut Batch, e: D, t: f32, (s, c): (f32, f32), vis: f32) {
    if vis <= 0.0 { return }
    // quadrado de lado 2h voltado para a câmera, na direção celeste `d` (gira junto com o sol)
    let mut dot = |d: D, h: f32, rgb: u32, alpha: f32| {
        let d = norm(d);
        let d = [c * d[0] - s * d[1], s * d[0] + c * d[1], d[2]];
        let a = (alpha * vis * 255.0).min(255.0) as u32;
        if d[1] < -0.08 || a == 0 { return }
        let u = norm(cross(if d[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }, d));
        let v = cross(d, u);
        let p = |x: f32, y: f32| (mix(d.map(|k| k * 95.0), u, x * h, v, y * h), rgb << 8 | a);
        quad(b, e, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    };
    // via láctea: faixa num grande círculo inclinado
    let (axis, side) = (norm([0.55, 0.25, 0.8]), norm([-0.8, 0.0, 0.55]));
    let fwd = cross(axis, side);
    let band = |i: u32, n: u32, wide: f32| {
        let a = rnd(i, n) * std::f32::consts::TAU;
        let off = (rnd(i, n + 1) + rnd(i, n + 2) - 1.0) * wide;
        mix(mix([0.0; 3], side, a.cos(), fwd, a.sin()), axis, off, axis, 0.0)
    };
    for i in 0..110 { dot(band(i, 10, 0.22), 2.0 + rnd(i, 13) * 4.0, [0x5A4A9C, 0x3B5C9E, 0x7A4A8C, 0x2F6E86][i as usize % 4], 0.07) }
    for i in 0..700 { dot(band(i, 20, 0.3), 0.09 + rnd(i, 23) * 0.08, 0xD6DCFF, 0.25 + rnd(i, 24) * 0.45) }
    // estrelas: cores de temperatura, tamanhos variados, cintilação e brilho em cruz nas maiores
    for i in 0..900 {
        let d = sphere(i, 30);
        let m = rnd(i, 33).powi(6);   // poucas grandes
        let tw = 0.75 + 0.25 * (t * (0.08 + rnd(i, 34) * 0.18) + rnd(i, 35) * 6.3).sin();
        let col = [0xFFFFFF, 0xFFFFFF, 0xAFC8FF, 0xCFE0FF, 0xFFF1C2, 0xFFCC99][(rnd(i, 36) * 5.99) as usize];
        dot(d, 0.11 + m * 0.3, col, (0.5 + m) * tw);
        if m > 0.6 {
            dot(d, 0.95 * tw, col, 0.13);
            let u = norm(cross([0.0, 1.0, 0.0], d));
            let v = cross(d, u);
            for k in [-2.0f32, -1.0, 1.0, 2.0] {
                let g = k * 0.0055;
                dot(mix(d, u, g, v, 0.0), 0.11, col, 0.5 * tw / k.abs());
                dot(mix(d, u, 0.0, v, g), 0.11, col, 0.5 * tw / k.abs());
            }
        }
    }
    // galáxias quadradas: (direção, tamanho do pixel, núcleo, braços, giro)
    let galaxies: [(D, f32, u32, u32, f32); 5] = [
        ([0.45, -0.75, -0.35], 0.85, 0xFFF0C8, 0x8FA8FF, 1.0),
        ([-0.6, -0.55, 0.3], 0.6, 0xFFD6F2, 0xC66BFF, -1.0),
        ([0.1, -0.45, 0.85], 0.45, 0xE0FFFF, 0x3FD8D0, 1.0),
        ([-0.25, -0.35, -0.9], 0.38, 0xFFE8D0, 0xFF7A8A, -1.0),
        ([0.2, 0.7, 0.4], 0.6, 0xFFF0C8, 0x8FA8FF, 1.0),
    ];
    for (g, &(dir, px, core, arm, spin)) in galaxies.iter().enumerate() {
        let d = norm(dir);
        let u = norm(cross([0.0, 1.0, 0.0], d));
        let v = cross(d, u);
        let step = px / 95.0;
        let at = |x: f32, y: f32| mix(d, u, x * step, v, y * step);
        for (k, a) in [(11.0, 0.035), (8.0, 0.05), (5.0, 0.07)] { dot(d, px * k, arm, a) }   // halo quadrado
        for y in -10i32..=10 { for x in -10i32..=10 {
            let r = x.abs().max(y.abs()) as f32;   // distância "quadrada"
            let wave = (2.0 * (y as f32).atan2(x as f32) - spin * (r * 0.65 - t * 0.004)).cos();
            let n = rnd((g * 1000) as u32 + ((y + 10) * 21 + x + 10) as u32, 50);
            if r < 2.0 || wave < 0.25 || n < r / 16.0 { continue }
            let col = if n > 0.93 { 0xFFFFFF } else if r < 4.0 { core } else { arm };
            dot(at(x as f32, y as f32), px * 0.46, col, (1.0 - r / 12.0) * (0.45 + 0.55 * wave));
        } }
        for (k, a) in [(2.6, 0.25), (1.6, 0.6), (0.8, 1.0)] { dot(d, px * k, core, a) }   // núcleo
    }
    // estrelas cadentes: uma a cada 7 s, com rastro
    let n = (t / 140.0) as u32;
    let life = (t / 140.0).fract() * 6.0;
    if life < 1.0 {
        let mut from = sphere(n, 60);
        from[1] = -from[1].abs() - 0.35;
        let to = sphere(n, 62);
        for k in 0..18 {
            let q = life * 0.45 - k as f32 * 0.012;
            if q < 0.0 { break }
            dot(mix(norm(from), to, q * 0.6, to, 0.0), 0.28 - k as f32 * 0.012, 0xE8F4FF, (1.0 - k as f32 / 18.0) * (1.0 - life));
        }
    }
}
