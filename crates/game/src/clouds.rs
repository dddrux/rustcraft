//! Cúmulos em fatias de ruído a partir de y=128 e cirros no alto, andando para oeste; névoa rasteira para soft/Vulkan.
use rc_gfx::{Batch, Pipeline, Vertex};

const Y: f32 = 128.0;        // base reta dos cúmulos
const STEP: f32 = 7.0;       // lado da célula da grade
const M: i32 = 41;           // raio em células
const SLICES: usize = 8;     // fatias empilhadas que dão o volume
const THICK: f32 = 3.4;      // altura entre fatias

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
/// Ruído em oitavas; cada uma é girada para não aparecer a grade.
fn fbm(x: f32, z: f32) -> f32 {
    let (mut x, mut z, mut sum) = (x, z, 0.0);
    for (p, w) in [(110.0, 0.52), (47.0, 0.26), (22.0, 0.15), (11.0, 0.07)] {
        sum += noise(x, z, p) * w;
        (x, z) = (x * 0.8 - z * 0.6 + 37.0, x * 0.6 + z * 0.8 + 91.0);
    }
    sum
}
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
fn unit(x: f32) -> f32 { x.clamp(0.0, 1.0) }
fn smooth(x: f32) -> f32 { let t = unit(x); t * t * (3.0 - 2.0 * t) }
fn rgba(c: [f32; 3], a: f32) -> u32 { (c[0] as u32) << 24 | (c[1] as u32) << 16 | (c[2] as u32) << 8 | (unit(a) * 255.0) as u32 }

/// Uma camada: grade presa ao vento; só sobem os quadrados que têm nuvem.
fn layer(b: &mut Batch, (x0, z0): (i32, i32), off: f32, y: impl Fn(usize) -> f32, col: &[u32]) {
    let n = (2 * M + 1) as usize;
    let mut map = vec![u32::MAX; n * n];
    for z in 0..n - 1 { for x in 0..n - 1 {
        let c = [z * n + x, z * n + x + 1, (z + 1) * n + x + 1, (z + 1) * n + x];
        if c.iter().all(|&i| col[i] & 255 == 0) { continue }
        let q = c.map(|i| {
            if map[i] == u32::MAX {
                map[i] = b.vertices.len() as u32;
                let pos = [(x0 + (i % n) as i32) as f32 * STEP - off, y(i), (z0 + (i / n) as i32) as f32 * STEP];
                b.vertices.push(Vertex { pos, uv: [0, 0], rgba: col[i], tile: 0 });
            }
            map[i]
        });
        b.indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
    } }
}

/// Cúmulos com volume (base plana e cinzenta, topo em domo e claro) e cirros finos no alto.
/// `wet` (0..1) cobre e escurece o céu.
pub fn mesh(eye: [f32; 3], ticks: f32, wet: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let off = ticks * 0.03;
    let (x0, z0) = (((eye[0] + off) / STEP).floor() as i32 - M, (eye[2] / STEP).floor() as i32 - M);
    let n = (2 * M + 1) as usize;
    let thr = 0.49 - 0.22 * wet;
    // por ponto: espessura da nuvem (0..1), luz vinda do lado do sol e sumiço na beirada
    let pts: Vec<(f32, f32, f32, f32, f32)> = (0..n * n).map(|i| {
        let (x, z) = ((x0 + (i % n) as i32) as f32 * STEP, (z0 + (i / n) as i32) as f32 * STEP);
        let d = fbm(x, z);
        let body = (d - thr) / 0.15;
        let shade = if body > -0.2 { unit(0.6 + (d - fbm(x + 14.0, z + 6.0)) * 4.0) } else { 0.6 };
        let dist = (x - off - eye[0]).hypot(z - eye[2]);
        (body, shade, smooth((M as f32 * STEP - dist) / 90.0), x, z)
    }).collect();
    let below = eye[1] < Y + THICK * SLICES as f32 * 0.5;
    // cirros: fiapos esticados pelo vento
    let cirrus: Vec<u32> = pts.iter().map(|&(_, _, fade, x, z)| {
        let v = noise(x * 0.28 + 500.0, z, 34.0) * 0.65 + noise(x * 0.4, z + 300.0, 13.0) * 0.35;
        rgba([236.0, 241.0, 252.0], smooth((v - 0.55) / 0.3) * fade * 0.32 * (1.0 - wet))
    }).collect();
    if below { layer(&mut b, (x0, z0), off, |_| Y + 85.0, &cirrus) }
    for k in 0..SLICES {
        // sempre da fatia mais distante do olho para a mais próxima
        let s = if below { SLICES - 1 - k } else { k };
        let h = s as f32 / (SLICES - 1) as f32;
        let col: Vec<u32> = pts.iter().map(|&(body, shade, fade, x, z)| {
            // cada fatia tem borda própria, desfiada (sem degraus iguais empilhados)
            let fray = if body > -0.3 { (noise(x + s as f32 * 19.0, z - s as f32 * 7.0, 17.0) - 0.5) * 0.7 } else { 0.0 };
            let cover = smooth((body + fray - h * 0.85) * 2.2);
            let thin = 1.0 - smooth(body);   // bordas finas deixam a luz atravessar
            let lit = unit(h * 0.75 + (shade - 0.5) * 0.9 + thin * 0.35);
            let fair = mix([146.0, 158.0, 184.0], [255.0, 252.0, 246.0], lit);
            let storm = mix([72.0, 78.0, 94.0], [176.0, 183.0, 198.0], lit);
            rgba(mix(fair, storm, wet), cover * fade * (0.44 + 0.12 * wet))
        }).collect();
        // a base é reta; o topo ondula um pouco com a espessura
        layer(&mut b, (x0, z0), off, |i| Y + s as f32 * THICK + unit(pts[i].0) * h * 7.0 + if s > 0 { (noise(pts[i].3, pts[i].4 + s as f32 * 31.0, 23.0) - 0.5) * 6.0 } else { 0.0 }, &col);
    }
    if !below { layer(&mut b, (x0, z0), off, |_| Y + 85.0, &cirrus) }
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
        assert!(!m.vertices.is_empty() && m.vertices.len() < 70_000);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        let (lo, hi) = m.vertices.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[1]), b.max(v.pos[1])));
        assert!(hi - lo > 20.0, "{lo} {hi}");
    }
}
