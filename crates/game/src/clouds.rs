//! Nuvens suaves: uma camada em y=128 com ruído fractal (opacidade por vértice, sem blocos), andando para oeste.
use rc_gfx::{Batch, Pipeline, Vertex};

const CELL: f32 = 9.0;
const Y: f32 = 128.0;
const R: i32 = 34; // raio em células

fn rnd(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 1023) as f32 / 1023.0
}
/// Ruído suave de período `p` blocos.
fn noise(x: f32, z: f32, p: f32) -> f32 {
    let (x, z) = (x / p, z / p);
    let (i, k) = (x.floor() as i32, z.floor() as i32);
    let [fx, fz] = [x - x.floor(), z - z.floor()].map(|t| t * t * (3.0 - 2.0 * t));
    let g = |a: i32, b: i32| rnd(a + 57, b + 131);
    let a = g(i, k) + (g(i + 1, k) - g(i, k)) * fx;
    let b = g(i, k + 1) + (g(i + 1, k + 1) - g(i, k + 1)) * fx;
    a + (b - a) * fz
}

/// `wet` (0..1) fecha o céu em tempo de chuva.
pub fn mesh(eye: [f32; 3], ticks: f32, wet: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let off = ticks * 0.03;
    let (cx, cz) = (((eye[0] + off) / CELL).floor() as i32, (eye[2] / CELL).floor() as i32);
    let n = (2 * R + 1) as u32;
    for dz in -R..=R { for dx in -R..=R {
        let (wx, wz) = ((cx + dx) as f32 * CELL, (cz + dz) as f32 * CELL);
        let pos = [wx - off, Y, wz];
        let d = noise(wx, wz, 96.0) * 0.55 + noise(wx, wz, 41.0) * 0.27 + noise(wx, wz, 17.0) * 0.18;
        let fade = ((R as f32 * CELL - (pos[0] - eye[0]).hypot(pos[2] - eye[2])) / 64.0).clamp(0.0, 1.0);   // some aos poucos nos últimos 4 chunks
        let cover = ((d - 0.45 + 0.22 * wet) * 7.0).clamp(0.0, 1.0);
        let g = (255.0 - cover * 12.0) as u32;
        b.vertices.push(Vertex { pos, uv: [0, 0], rgba: g << 24 | g << 16 | g << 8 | (cover * fade * 235.0) as u32, tile: 0 });
    } }
    for z in 0..n - 1 { for x in 0..n - 1 {
        let q = z * n + x;
        if [q, q + 1, q + n, q + n + 1].iter().any(|&v| b.vertices[v as usize].rgba & 255 > 0) { b.indices.extend([q, q + 1, q + n + 1, q, q + n + 1, q + n]) }
    } }
    b
}
