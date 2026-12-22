//! Céu do vanilla: degradê do horizonte (cor da névoa) ao azul, e o sol quadrado cruzando de leste a oeste.
//! Desenhado antes de tudo, sem z-write e a menos de 180 blocos (não pega névoa). Ainda não há noite.
use rc_gfx::{Batch, Pipeline, Vertex};

const HORIZON: [f32; 3] = [192.0, 216.0, 255.0];
const ZENITH: [f32; 3] = [120.0, 167.0, 255.0];

fn quad(b: &mut Batch, e: [f32; 3], p: [([f32; 3], u32); 4]) {
    let q = b.vertices.len() as u32;
    for (d, rgba) in p { b.vertices.push(Vertex { pos: [e[0] + d[0], e[1] + d[1], e[2] + d[2]], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}

pub fn mesh(e: [f32; 3], ticks: f32) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let color = |k: f32| { let c: [u32; 3] = std::array::from_fn(|i| (HORIZON[i] + (ZENITH[i] - HORIZON[i]) * k) as u32); c[0] << 24 | c[1] << 16 | c[2] << 8 | 255 };
    // anéis (elevação em graus, quanto de azul)
    let rings: [(f32, f32); 7] = [(-90.0, 0.0), (0.0, 0.0), (5.0, 0.25), (12.0, 0.6), (22.0, 0.85), (35.0, 1.0), (90.0, 1.0)];
    let at = |el: f32, i: u32| { let (el, az) = (el.to_radians(), i as f32 / 16.0 * std::f32::consts::TAU); [100.0 * el.cos() * az.cos(), 100.0 * el.sin(), 100.0 * el.cos() * az.sin()] };
    for w in rings.windows(2) { for i in 0..16 {
        let ((a, ka), (c, kc)) = (w[0], w[1]);
        quad(&mut b, e, [(at(a, i), color(ka)), (at(a, i + 1), color(ka)), (at(c, i + 1), color(kc)), (at(c, i), color(kc))]);
    } }
    // um dia = 12000 ticks (10 min); começa de manhã
    let a = ((ticks + 2000.0) % 12000.0) / 12000.0 * std::f32::consts::PI;
    let (s, c) = a.sin_cos();
    for (half, rgba) in [(11.0, 0xFFF4_B060), (7.0, 0xFFFF_E8FF)] {
        let p = |u: f32, v: f32| ([90.0 * c - s * v * half, 90.0 * s + c * v * half, u * half], rgba);
        quad(&mut b, e, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    }
    b
}
