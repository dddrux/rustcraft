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
    // corpo celeste na direção (-s, c): distância `r`, meio-lado `h`, deslocado (u, z)
    let mut square = |dir: f32, r: f32, u: f32, z: f32, h: f32, rgba: u32| {
        let (dx, dy) = (-s * dir, c * dir);
        let p = |a: f32, k: f32| { let (v, z) = (u + a * h, z + k * h); ([r * dx - dy * v, r * dy + dx * v, z], rgba) };
        quad(&mut b, e, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    };
    let stars = ((1.0 - day * 1.5).max(0.0) * 220.0) as u32;
    if stars > 0 {
        for i in 0..260u32 {
            let h = |n: u32| { let x = (i * 3 + n).wrapping_mul(2654435761); ((x ^ (x >> 15)).wrapping_mul(2246822519) >> 16) as f32 / 65535.0 };
            let (u, z, dir) = ((h(0) - 0.5) * 180.0, (h(1) - 0.5) * 180.0, if h(2) < 0.5 { 1.0 } else { -1.0 });
            let r = (9025.0 - u * u - z * z).max(0.0).sqrt();
            if r > 20.0 { square(dir, r, u, z, 0.22, 0xFFFF_FF00 | stars) }
        }
    }
    square(1.0, 90.0, 0.0, 0.0, 11.0, 0xFFF4_B060);
    square(1.0, 90.0, 0.0, 0.0, 7.0, 0xFFFF_E8FF);
    square(-1.0, 90.0, 0.0, 0.0, 5.0, 0xD8DC_E4FF);
    square(-1.0, 89.5, -1.5, 1.0, 1.5, 0xA8AE_BCFF);
    square(-1.0, 89.5, 2.0, -2.0, 1.0, 0xA8AE_BCFF);
    b
}
