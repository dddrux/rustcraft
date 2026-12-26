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

/// `wet` (0..1) fecha o céu em tempo de chuva. Duas camadas: cúmulos fofos e véus finos lá no alto.
pub fn mesh(eye: [f32; 3], ticks: f32, wet: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    layer(&mut b, eye, ticks * 0.012, CELL * 2.0, Y + 62.0, |x, z| {
        // véus esticados no sentido do vento, levemente rosados
        let d = noise(x * 0.3, z, 34.0) * 0.6 + noise(x * 0.4, z, 13.0) * 0.4;
        let c = ((d - 0.56) * 4.0).clamp(0.0, 1.0) * (noise(x, z, 210.0) * 1.6 - 0.3).clamp(0.0, 1.0);
        ([255.0, 240.0, 246.0], c * 0.45)
    });
    layer(&mut b, eye, ticks * 0.03, CELL, Y, |x, z| {
        // o ruído entorta as coordenadas: bordas enroladas em vez de manchas redondas
        let (wx, wz) = (x + (noise(x, z, 37.0) - 0.5) * 30.0, z + (noise(z, x, 37.0) - 0.5) * 30.0);
        let d = noise(wx, wz, 96.0) * 0.52 + noise(wx, wz, 41.0) * 0.28 + noise(wx, wz, 17.0) * 0.20;
        let cover = ((d - 0.47 + 0.22 * wet) * 6.5).clamp(0.0, 1.0);
        // miolo grosso sombreado em lilás, beirada branca e brilhante
        let core = ((d - 0.56 + 0.22 * wet) * 6.0).clamp(0.0, 1.0);
        ([255.0 - 58.0 * core, 254.0 - 50.0 * core, 255.0 - 24.0 * core], cover * 0.92)
    });
    b
}

fn layer(b: &mut Batch, eye: [f32; 3], off: f32, cell: f32, y: f32, f: impl Fn(f32, f32) -> ([f32; 3], f32)) {
    let r = (R as f32 * CELL / cell) as i32;
    let (cx, cz) = (((eye[0] + off) / cell).floor() as i32, (eye[2] / cell).floor() as i32);
    let (n, first) = ((2 * r + 1) as u32, b.vertices.len() as u32);
    for dz in -r..=r { for dx in -r..=r {
        let (wx, wz) = ((cx + dx) as f32 * cell, (cz + dz) as f32 * cell);
        let pos = [wx - off, y, wz];
        let fade = ((r as f32 * cell - (pos[0] - eye[0]).hypot(pos[2] - eye[2])) / 64.0).clamp(0.0, 1.0);   // some aos poucos na beirada
        let (c, a) = f(wx, wz);
        b.vertices.push(Vertex { pos, uv: [0, 0], rgba: (c[0] as u32) << 24 | (c[1] as u32) << 16 | (c[2] as u32) << 8 | (a * fade * 255.0) as u32, tile: 0 });
    } }
    for z in 0..n - 1 { for x in 0..n - 1 {
        let q = first + z * n + x;
        if [q, q + 1, q + n, q + n + 1].iter().any(|&v| b.vertices[v as usize].rgba & 255 > 0) { b.indices.extend([q, q + 1, q + n + 1, q, q + n + 1, q + n]) }
    } }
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
