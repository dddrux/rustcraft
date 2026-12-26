//! Cúmulos com volume em y=128 (tufos 3D), andando para oeste; névoa rasteira para soft/Vulkan.
use rc_gfx::{Batch, Pipeline, Vertex};

const CELL: f32 = 56.0;   // uma nuvem (no máximo) por célula
const Y: f32 = 128.0;
const R: i32 = 5;   // raio em células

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
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
fn unit(x: f32) -> f32 { x.clamp(0.0, 1.0) }

/// Um tufo: centro, raio e altura relativa dentro da nuvem (0 base, 1 topo).
struct Puff { at: [f32; 3], r: f32, h: f32, a: f32 }

/// Tufos da nuvem da célula (i, k): maiores e mais altos no miolo, base reta.
fn cloud(i: i32, k: i32, wet: f32, out: &mut Vec<Puff>) {
    let cover = noise(i as f32, k as f32, 3.0) * 0.6 + rnd(i, k) * 0.4;
    let size = unit((cover - 0.42 + 0.3 * wet) * 3.0);
    if size <= 0.0 { return }
    let r = |n: i32| rnd(i * 31 + n, k * 17 - n);
    let (ox, oz, y) = ((i as f32 + r(1)) * CELL, (k as f32 + r(2)) * CELL, Y + r(3) * 10.0);
    let (len, wide) = (18.0 + 30.0 * size, 12.0 + 18.0 * size);
    for n in 0..4 + (size * 6.0) as i32 {
        let (u, v) = (r(10 + n * 4) * 2.0 - 1.0, r(11 + n * 4) * 2.0 - 1.0);
        let core = unit(1.0 - (u * u + v * v) * 0.6);
        let rad = 8.0 + (6.0 + 7.0 * r(12 + n * 4)) * core * (0.5 + size);
        let h = core * r(13 + n * 4);
        out.push(Puff { at: [ox + u * len, y + rad * 0.35 + h * 16.0 * size, oz + v * wide], r: rad, h, a: 0.62 + 0.25 * wet });
    }
}

/// Cúmulos com volume: tufos macios virados para a câmera, com paralaxe, topo claro e base sombreada.
/// `wet` (0..1) cobre e escurece o céu.
pub fn mesh(eye: [f32; 3], ticks: f32, wet: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let off = ticks * 0.03;
    let (cx, cz) = (((eye[0] + off) / CELL).floor() as i32, (eye[2] / CELL).floor() as i32);
    let mut puffs = Vec::with_capacity(1024);
    for k in cz - R..=cz + R { for i in cx - R..=cx + R { cloud(i, k, wet, &mut puffs) } }
    for p in &mut puffs { p.at[0] -= off }
    let d2 = |p: &Puff| (0..3).map(|n| (p.at[n] - eye[n]) * (p.at[n] - eye[n])).sum::<f32>();
    puffs.sort_by(|a, b| d2(b).total_cmp(&d2(a)));   // de trás para a frente
    let dirs: [[f32; 2]; 8] = std::array::from_fn(|n| { let (s, c) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); [c, s] });
    for p in puffs {
        let f: [f32; 3] = std::array::from_fn(|n| p.at[n] - eye[n]);
        let fade = unit((R as f32 * CELL - f[0].hypot(f[2])) / 90.0);
        if fade <= 0.0 { continue }
        let flat = f[0].hypot(f[2]);
        let len = flat.hypot(f[1]).max(0.001);
        let right = if flat > 0.001 { [-f[2] / flat, 0.0, f[0] / flat] } else { [1.0, 0.0, 0.0] };
        let up = [(right[1] * f[2] - right[2] * f[1]) / len, (right[2] * f[0] - right[0] * f[2]) / len, (right[0] * f[1] - right[1] * f[0]) / len];
        let up = if up[1] < 0.0 { up.map(|v| -v) } else { up };
        let base = p.at[1] - p.r * 0.45;
        let first = b.vertices.len() as u32;
        let mut put = |x: f32, y: f32, a: f32| {
            let mut pos: [f32; 3] = std::array::from_fn(|n| p.at[n] + (right[n] * x + up[n] * y * 0.8) * p.r);
            pos[1] = pos[1].max(base);
            let lit = unit(0.45 + y * 0.45 + p.h * 0.45);
            let c = mix(mix([168.0, 180.0, 208.0], [255.0, 253.0, 250.0], lit), mix([78.0, 85.0, 104.0], [190.0, 196.0, 210.0], lit), wet);
            b.vertices.push(Vertex { pos, uv: [0, 0], rgba: (c[0] as u32) << 24 | (c[1] as u32) << 16 | (c[2] as u32) << 8 | (a * fade * 255.0) as u32, tile: 0 });
        };
        put(0.0, 0.0, p.a);
        for d in dirs { put(d[0] * 0.55, d[1] * 0.55, p.a * 0.75) }
        for d in dirs { put(d[0] * 0.95, d[1] * 0.95, 0.0) }
        for n in 0..8 {
            let (i, j) = (first + 1 + n, first + 1 + (n + 1) % 8);
            b.indices.extend([first, i, j, i, i + 8, j + 8, i, j + 8, j]);
        }
    }
    b
}

/// Névoa rasteira em duas camadas que se arrastam sobre o chão em volta do jogador. `ground(x, z)` = topo do terreno.
pub fn mist(eye: [f32; 3], ticks: f32, strength: f32, rgb: [f32; 3], ground: impl Fn(i32, i32) -> Option<f32>) -> Batch {
    const S: i32 = 2;   // lado da célula
    const M: i32 = 14;  // raio em células
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let (cx, cz) = ((eye[0] / S as f32).floor() as i32, (eye[2] / S as f32).floor() as i32);
    let col = rgb.iter().fold(0u32, |o, &c| o << 8 | ((c * 0.85 + 0.07) * 255.0).clamp(0.0, 255.0) as u32);
    let at = |k: i32| (-M..=M).map(move |d| (k + d) * S);
    let tops: Vec<Option<f32>> = at(cz).flat_map(|z| at(cx).map(move |x| (x, z))).map(|(x, z)| ground(x, z)).collect();
    let n = (2 * M + 1) as u32;
    // (altura sobre o chão, força, escala do ruído, velocidade)
    for (lift, power, scale, speed) in [(0.35, 95.0, 13.0, 0.022), (1.3, 55.0, 21.0, -0.014)] {
        let first = b.vertices.len() as u32;
        let mut k = 0;
        for z in at(cz) { for x in at(cx) {
            let (fx, fz) = (x as f32 + ticks * speed, z as f32 + ticks * speed * 0.35);
            // duas oitavas: tufos com bordas desfiadas, sem manchas quadradas
            let d = noise(fx, fz, scale) * 0.7 + noise(fx, fz, scale * 0.37) * 0.3;
            let patch = ((d - 0.3) * 2.0).clamp(0.0, 1.0);
            let dist = (x as f32 - eye[0]).hypot(z as f32 - eye[2]);
            // some na beirada e bem perto da câmera (sem parede na cara)
            let fade = ((1.0 - dist / (M * S) as f32) * 2.0).clamp(0.0, 1.0) * ((dist - 1.0) / 5.0).clamp(0.0, 1.0);
            let a = (patch * fade * strength * power) as u32;
            b.vertices.push(Vertex { pos: [x as f32, tops[k].unwrap_or(0.0) + lift, z as f32], uv: [0, 0], rgba: col << 8 | a, tile: 0 });
            k += 1;
        } }
        for z in 0..n - 1 { for x in 0..n - 1 {
            let i = (z * n + x) as usize;
            let c = [i, i + 1, i + n as usize + 1, i + n as usize];
            // só liga cantos com chão e de altura parecida (sem cortinas em barrancos)
            let Some(y) = tops[c[0]] else { continue };
            if c.iter().any(|&v| tops[v].is_none_or(|h| (h - y).abs() > 1.0)) || c.iter().all(|&v| b.vertices[first as usize + v].rgba & 255 == 0) { continue }
            b.indices.extend([c[0], c[1], c[2], c[0], c[2], c[3]].map(|v| first + v as u32));
        } }
    }
    b
}

#[cfg(test)]
mod tests {
    #[test] fn nuvens_leves_e_com_volume() {
        let m = super::mesh([0.0, 70.0, 0.0], 0.0, 0.0);
        assert!(!m.vertices.is_empty() && m.vertices.len() < 20_000);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        let (lo, hi) = m.vertices.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[1]), b.max(v.pos[1])));
        assert!(hi - lo > 20.0);
    }
}
