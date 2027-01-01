//! Relevo natural: continentes e fundo do mar, colinas erodidas, cordilheiras, vales de rio, falésias e ilhas.
use crate::world::{World, SEA};
use std::cell::RefCell;

#[inline] fn smooth(a: f32, b: f32, t: f32) -> f32 { let k = ((t - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
#[inline] fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn v(seed: u32, k: u32, x: f32, z: f32, s: f32) -> f32 { World::vnoise(seed ^ k, x / s, z / s) }

/// Ruído de valor (-1..1) com a derivada, usada para "erodir" as encostas.
fn noise_d(seed: u32, x: f32, z: f32) -> (f32, f32, f32) {
    let (xi, zi) = (x.floor(), z.floor());
    let (fx, fz) = (x - xi, z - zi);
    let q = |f: f32| (f * f * f * (f * (f * 6.0 - 15.0) + 10.0), 30.0 * f * f * (f * (f - 2.0) + 1.0));
    let ((u, du), (w, dw)) = (q(fx), q(fz));
    let g = |a, b| World::noise(seed, xi as i32 + a, zi as i32 + b) * 2.0 - 1.0;
    let (a, b, c, d) = (g(0, 0), g(1, 0), g(0, 1), g(1, 1));
    let k = a - b - c + d;
    (a + (b - a) * u + (c - a) * w + k * u * w, du * (b - a + k * w), dw * (c - a + k * u))
}

/// Soma fractal em que o detalhe some nas encostas íngremes: vales lisos e cristas marcadas, como erosão.
/// `ridged` dobra o ruído para formar espigões. Resultado em 0..1.
fn eroded(seed: u32, mut x: f32, mut z: f32, octaves: u32, ridged: bool) -> f32 {
    let (mut sum, mut amp, mut max, mut gx, mut gz) = (0.0, 1.0, 0.0, 0.0f32, 0.0f32);
    for i in 0..octaves {
        let (n, dx, dz) = noise_d(seed.wrapping_add(i * 1013), x, z);
        gx += dx; gz += dz;
        let val = if ridged { let r = 1.0 - n.abs(); r * r } else { n * 0.5 + 0.5 };
        sum += amp * val / (1.0 + 0.35 * (gx * gx + gz * gz));
        max += amp;
        amp *= 0.5;
        (x, z) = (1.6 * x - 1.2 * z, 1.2 * x + 1.6 * z);   // gira a cada oitava: esconde a grade
    }
    sum / max
}

/// Perfil continental: (continentalidade, altura base).
const SHORE: [(f32, f32); 8] = [(0.0, 34.0), (0.22, 41.0), (0.32, 52.0), (0.37, 61.0), (0.41, 64.0), (0.56, 68.0), (0.76, 73.0), (1.0, 80.0)];
fn base(c: f32) -> f32 {
    let i = SHORE.iter().position(|p| p.0 >= c).unwrap_or(SHORE.len() - 1).max(1);
    let (a, b) = (SHORE[i - 1], SHORE[i]);
    lerp(a.1, b.1, smooth(a.0, b.0, c))
}

/// Peso (0..1) das cordilheiras: faixas longas e ligadas; o ponto inicial fica livre delas.
pub(crate) fn mountains(seed: u32, x: i32, z: i32) -> f32 {
    let (x, z) = (x as f32, z as f32);
    let (wx, wz) = (x + (v(seed, 0x60, x, z, 150.0) - 0.5) * 120.0, z + (v(seed, 0x61, x, z, 150.0) - 0.5) * 120.0);
    let spine = 1.0 - (v(seed, 0x53, 0.8 * wx - 0.6 * wz, 0.6 * wx + 0.8 * wz, 430.0) * 2.0 - 1.0).abs();
    smooth(0.72, 0.97, spine) * smooth(0.36, 0.58, v(seed, 0x62, x, z, 320.0)) * smooth(80.0, 240.0, x.hypot(z))
}

/// Altura natural da coluna (sem vilas), com cache por thread (árvores e inclinação repetem muito).
pub(crate) fn height(seed: u32, x: i32, z: i32) -> i32 {
    const N: usize = 128;
    thread_local! { static C: RefCell<Vec<(u32, i32, i32, i32)>> = RefCell::new(vec![(0, i32::MIN, 0, 0); N * N]); }
    let i = (x as usize & (N - 1)) * N + (z as usize & (N - 1));
    let e = C.with(|c| c.borrow()[i]);
    if (e.0, e.1, e.2) == (seed, x, z) { return e.3 }
    let h = compute(seed, x, z);
    C.with(|c| c.borrow_mut()[i] = (seed, x, z, h));
    h
}

fn compute(seed: u32, xi: i32, zi: i32) -> i32 {
    let (x, z) = (xi as f32, zi as f32);
    let n = |k: u32, s: f32| v(seed, k, x, z, s);
    let dist = x.hypot(z);
    // distorção de domínio: litoral, vales e cristas serpenteiam
    let (wx, wz) = (x + (n(0x70, 90.0) - 0.5) * 48.0 + (n(0x74, 31.0) - 0.5) * 12.0, z + (n(0x71, 90.0) - 0.5) * 48.0 + (n(0x75, 31.0) - 0.5) * 12.0);
    let w = |k: u32, s: f32| v(seed, k, wx, wz, s);
    let cont = (w(0xC0, 520.0) * 0.72 + w(0xC100, 190.0) * 0.28 - 0.5) * 1.45 + 0.49 + 0.24 * (1.0 - smooth(80.0, 420.0, dist));
    let land = smooth(0.37, 0.46, cont);
    let mount = mountains(seed, xi, zi);
    // clima (o mesmo de `biome`)
    let (t, m) = (n(0x51, 200.0), n(0x52, 170.0));
    let hot = smooth(0.56, 0.66, t);
    let swamp = smooth(0.62, 0.72, m) * (1.0 - hot) * smooth(0.34, 0.42, t) * land * (1.0 - mount);
    let detail = n(0x9e37, 13.0) - 0.5;

    let mut h = base(cont) + detail * 1.6;
    // planícies amplas alternam com regiões de colinas erodidas
    let relief = smooth(0.42, 0.74, n(0x57, 270.0));
    h += (eroded(seed ^ 0xE1, wx / 96.0, wz / 96.0, 4, false) - 0.4) * (7.0 + 34.0 * relief) * (0.25 + 0.75 * land) * (1.0 - swamp);
    if mount > 0.0 {
        let ridge = eroded(seed ^ 0xE2, wx / 120.0, wz / 120.0, 5, true);
        h += mount * (12.0 + 104.0 * ridge * ridge.sqrt()) * land.max(0.3);
    }
    // deserto: dunas alongadas
    let dry = hot * (1.0 - smooth(0.38, 0.5, m));
    if dry > 0.0 { let d = 1.0 - (w(0x56, 17.0) * 2.0 - 1.0).abs(); h += d * d * 5.0 * dry * land; }
    h += (61.6 + detail * 4.0 - h) * swamp;
    // mesas em degraus nas terras quentes
    let mesa = smooth(0.54, 0.7, n(0x5B, 110.0)) * hot * land * (1.0 - mount);
    if mesa > 0.0 { let k = smooth(0.4, 0.85, w(0x5F, 58.0)) * 3.0; h += (k.floor() + smooth(0.72, 0.95, k.fract())) * 8.0 * mesa; }
    // falésias: trechos de costa que sobem de uma vez
    let cliff = smooth(0.56, 0.68, n(0xFA, 190.0)) * smooth(0.385, 0.397, cont) * (1.0 - smooth(0.47, 0.6, cont));
    h += cliff * (10.0 + detail * 4.0) * (1.0 - swamp);
    // mar aberto: plataforma rasa na costa, depois fundo com colinas, montes submarinos e fossas
    let deep = 1.0 - smooth(0.22, 0.36, cont);
    if deep > 0.0 {
        let peak = smooth(0.66, 0.92, w(0x0CEB, 44.0));
        let trench = 1.0 - smooth(0.012, 0.07, (w(0x0CEC, 170.0) - 0.5).abs());
        h += deep * ((n(0x0CED, 48.0) - 0.5) * 12.0 + (n(0x0CEE, 19.0) - 0.5) * 5.0 + peak * 14.0 - 7.0 - trench * 14.0);
    }
    // ilhas em mar aberto
    if cont < 0.33 { h += smooth(0.68, 0.9, n(0x15, 66.0)) * (1.0 - smooth(0.25, 0.33, cont)) * 30.0; }
    // pilares de rocha em regiões próprias
    let region = smooth(0.74, 0.82, n(0x5C, 130.0)) * (1.0 - swamp) * (1.0 - hot) * (1.0 - mount) * land;
    if region > 0.0 { h += smooth(0.7, 0.77, w(0x5D, 10.0)) * region * (10.0 + w(0x5E, 23.0) * 20.0); }
    // rios: vale largo e leito estreito; nas montanhas viram gargantas
    // (girado e bem distorcido para o curso não seguir a grade do ruído)
    let (mx, mz) = (wx + (n(0xB2, 120.0) - 0.5) * 110.0 + (n(0xB3, 44.0) - 0.5) * 34.0, wz + (n(0xB4, 120.0) - 0.5) * 110.0 + (n(0xB5, 44.0) - 0.5) * 34.0);
    let r = (v(seed, 0xB1, 0.8 * mx - 0.6 * mz, 0.6 * mx + 0.8 * mz, 290.0) - 0.5).abs();
    let valley = (1.0 - smooth(0.01, 0.09, r)) * (1.0 - mount * 0.65);
    h += (64.5 + detail * 2.0 - h).min(0.0) * valley * valley;
    let bed = (1.0 - smooth(0.006, 0.021, r)) * (1.0 - smooth(0.2, 0.6, mount));
    h += (SEA as f32 - 4.0 - h).min(0.0) * bed;
    // Cacos: rios secos e crateras de impacto
    let k = World::shards(seed, xi, zi) * (1.0 - mount);
    if k > 0.0 { h += (68.0 + detail * 3.0 + World::crater_dy(seed, xi, zi) - h) * k; }
    (h as i32).clamp(8, 200)
}
