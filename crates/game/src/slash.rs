//! Rastro do golpe de espada: um arco claro na frente da câmera, que varre e some.
use rc_gfx::{Batch, Pipeline, Vertex};

/// Repouso -> preparo -> corte rápido -> volta, com `t` = progresso do golpe 0..1.
pub fn key<const N: usize>(rest: [f32; N], wind: [f32; N], end: [f32; N], t: f32) -> [f32; N] {
    let soft = |k: f32| k * k * (3.0 - 2.0 * k);
    let (a, b, k) = if t < 0.25 { (rest, wind, soft(t / 0.25)) }
        else if t < 0.6 { (wind, end, 1.0 - (1.0 - (t - 0.25) / 0.35).powi(3)) }
        else { (end, rest, soft(((t - 0.6) / 0.4).min(1.0))) };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
/// 1ª pessoa: [x, y, z, giro x, giro y, giro z] do item.
pub fn first(combo: u8, t: f32) -> [f32; 6] {
    let (wind, end) = match combo {
        1 => ([0.15, 0.15, 0.0, 10.0, -30.0, -35.0], [-0.8, -0.1, -0.15, -70.0, 50.0, 45.0]),
        2 => ([-0.55, 0.1, -0.1, -20.0, 55.0, 60.0], [0.25, -0.15, -0.1, -60.0, -35.0, -50.0]),
        _ => ([-0.15, 0.4, 0.05, 45.0, 0.0, 5.0], [-0.3, -0.35, -0.25, -105.0, 10.0, 15.0]),
    };
    key([0.0; 6], wind, end, t)
}
/// 3ª pessoa: ângulos do braço direito, partindo de `rest`.
pub fn arm(combo: u8, rest: [f32; 3], t: f32) -> [f32; 3] {
    let (wind, end) = match combo {
        1 => ([-1.6, 0.9, 0.3], [-1.1, -1.2, 0.1]),
        2 => ([-1.5, -1.1, 0.0], [-1.2, 1.0, 0.4]),
        _ => ([-3.0, 0.0, 0.2], [-0.4, -0.2, 0.0]),
    };
    key(rest, wind, end, t)
}

pub fn arc(eye: [f32; 3], d: [f32; 3], t: f32, combo: u8) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let n = d[0].hypot(d[2]).max(0.001);
    let r = [-d[2] / n, 0.0, d[0] / n];   // direita da câmera
    let u = [r[1] * d[2] - r[2] * d[1], r[2] * d[0] - r[0] * d[2], r[0] * d[1] - r[1] * d[0]];
    // golpe 2 volta pelo outro lado; o 3 é vertical
    let side = if combo == 2 { -1.0 } else { 1.0 };
    let (r, u) = if combo == 3 { (u, [-r[0], -r[1], -r[2]]) } else { (r, u) };
    let (head, fade) = ((t * 1.8).min(1.0), (1.0 - t).clamp(0.0, 1.0));
    const N: usize = 10;
    for i in 0..=N {
        let k = i as f32 / N as f32 * head;   // 0 = começo do corte, head = ponta
        let a = (k * 2.4 - 1.2) * side;
        let alpha = (220.0 * fade * k / head.max(0.001)) as u32;
        let width = (0.02 + 0.16 * (k * std::f32::consts::PI).sin()) * if combo == 3 { 2.2 } else { 1.5 };
        for rad in [if combo == 3 { 1.1 } else { 0.95 }, 0.9 - width] {
            let (f, x, y) = (a.cos() * rad + 0.3, a.sin() * rad, -0.15 - (k - 0.5) * 0.45);
            let pos = std::array::from_fn(|j| eye[j] + d[j] * f + r[j] * x + u[j] * y);
            b.vertices.push(Vertex { pos, uv: [0, 0], rgba: if combo == 3 { 0xFFD050_00 } else { 0xE8F4_FF00 } | alpha, tile: 0 });
        }
        if i > 0 { let q = (i as u32 - 1) * 2; b.indices.extend([q, q + 1, q + 3, q, q + 3, q + 2]) }
    }
    b
}
