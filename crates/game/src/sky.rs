//! Céu do vanilla: ciclo de 24000 ticks (20 min), degradê, alvorada/pôr do sol, sol, lua e estrelas.
//! Desenhado antes de tudo, sem z-write e a menos de 180 blocos (não pega névoa). 0 = nascer do sol, 6000 = meio-dia, 18000 = meia-noite.
use rc_gfx::{Batch, Pipeline, Vertex};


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
pub fn light(t: f32) -> f32 { 0.10 + 0.90 * daylight(t) }

/// Direção do sol (x, y) e força da sombra: some à noite e com o sol rente ao horizonte.
pub fn sun(t: f32) -> [f32; 3] { let (s, c) = angle(t).sin_cos(); [-s, c, daylight(t) * ((c - 0.08) * 5.0).clamp(0.0, 1.0)] }

/// Peso da neblina (0..1): leve ao meio-dia, fechada à noite e pior na alvorada.
pub fn gloom(t: f32) -> f32 {
    let dawn = ((t + 500.0).rem_euclid(24000.0) / 1800.0).min((24000.0 - (t + 500.0).rem_euclid(24000.0)) / 1800.0);
    (0.35 + 0.4 * (1.0 - daylight(t)) + 0.3 * (-dawn * dawn).exp()).min(1.0)
}

/// Cores por horário: (tick, zênite, horizonte).
const KEYS: [(f32, [f32; 3], [f32; 3]); 12] = [
    (0.0, [98.0, 114.0, 196.0], [255.0, 150.0, 146.0]),     // nascer rosado
    (700.0, [92.0, 134.0, 222.0], [255.0, 204.0, 158.0]),   // pêssego
    (1500.0, [78.0, 146.0, 240.0], [196.0, 224.0, 255.0]),  // manhã
    (6000.0, [40.0, 106.0, 224.0], [164.0, 208.0, 255.0]),  // meio-dia
    (10000.0, [66.0, 124.0, 218.0], [216.0, 218.0, 232.0]), // tarde
    (11500.0, [82.0, 104.0, 184.0], [255.0, 176.0, 74.0]),  // hora dourada
    (12500.0, [80.0, 46.0, 124.0], [255.0, 84.0, 36.0]),   // pôr do sol
    (13500.0, [20.0, 22.0, 70.0], [112.0, 46.0, 98.0]),      // crepúsculo
    (15000.0, [1.0, 1.0, 5.0], [4.0, 6.0, 15.0]),           // noite
    (21500.0, [1.0, 1.0, 5.0], [4.0, 6.0, 15.0]),
    (22800.0, [18.0, 24.0, 66.0], [104.0, 64.0, 108.0]),    // alvorada
    (24000.0, [98.0, 114.0, 196.0], [255.0, 150.0, 146.0]),
];

/// Cor do céu (0..255) na altura `k` (0 = horizonte) e azimute `az`.
fn tone(t: f32, k: f32, az: f32) -> [f32; 3] {
    let t = t.rem_euclid(24000.0);
    let i = KEYS.iter().rposition(|x| x.0 <= t).unwrap_or(0).min(KEYS.len() - 2);
    let (a, b) = (KEYS[i], KEYS[i + 1]);
    let f = (t - a.0) / (b.0 - a.0);
    let (s, c) = angle(t).sin_cos();
    // no nascer/pôr, o lado oposto ao sol fica mais frio
    let away = (1.0 - az.cos() * -s.signum()) * 0.5;
    let cool = (1.0 - c.abs() / 0.4).max(0.0) * away * 0.6;
    let c: [f32; 3] = std::array::from_fn(|n| {
        let z = a.1[n] + (b.1[n] - a.1[n]) * f;
        let h = a.2[n] + (b.2[n] - a.2[n]) * f;
        let h = h + (z - h) * cool;
        h + (z - h) * k
    });
    // leve véu cinza, sem apagar o azul
    let gray = c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
    c.map(|x| (x + (gray - x) * 0.18) * 0.95)
}
/// Cor da névoa: o horizonte na direção do olhar (0..1).
pub fn fog_color(t: f32, yaw: f32) -> [f32; 3] { tone(t, 0.0, yaw.cos().atan2(-yaw.sin())).map(|x| x / 255.0) }

fn empty() -> Batch { Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 } }

/// Degradê do céu em volta de `e`.
fn dome(b: &mut Batch, e: D, ticks: f32) {
    // anéis (elevação em graus, quanto de azul)
    let rings: [(f32, f32); 7] = [(-90.0, 0.0), (0.0, 0.0), (5.0, 0.25), (12.0, 0.6), (22.0, 0.85), (35.0, 1.0), (90.0, 1.0)];
    let at = |el: f32, i: u32| { let (el, az) = (el.to_radians(), i as f32 / 16.0 * std::f32::consts::TAU); [100.0 * el.cos() * az.cos(), 100.0 * el.sin(), 100.0 * el.cos() * az.sin()] };
    let color = |k: f32, i: u32| {
        let v = tone(ticks, k, i as f32 / 16.0 * std::f32::consts::TAU).map(|x| x as u32);
        v[0] << 24 | v[1] << 16 | v[2] << 8 | 255
    };
    for w in rings.windows(2) { for i in 0..16 {
        let ((a, ka), (d, kd)) = (w[0], w[1]);
        quad(b, e, [(at(a, i), color(ka, i)), (at(a, i + 1), color(ka, i + 1)), (at(d, i + 1), color(kd, i + 1)), (at(d, i), color(kd, i))]);
    } }
}

/// Céu da meia-noite do jogo (sem a lua, que os menus desenham à parte). `t` em ticks anima cintilação e estrelas cadentes.
pub(crate) fn menu_mesh(t: f32) -> Batch {
    const MIDNIGHT: f32 = 18000.0;
    let mut b = empty();
    dome(&mut b, [0.0; 3], MIDNIGHT);
    night(&mut b, [0.0; 3], t, angle(MIDNIGHT).sin_cos(), 1.0);
    planet(&mut b, [0.0; 3], MIDNIGHT, 0.0, t, Some(10.0));   // inteiro: o menu não tem chão
    b
}

pub fn mesh(e: [f32; 3], ticks: f32) -> Batch {
    let mut b = empty();
    let (s, c) = angle(ticks).sin_cos();
    let day = daylight(ticks);
    dome(&mut b, e, ticks);
    night(&mut b, e, ticks, (s, c), (1.0 - day * 1.5).max(0.0));
    // brilho suave em volta do sol
    let halo = |a: f32, r: f32| { let (u, z) = (a.cos() * r, a.sin() * r); [-92.0 * s - c * u, 92.0 * c - s * u, z] };
    let glow = 0xFFF0_C000 | (day * 90.0) as u32;
    for i in 0..16 {
        let (a, d) = (i as f32 / 16.0 * std::f32::consts::TAU, (i + 1) as f32 / 16.0 * std::f32::consts::TAU);
        quad(&mut b, e, [(halo(0.0, 0.0), glow), (halo(a, 30.0), 0xFFF0_C000), (halo(d, 30.0), 0xFFF0_C000), (halo(d, 30.0), 0xFFF0_C000)]);
    }
    // corpo celeste na direção (-s, c): distância `r`, meio-lado `h`, deslocado (u, z)
    let mut square = |dir: f32, r: f32, u: f32, z: f32, h: f32, rgba: u32| {
        let (dx, dy) = (-s * dir, c * dir);
        let p = |a: f32, k: f32| { let (v, z) = (u + a * h, z + k * h); ([r * dx - dy * v, r * dy + dx * v, z], rgba) };
        quad(&mut b, e, [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    };
    square(1.0, 90.0, 0.0, 0.0, 11.0, 0xFFF4_B060);
    square(1.0, 90.0, 0.0, 0.0, 7.0, 0xFFFF_E8FF);
    moon(&mut b, e, ticks, [s, -c, 0.0]);
    planet(&mut b, e, ticks, day, ticks, None);
    b
}

type D = [f32; 3];
fn norm(v: D) -> D { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6); v.map(|x| x / l) }
fn cross(a: D, b: D) -> D { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn mix(a: D, u: D, x: f32, v: D, y: f32) -> D { std::array::from_fn(|i| a[i] + u[i] * x + v[i] * y) }
fn basis(d: D) -> (D, D) { let u = norm(cross(if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }, d)); (u, cross(d, u)) }
fn rgba(rgb: u32, a: f32) -> u32 { rgb << 8 | (a.clamp(0.0, 1.0) * 255.0) as u32 }
/// Sorteio fixo em 0..1.
fn rnd(i: u32, n: u32) -> f32 {
    let mut x = i.wrapping_mul(374761393) ^ n.wrapping_mul(668265263);
    x = (x ^ (x >> 13)).wrapping_mul(1274126177);
    ((x ^ (x >> 16)) & 0xFFFF) as f32 / 65535.0
}
/// Ruído fractal 3D (0..1): sem emendas na esfera.
fn fbm(p: D) -> f32 {
    let (mut sum, mut amp, mut f) = (0.0, 0.5, 1.0);
    for _ in 0..4 {
        let q = p.map(|x| x * f);
        let i = q.map(|x| x.floor() as i32);
        let w: D = std::array::from_fn(|k| { let t = q[k] - q[k].floor(); t * t * (3.0 - 2.0 * t) });
        let mut v = 0.0;
        for c in 0..8 {
            let o = [c & 1, c >> 1 & 1, c >> 2 & 1];
            let h = rnd((i[0] + o[0]) as u32, ((i[1] + o[1]) * 157 + (i[2] + o[2]) * 7919) as u32);
            v += h * (0..3).map(|k| if o[k] == 1 { w[k] } else { 1.0 - w[k] }).product::<f32>();
        }
        sum += v * amp; amp *= 0.5; f *= 2.1;
    }
    sum / 0.9375
}
/// Disco com degradê do centro à borda; `square` deforma em quadrado de cantos suaves.
fn disc(out: &mut Vec<[(D, u32); 4]>, d: D, dist: f32, r: f32, center: u32, edge: u32, square: bool) {
    let d = norm(d);
    let (u, v) = basis(d);
    let c = d.map(|x| x * dist);
    let rim = |i: u32| {
        let (y, x) = (i as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
        let k = if square { r / x.abs().max(y.abs()).powf(0.8) } else { r };
        (mix(c, u, x * k, v, y * k), edge)
    };
    for i in 0..16 { out.push([(c, center), rim(i), rim(i + 1), (c, center)]) }
}
fn point(out: &mut Vec<[(D, u32); 4]>, d: D, h: f32, col: u32) {
    let d = norm(d);
    let (u, v) = basis(d);
    let p = |x: f32, y: f32| (mix(d.map(|k| k * 95.0), u, x * h, v, y * h), col);
    out.push([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
}

struct Night { glow: Vec<[(D, u32); 4]>, stars: Vec<[(D, u32); 4]> }

/// Geometria fixa do céu noturno, gerada uma vez só (coordenadas celestes).
fn build() -> Night {
    let (mut glow, mut stars) = (vec![], vec![]);
    let (axis, side) = (norm([0.55, 0.25, 0.8]), norm([-0.8, 0.0, 0.55]));
    let fwd = cross(axis, side);
    let on = |a: f32, off: f32| norm(mix(mix([0.0; 3], side, a.cos(), fwd, a.sin()), axis, off, axis, 0.0));
    // densidade da via láctea: faixa irregular, núcleo mais forte e veios escuros de poeira
    let milky = |a: f32, off: f32| {
        let p = on(a, off);
        // distorção do domínio: filamentos em vez de manchas lisas
        let w = fbm(p.map(|x| x * 8.0 + 2.0)) - 0.5;
        let off = off + w * 0.09;
        let body = (-(off / 0.17).powi(2)).exp() * (fbm(p.map(|x| x * 9.0 + w * 3.0)) * 2.8 - 0.85).max(0.0);
        let lane = (-((off - (fbm(p.map(|x| x * 4.0 + 9.0)) - 0.5) * 0.2) / 0.045).powi(2)).exp();
        let dust = (lane * (fbm(p.map(|x| x * 22.0 + w * 4.0)) * 3.6 - 1.1)).clamp(0.0, 0.9);
        let core = (0.5 + 0.5 * (a - 1.6).cos()).powi(3);
        ((body * (0.6 + 0.8 * core) * (1.0 - dust)).min(1.0), core)
    };
    const NA: u32 = 240; const NO: u32 = 44;
    let vert = |i: u32, j: u32| {
        let (a, off) = (i as f32 / NA as f32 * std::f32::consts::TAU, (j as f32 / NO as f32 - 0.5) * 0.7);
        let (m, core) = milky(a, off);
        let col = if core > 0.45 { 0xB9A48C } else if fbm(on(a, off).map(|x| x * 3.0 + 4.0)) > 0.52 { 0x8D7FB0 } else { 0x7D93C4 };
        let edge = if j == 0 || j == NO { 0.0 } else { 1.0 };
        (on(a, off).map(|x| x * 96.0), rgba(col, m * (0.2 + 0.14 * fbm(on(a, off).map(|x| x * 30.0))) * edge))
    };
    for i in 0..NA { for j in 0..NO { glow.push([vert(i, j), vert(i + 1, j), vert(i + 1, j + 1), vert(i, j + 1)]) } }
    // poeira de estrelas concentrada onde a via láctea é densa
    for i in 0..10000 {
        let (a, off) = (rnd(i, 20) * std::f32::consts::TAU, (rnd(i, 21) + rnd(i, 22) - 1.0) * 0.32);
        if rnd(i, 23) > milky(a, off).0 * 1.3 { continue }
        point(&mut stars, on(a, off), 0.055 + rnd(i, 24) * 0.04, rgba(0xDCE2FF, 0.3 + rnd(i, 25) * 0.45));
    }
    // estrelas do campo: muitas fracas, poucas brilhantes com halo redondo
    for i in 0..3200 {
        let (y, a) = (rnd(i, 30) * 2.0 - 1.0, rnd(i, 31) * std::f32::consts::TAU);
        let d = [(1.0 - y * y).sqrt() * a.cos(), y, (1.0 - y * y).sqrt() * a.sin()];
        let m = rnd(i, 33).powi(9);
        let col = [0xFFFFFF, 0xF4F6FF, 0xB8CCFF, 0xD6E4FF, 0xFFF0CC, 0xFFD2A8][(rnd(i, 36) * 5.99) as usize];
        point(&mut stars, d, 0.06 + m * 0.17 + rnd(i, 34) * 0.02, rgba(col, 0.2 + rnd(i, 35).powi(2) * 0.5 + m));
        if m > 0.55 { disc(&mut glow, d, 95.0, 0.4 + m * 0.55, rgba(col, 0.28 * m), rgba(col, 0.0), false) }
    }
    // galáxias quadradas: espirais de estrelinhas com braços em quadrado
    let galaxies: [(D, f32, u32, u32, f32); 5] = [
        ([0.45, -0.75, -0.35], 7.0, 0xFFE9C0, 0x9DB4FF, 0.3),
        ([-0.6, -0.55, 0.3], 4.8, 0xFFDCEC, 0xC592F0, 1.2),
        ([0.1, -0.45, 0.85], 3.6, 0xE8FFFF, 0x7FD6E0, 2.1),
        ([-0.25, -0.35, -0.9], 3.0, 0xFFE8D0, 0xF0A0A8, 0.8),
        ([0.2, 0.7, 0.4], 5.0, 0xFFE9C0, 0x9DB4FF, 1.7),
    ];
    for (g, &(dir, size, core, arm, turn)) in galaxies.iter().enumerate() {
        let d = norm(dir);
        let (u, v) = basis(d);
        let (ts, tc) = turn.sin_cos();
        disc(&mut glow, d, 95.5, size * 1.1, rgba(arm, 0.13), rgba(arm, 0.0), true);
        disc(&mut glow, d, 95.0, size * 0.3, rgba(core, 0.75), rgba(core, 0.0), true);
        for i in 0..650u32 {
            let k = i + g as u32 * 1000;
            let r = rnd(k, 50).powf(1.2);
            let th = (i % 2) as f32 * std::f32::consts::PI + r * 5.2 + (rnd(k, 51) - 0.5) * 0.7;
            let (y, x) = th.sin_cos();
            let q = r * size / x.abs().max(y.abs());
            let (x, y) = (x * q + (rnd(k, 52) - 0.5) * size * 0.09, (y * q + (rnd(k, 53) - 0.5) * size * 0.09) * 0.65);
            let col = if rnd(k, 54) > 0.93 { 0xFFFFFF } else if rnd(k, 54) < 0.04 { 0xFF7FA0 } else if r < 0.3 { core } else { arm };
            point(&mut stars, mix(d.map(|x| x * 95.0), u, x * tc - y * ts, v, x * ts + y * tc), 0.055 + rnd(k, 55).powi(4) * 0.08, rgba(col, (1.0 - r * 0.75) * (0.5 + rnd(k, 56) * 0.5)));
        }
    }
    Night { glow, stars }
}

/// Emite o céu noturno girado junto com o sol, com cintilação e estrelas cadentes.
fn night(b: &mut Batch, e: D, t: f32, (s, c): (f32, f32), vis: f32) {
    if vis <= 0.0 { return }
    static SKY: std::sync::OnceLock<Night> = std::sync::OnceLock::new();
    let sky = SKY.get_or_init(build);
    let mut emit = |q: &[(D, u32); 4], k: f32| {
        let p = q.map(|(d, col)| {
            let a = ((col & 255) as f32 * vis * k).min(255.0) as u32;
            ([c * d[0] - s * d[1], s * d[0] + c * d[1], d[2]], col & !255 | a)
        });
        if p[0].0[1] > -32.0 { quad(b, e, p) }
    };
    for q in &sky.glow { emit(q, 1.0) }
    for (i, q) in sky.stars.iter().enumerate() {
        let tw = if i % 4 == 0 { 0.75 + 0.3 * (t * (0.08 + (i % 17) as f32 * 0.01) + i as f32).sin() } else { 1.0 };
        emit(q, tw);
    }
    // estrela cadente a cada 7 s, com rastro fino
    let life = (t / 140.0).fract() * 6.0;
    if life < 1.0 {
        let n = (t / 140.0) as u32;
        let from = norm([rnd(n, 60) - 0.5, -0.8, rnd(n, 61) - 0.5]);
        let to = norm([rnd(n, 62) - 0.5, rnd(n, 63) - 0.5, rnd(n, 64) - 0.5]);
        let mut trail = vec![];
        for k in 0..40 {
            let q = life * 0.45 - k as f32 * 0.004;
            if q < 0.0 { break }
            let f = 1.0 - k as f32 / 40.0;
            point(&mut trail, mix(from, to, q * 0.5, to, 0.0), 0.14 * f, rgba(0xE8F4FF, f * (1.0 - life)));
        }
        for q in &trail { emit(q, 1.0) }
    }
}

/// Planeta gigante quadrado com anéis quadrados, parado no rumo +z (fora do caminho do sol e da lua).
/// De dia fica alto, visto através do ar (some no azul, esquenta no pôr do sol).
/// À noite desce, mostra só o alto em um crescente frio, com anéis de poeira de estrelas como as galáxias.
fn planet(b: &mut Batch, e: D, t: f32, day: f32, anim: f32, lone: Option<f32>) {
    const H: f32 = 22.0;   // meio-lado
    let lift = day * day * (3.0 - 2.0 * day);
    let (sn, cs) = lone.unwrap_or(-4.0 + 33.0 * lift).to_radians().sin_cos();
    let (d, u, v) = ([0.0, sn, cs], [-1.0, 0.0, 0.0], [0.0, cs, -sn]);   // direção, direita, cima
    let at = |x: f32, y: f32| mix(d.map(|k| k * 98.0), u, x * H, v, y * H);
    let tilt = |x: f32, y: f32| { let (s, c) = 0.32f32.sin_cos(); at(x * c - y * s, x * s + y * c) };
    // cor final num ponto: de dia a luz do planeta se soma à do céu; à noite vira cinza azulado como a lua
    let paint = |p: D, rgb: [f32; 3], lit: f32, a: f32| -> u32 {
        let el = (p[1] / 98.0).clamp(-1.0, 1.0).asin().to_degrees();
        let k = if el < 12.0 { (el / 20.0).max(0.0) } else { 0.6 + (el - 12.0) / 57.0 }.min(1.0);
        let sky = tone(t, k, p[2].atan2(p[0]));
        let haze = 0.25 + 0.75 * (el / 30.0).clamp(0.0, 1.0);   // mais ar perto do horizonte
        let gray = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
        let c: D = std::array::from_fn(|n| {
            let air = sky[n] + (255.0 - sky[n]) * (rgb[n] / 255.0).powi(3) * lit * 0.95 * haze;
            let cold = (gray * 0.8 + rgb[n] * 0.2) * [0.90, 0.95, 1.08][n];
            let night = sky[n] + (cold - sky[n]).max(0.0) * lit;
            night + (air - night) * day
        });
        rgba(c.iter().fold(0, |o, &x| o << 8 | x.clamp(0.0, 255.0) as u32), a)
    };
    let put = |b: &mut Batch, p: [(D, u32); 4]| if lone.is_some() || p.iter().map(|q| q.0[1]).sum::<f32>() > 0.0 { quad(b, e, p) };
    let side_of = |side: u32, s: f32| match side { 0 => (s, 1.0), 1 => (1.0, s), 2 => (s, -1.0), _ => (-1.0, s) };
    // anéis de borda macia; `front` = metade que passa na frente do corpo
    let rings = |b: &mut Batch, front: bool| {
        for &(r0, r1, col, a) in &[(1.28f32, 1.52f32, [190.0, 175.0, 225.0], 0.45), (1.55, 1.95, [245.0, 225.0, 195.0], 0.75), (2.00, 2.14, [175.0, 215.0, 245.0], 0.45)] {
            let a = a * (0.38 + 0.47 * day);
            for side in 0..4u32 { for i in 0..16u32 {
                let (s0, s1) = (i as f32 / 8.0 - 1.0, i as f32 / 8.0 - 0.875);
                let (p, q) = (side_of(side, s0), side_of(side, s1));
                if (p.1 + q.1 < 0.0) != front { continue }
                let vert = |p: (f32, f32), r: f32, a: f32| { let w = tilt(p.0 * r, p.1 * r * 0.3); (w, paint(w, col, 1.0, a)) };
                let m = (r0 + r1) * 0.5;
                for (lo, hi, al, ah) in [(r0, m, 0.0, a), (m, r1, a, 0.0)] { put(b, [vert(p, lo, al), vert(q, lo, al), vert(q, hi, ah), vert(p, hi, ah)]) }
            } }
        }
        // poeira de estrelas sobre os anéis, só quando escurece
        let night = 1.0 - day;
        if night <= 0.05 { return }
        let mut dust = vec![];
        for i in 0..900u32 {
            let p = side_of(i % 4, rnd(i, 220) * 2.0 - 1.0);
            if (p.1 < 0.0) != front { continue }
            let r = 1.28 + rnd(i, 221) * 0.86;
            let tw = 0.75 + 0.25 * (anim * 0.06 + i as f32).sin();
            let col = [0xFFFFFF, 0xB8CCFF, 0xFFE9C0, 0xC592F0][(i % 7).min(3) as usize];
            point(&mut dust, tilt(p.0 * r, p.1 * r * 0.3), 0.06 + rnd(i, 222).powi(4) * 0.14, rgba(col, night * tw * (0.35 + 0.6 * rnd(i, 223))));
        }
        for q in dust { put(b, q) }
    };
    // brilho próprio, redondo e fraco, como o da lua
    let mut glow = vec![];
    let c = mix(d, v, 0.12, v, 0.0);
    disc(&mut glow, c, 99.0, H * 2.1, rgba(0xC9D8FF, 0.16 - 0.08 * day), rgba(0xC9D8FF, 0.0), false);
    for q in glow { put(b, q) }
    rings(b, false);
    // corpo: 32×32 pixels com grão, faixas suaves e sombra em degraus
    const BANDS: [[f32; 3]; 6] = [[225.0, 185.0, 155.0], [250.0, 232.0, 205.0], [200.0, 145.0, 165.0], [235.0, 205.0, 175.0], [165.0, 150.0, 205.0], [220.0, 175.0, 160.0]];
    const N: u32 = 32;
    for j in 0..N { for i in 0..N {
        let p = |i: u32, j: u32| (i as f32 / N as f32 * 2.0 - 1.0, j as f32 / N as f32 * 2.0 - 1.0);
        let ((x0, y0), (x1, y1)) = (p(i, j), p(i + 1, j + 1));
        let wave = (j as f32 + (i as f32 * 0.3 + anim * 0.002).sin() * 1.6 + (i as f32 * 0.11).sin() * 2.0) / 4.5;
        let (k, f) = (wave.floor() as i32, wave - wave.floor());
        let (c0, c1) = (BANDS[k.rem_euclid(6) as usize], BANDS[(k + 1).rem_euclid(6) as usize]);
        let f = ((f - 0.6) / 0.4).max(0.0);
        let storm = (i as i32 - 20).abs().max((j as i32 - 11).abs() * 2);
        let grain = 0.93 + 0.14 * rnd(i + j * N, 200);
        let col: D = std::array::from_fn(|n| { let c = c0[n] + (c1[n] - c0[n]) * f; (if storm <= 3 { c * 0.72 + [70.0, 20.0, 30.0][n] } else { c }) * grain });
        // luz do alto: de dia quase cheio, à noite um crescente que apaga depressa para baixo
        let side = y0 * 0.85 - x0 * 0.5;
        let day_lit = (0.75 + 0.35 * side).clamp(0.12, 1.0);
        let night_lit = ((side - 0.15) * 1.1).clamp(0.0, 0.92) + 0.03;
        let lit = night_lit + (day_lit - night_lit) * day;
        put(b, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| { let w = at(x, y); (w, paint(w, col, lit, 1.0)) }));
    } }
    rings(b, true);
    for (x, y, h, col) in [(-2.05, 0.95, 0.15, [185.0, 225.0, 230.0]), (1.75, 1.35, 0.09, [235.0, 200.0, 215.0])] {
        let y = y + (anim * 0.004 + x).sin() * 0.06;
        for (dx, dy, lit) in [(-1.0, -1.0, 0.55), (0.0, -1.0, 0.35), (-1.0, 0.0, 1.0), (0.0, 0.0, 0.75)] {
            let (x, y) = (x + dx * h, y + dy * h);
            put(b, [(x, y), (x + h, y), (x + h, y + h), (x, y + h)].map(|(x, y)| { let w = at(x, y); (w, paint(w, col, lit, 1.0)) }));
        }
    }
}

/// Textura da lua (16×16): cor do pixel e se ele é da metade direita. Usada no céu e nos menus.
pub(crate) fn moon_texel(i: u32, j: u32) -> (u32, bool) {
    const CUT: [u32; 16] = [8, 8, 7, 7, 8, 9, 9, 8, 7, 7, 8, 8, 9, 8, 8, 7];   // coluna onde cada linha se parte
    const HOLES: [(i32, i32, i32); 6] = [(3, 3, 2), (12, 4, 1), (4, 11, 1), (11, 11, 2), (2, 7, 0), (13, 14, 0)];   // crateras: (coluna, linha, raio)
    let mut l = 188.0 + (rnd(i + j * 16, 70) * 4.0).floor() * 13.0;   // grão em 4 tons
    for &(cx, cy, r) in &HOLES {
        let k = (i as i32 - cx).abs().max((j as i32 - cy).abs());
        if k <= r { l -= if k == r && r > 0 { 40.0 } else { 62.0 } }
    }
    let l = l.clamp(90.0, 236.0) as u32;
    (l << 24 | l << 16 | (l + 6) << 8 | 255, i >= CUT[j as usize])
}

static WHOLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Fim da história: a lua volta a ficar inteira.
pub(crate) fn set_moon_whole(v: bool) { WHOLE.store(v, std::sync::atomic::Ordering::Relaxed) }

/// Lua quadrada 16×16 em pixels, partida ao meio, com fragmentos soltos.
fn moon(b: &mut Batch, e: D, t: f32, d: D) {
    const R: f32 = 7.0;          // meio-lado
    const P: f32 = R / 8.0;      // lado de um pixel
    let d = norm(d);
    let u = [0.0, 0.0, 1.0];     // eixos fixos: os lados ficam retos, como os do sol
    let v = cross(d, u);
    let at = |x: f32, y: f32| mix(d.map(|k| k * 90.0), u, x, v, y);
    let whole = WHOLE.load(std::sync::atomic::Ordering::Relaxed);
    let mut q = vec![];
    // brilho próprio de cada metade: redondo e bem fraco, centrado nela
    for (x, y) in [(-R * 0.5 - 1.8, 0.3), (R * 0.5 + 3.6, -1.6)] {
        disc(&mut q, at(x, y), 90.4, R * 1.7, 0xC9D8FF38, 0xC9D8FF00, false);
        disc(&mut q, at(x, y), 90.3, R * 1.05, 0xDCE6FF34, 0xDCE6FF00, false);
    }
    // quadrado de lado `w` em (x, y), girado `ang` em torno de `o` e deslocado `m`
    let mut px = |x: f32, y: f32, w: f32, col: u32, ang: f32, o: (f32, f32), m: (f32, f32)| {
        let (sn, cs) = ang.sin_cos();
        let p = |x: f32, y: f32| { let (dx, dy) = (x - o.0, y - o.1); (at(o.0 + m.0 + dx * cs - dy * sn, o.1 + m.1 + dx * sn + dy * cs), col) };
        q.push([p(x, y), p(x + w, y), p(x + w, y + w), p(x, y + w)]);
    };
    for j in 0..16u32 {
        for i in 0..16u32 {
            let (col, right) = moon_texel(i, j);
            // a metade esquerda fica em pé; a direita tomba e se afasta
            let (ang, o, m) = if whole { (0.0, (0.0, 0.0), (0.0, 0.0)) } else if !right { (0.0, (-R * 0.5, 0.0), (-1.8, 0.3)) } else { (-0.42, (R * 0.5, 0.0), (3.6, -1.6)) };
            px(-R + i as f32 * P, -R + j as f32 * P, P, col, ang, o, m);
        }
    }
    // fragmentos quadrados flutuando na fenda
    for i in 0..if whole { 0u32 } else { 26 } {
        let x = (rnd(i, 91) - 0.5) * 4.0 + 0.6 + (t * 0.004 + i as f32).sin() * 0.15;
        let y = (rnd(i, 90) - 0.5) * R * 2.2 + (t * 0.003 + i as f32 * 2.0).cos() * 0.2;
        let l = 110 + (rnd(i, 93) * 90.0) as u32;
        px(x, y, P * if i < 5 { 0.9 } else { 0.4 }, l << 24 | l << 16 | (l + 6) << 8 | 255, i as f32, (x, y), (0.0, 0.0));
    }
    for p in q { quad(b, e, p) }
}

/// Céu montado numa thread própria. A malha só depende da hora (a câmera entra como deslocamento), então o quadro
/// apenas copia a última pronta e a move até o olho, sem refazer estrelas, lua e planeta a cada vez.
#[derive(Default)]
pub struct Worker { link: Option<(std::sync::mpsc::Sender<f32>, std::sync::mpsc::Receiver<(f32, Batch)>)>, last: Option<(f32, Batch)>, asked: f32 }

impl Worker {
    pub fn get(&mut self, e: [f32; 3], ticks: f32) -> Batch {
        #[cfg(target_arch = "wasm32")] if true { return mesh(e, ticks) }
        let (tx, rx) = self.link.get_or_insert_with(|| {
            let (tx, jobs) = std::sync::mpsc::channel::<f32>();
            let (done, rx) = std::sync::mpsc::channel();
            // termina sozinha quando o jogo solta o canal
            std::thread::spawn(move || while let Ok(mut t) = jobs.recv() {
                while let Ok(n) = jobs.try_recv() { t = n }   // só a hora mais nova interessa
                if done.send((t, mesh([0.0; 3], t))).is_err() { break }
            });
            (tx, rx)
        });
        while let Ok(r) = rx.try_recv() { self.last = Some(r) }
        // primeiro quadro ou salto de hora (/time, dormir): monta na hora para não mostrar o céu errado
        if self.last.as_ref().map_or(true, |l| (l.0 - ticks).abs() > 4.0) { self.last = Some((ticks, mesh([0.0; 3], ticks))); self.asked = ticks }
        else if self.asked != ticks { self.asked = ticks; let _ = tx.send(ticks); }
        let mut b = self.last.as_ref().map(|(_, b)| Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: b.pipeline, vertices: b.vertices.clone(), indices: b.indices.clone(), id: 0 }).unwrap_or_else(empty);
        for v in &mut b.vertices { for k in 0..3 { v.pos[k] += e[k] } }
        b
    }
}
