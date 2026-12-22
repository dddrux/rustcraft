//! Nuvens do vanilla 1.12.2 (modo detalhado): células 12×12×4 em y=128, andando para oeste a 0,03 bloco/tick.
//! O desenho das células é próprio (ruído que repete a cada 256 células), gerado por código.
use rc_gfx::{Batch, Pipeline, Vertex};

const CELL: f32 = 12.0;
const Y: f32 = 128.0;
const R: i32 = 24; // raio em células

fn rnd(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 1023) as f32 / 1023.0
}
fn noise(x: i32, z: i32, s: i32) -> f32 {
    let (gx, gz, n) = (x.div_euclid(s), z.div_euclid(s), 256 / s);
    let (fx, fz) = (x.rem_euclid(s) as f32 / s as f32, z.rem_euclid(s) as f32 / s as f32);
    let g = |i: i32, j: i32| rnd(i.rem_euclid(n) + s * 1000, j.rem_euclid(n));
    let a = g(gx, gz) + (g(gx + 1, gz) - g(gx, gz)) * fx;
    let b = g(gx, gz + 1) + (g(gx + 1, gz + 1) - g(gx, gz + 1)) * fx;
    a + (b - a) * fz
}
fn cloud(x: i32, z: i32) -> bool { noise(x, z, 8) * 0.65 + noise(x, z, 2) * 0.35 > 0.58 }

/// Só as faces voltadas para a câmera, das células mais longes para as mais perto (a mistura não depende de z-write).
pub fn mesh(eye: [f32; 3], ticks: f32) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let off = ticks * 0.03;
    let (cx, cz) = (((eye[0] + off) / CELL).floor() as i32, (eye[2] / CELL).floor() as i32);
    let mut cells: Vec<(i32, i32)> = (-R..=R).flat_map(|dx| (-R..=R).map(move |dz| (dx, dz))).filter(|&(dx, dz)| dx * dx + dz * dz <= R * R && cloud(cx + dx, cz + dz)).collect();
    cells.sort_by_key(|&(dx, dz)| -(dx * dx + dz * dz));
    for (dx, dz) in cells {
        let (i, k) = (cx + dx, cz + dz);
        let (x0, z0) = (i as f32 * CELL - off, k as f32 * CELL);
        let (x1, z1, y1) = (x0 + CELL, z0 + CELL, Y + 4.0);
        let mut face = |p: [[f32; 3]; 4], l: f32| {
            let g = (l * 255.0) as u32;
            let q = b.vertices.len() as u32;
            for pos in p { b.vertices.push(Vertex { pos, uv: [0, 0], rgba: g << 24 | g << 16 | g << 8 | 0xCC, tile: 0 }) }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
        };
        if eye[1] < Y { face([[x0, Y, z0], [x1, Y, z0], [x1, Y, z1], [x0, Y, z1]], 0.7) }
        if eye[1] > y1 { face([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], 1.0) }
        for (seen, ni, nk, x, l) in [(eye[0] < x0, i - 1, k, x0, 0.9), (eye[0] > x1, i + 1, k, x1, 0.9)] {
            if seen && !cloud(ni, nk) { face([[x, Y, z0], [x, Y, z1], [x, y1, z1], [x, y1, z0]], l) }
        }
        for (seen, ni, nk, z, l) in [(eye[2] < z0, i, k - 1, z0, 0.8), (eye[2] > z1, i, k + 1, z1, 0.8)] {
            if seen && !cloud(ni, nk) { face([[x0, Y, z], [x1, Y, z], [x1, y1, z], [x0, y1, z]], l) }
        }
    }
    b
}
