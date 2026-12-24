//! Rastro do golpe de espada: um arco claro na frente da câmera, que varre e some.
use rc_gfx::{Batch, Pipeline, Vertex};

pub fn arc(eye: [f32; 3], d: [f32; 3], t: f32, side: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let n = d[0].hypot(d[2]).max(0.001);
    let r = [-d[2] / n, 0.0, d[0] / n];   // direita da câmera
    let u = [r[1] * d[2] - r[2] * d[1], r[2] * d[0] - r[0] * d[2], r[0] * d[1] - r[1] * d[0]];
    let (head, fade) = ((t * 1.8).min(1.0), (1.0 - t).clamp(0.0, 1.0));
    const N: usize = 10;
    for i in 0..=N {
        let k = i as f32 / N as f32 * head;   // 0 = começo do corte, head = ponta
        let a = (k * 2.4 - 1.2) * side;
        let alpha = (220.0 * fade * k / head.max(0.001)) as u32;
        let width = 0.02 + 0.16 * (k * std::f32::consts::PI).sin();
        for rad in [0.9, 0.9 - width] {
            let (f, x, y) = (a.cos() * rad + 0.3, a.sin() * rad, -0.15 - (k - 0.5) * 0.45);
            let pos = std::array::from_fn(|j| eye[j] + d[j] * f + r[j] * x + u[j] * y);
            b.vertices.push(Vertex { pos, uv: [0, 0], rgba: 0xE8F4_FF00 | alpha, tile: 0 });
        }
        if i > 0 { let q = (i as u32 - 1) * 2; b.indices.extend([q, q + 1, q + 3, q, q + 3, q + 2]) }
    }
    b
}
