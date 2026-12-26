//! Fundo dos menus: galáxia espiral + lua 3D (esfera com crateras, projetada na CPU). No menu ela está inteira
//! (só trincada); ao entrar num mundo ela explode. Só triângulos coloridos, sem textura.
use crate::hud::quad;
use rc_gfx::{Batch, Pipeline, Vertex};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Duração da quebra ao entrar no jogo (segundos).
pub const BREAK: f32 = 4.2;
/// Instante do estouro (casado com `assets/sounds/explosion/lua.wav`).
const BLAST: f32 = 1.85;

pub fn batch() -> Batch { Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] } }
fn rnd(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(374761393) ^ k.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}
fn poly(b: &mut Batch, p: [(f32, f32, u32); 4]) {
    let i = b.vertices.len() as u32;
    for (x, y, rgba) in p { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
fn a(c: u32, k: f32) -> u32 { (c & !255) | ((c & 255) as f32 * k.clamp(0.0, 1.0)) as u32 }
/// Brilho redondo (ou elíptico) que some na borda.
fn glow(b: &mut Batch, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
    for i in 0..20 {
        let p = |k: f32| { let (s, co) = (k / 20.0 * TAU).sin_cos(); (x + co * rx, y + s * ry, c & !255) };
        let n = b.vertices.len() as u32;   // só um triângulo (o degenerado riscava o Soft)
        for (x, y, rgba) in [(x, y, c), p(i as f32), p(i as f32 + 1.0)] { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
        b.indices.extend([n, n + 1, n + 2]);
    }
}
fn dot(b: &mut Batch, x: f32, y: f32, w: f32, c: u32) { quad(b, x, y, x + w, y + w, c) }

fn galaxy(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    poly(b, [(0.0, 0.0, 0x04040DFF), (w, 0.0, 0x0A0720FF), (w, h, 0x140A2AFF), (0.0, h, 0x070B1CFF)]);
    for (i, c) in [0x5B2A8C50u32, 0x1E4E8C48, 0x8C2A6A30, 0x20707830].into_iter().enumerate() {   // nebulosas
        let k = i as f32;
        glow(b, w * (0.15 + 0.25 * k) + (t * 0.05 + k).sin() * 8.0 * s, h * (0.25 + 0.5 * rnd(i as u32, 1)), w * 0.3, h * 0.28, c);
    }
    for i in 0..220 {   // estrelas: deriva lenta em 3 profundidades + cintilação
        let z = 1.0 + (i % 3) as f32;
        let x = (rnd(i, 2) * w + t * z * 1.2 * s).rem_euclid(w);
        let tw = 0.55 + 0.45 * (t * (1.0 + rnd(i, 4) * 2.0) + i as f32).sin();
        dot(b, x, rnd(i, 3) * h, s * 0.35 * z, a([0xAFC4FFFF, 0xFFFFFFFF, 0xFFE3C0FF][(i % 3) as usize], tw));
    }
    // galáxia espiral inclinada, girando atrás da lua
    let (cx, cy, rr, (sn, cs)) = (w / 2.0, h * 0.28, w.min(h * 1.6) * 0.46, (-0.28f32).sin_cos());
    glow(b, cx, cy, rr * 0.9, rr * 0.4, 0x6A4FB040);
    for i in 0..300 {
        let d = rnd(i, 5).sqrt();
        let ang = (i % 2) as f32 * TAU / 2.0 + d * 4.6 + (rnd(i, 6) - 0.5) * 0.8 + t * 0.05;
        let (x, y) = (ang.cos() * d * rr, ang.sin() * d * rr * 0.34);
        let c = if d < 0.35 { 0xFFE8D0D0 } else if i % 5 == 0 { 0xFF8FC8B0 } else { 0x9DB4FFA0 };
        dot(b, cx + x * cs - y * sn, cy + x * sn + y * cs, s * (0.8 + rnd(i, 7) * 1.1), a(c, 1.5 - d * 0.6));
    }
    let k = (t / 4.0).fract() * 4.0;   // estrela cadente a cada 4 s
    if k < 0.8 {
        let n = (t / 4.0) as u32;
        let (x, y, l) = (w * (0.3 + rnd(n, 8) * 0.7) - k * w * 0.35, h * rnd(n, 9) * 0.4 + k * h * 0.25, 46.0 * s);
        poly(b, [(x, y, 0xFFFFFFE0), (x + l, y - l * 0.45, 0xFFFFFF00), (x + l, y - l * 0.45 + s, 0xFFFFFF00), (x, y + s, 0xFFFFFFE0)]);
    }
}

type V = [f32; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, k: f32) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn dt(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: V) -> V { mul(a, 1.0 / dt(a, a).sqrt().max(1e-6)) }
/// Gira `p` em torno do eixo unitário `k` (Rodrigues).
fn rot(p: V, k: V, ang: f32) -> V { let (s, c) = ang.sin_cos(); add(add(mul(p, c), mul(cross(k, p), s)), mul(k, dt(k, p) * (1.0 - c))) }
fn dir(i: u32, k: u32) -> V { let (z, a) = (rnd(i, k) * 2.0 - 1.0, rnd(i, k + 1) * TAU); let r = (1.0 - z * z).sqrt(); [a.cos() * r, a.sin() * r, z] }
fn rgba(c: V, al: f32) -> u32 { let q = |v: f32| v.clamp(0.0, 255.0) as u32; q(c[0]) << 24 | q(c[1]) << 16 | q(c[2]) << 8 | q(al * 255.0) }
fn mix(a: V, b: V, k: f32) -> V { add(a, mul(sub(b, a), k.clamp(0.0, 1.0))) }
/// Ruído de valor 3D suave, 0..1.
fn noise(p: V) -> f32 {
    let i = p.map(|v| v.floor());
    let f: V = std::array::from_fn(|k| { let t = p[k] - i[k]; t * t * (3.0 - 2.0 * t) });
    let h = |x: f32, y: f32, z: f32| rnd(((i[0] + x) as i32 as u32).wrapping_add(((i[1] + y) as i32 as u32).wrapping_mul(157)), (i[2] + z) as i32 as u32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(l(h(0.0, 0.0, 0.0), h(1.0, 0.0, 0.0), f[0]), l(h(0.0, 1.0, 0.0), h(1.0, 1.0, 0.0), f[0]), f[1]), l(l(h(0.0, 0.0, 1.0), h(1.0, 0.0, 1.0), f[0]), l(h(0.0, 1.0, 1.0), h(1.0, 1.0, 1.0), f[0]), f[1]), f[2])
}

const CHUNKS: usize = 18;
struct Face { v: [usize; 3], chunk: usize, /// aresta i (v[i]→v[i+1]) faz fronteira com outro pedaço
    rim: [bool; 3] }
struct Mesh { pos: Vec<V>, nor: Vec<V>, alb: Vec<f32>, edge: Vec<bool>, faces: Vec<Face>, center: [V; CHUNKS] }
/// Icosfera com relevo, crateras e partida em pedaços irregulares; montada uma vez.
fn build(level: u32) -> Mesh {
    let g = 1.618_034;
    let mut p: Vec<V> = [[-1.0, g, 0.0], [1.0, g, 0.0], [-1.0, -g, 0.0], [1.0, -g, 0.0], [0.0, -1.0, g], [0.0, 1.0, g], [0.0, -1.0, -g], [0.0, 1.0, -g], [g, 0.0, -1.0], [g, 0.0, 1.0], [-g, 0.0, -1.0], [-g, 0.0, 1.0]].map(norm).to_vec();
    let mut f: Vec<[usize; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    for _ in 0..level {
        let mut seen = std::collections::HashMap::new();
        let mut mid = |a: usize, b: usize, p: &mut Vec<V>| *seen.entry((a.min(b), a.max(b))).or_insert_with(|| { p.push(norm(add(p[a], p[b]))); p.len() - 1 });
        f = f.iter().flat_map(|&[a, b, c]| { let (x, y, z) = (mid(a, b, &mut p), mid(b, c, &mut p), mid(c, a, &mut p)); [[a, x, z], [b, y, x], [c, z, y], [x, y, z]] }).collect();
    }
    let (mut pos, mut alb) = (vec![], vec![]);
    for &d in &p {
        let fbm = noise(mul(d, 2.3)) * 0.55 + noise(mul(d, 5.7)) * 0.3 + noise(mul(d, 13.0)) * 0.15;
        let (mut h, mut a) = ((fbm - 0.5) * 0.09, 0.2 + fbm * 1.1 + (noise(mul(d, 29.0)) - 0.5) * 0.3);
        if noise(add(mul(d, 1.5), [7.0; 3])) > 0.56 { a *= 0.72 }   // "mares" escuros
        for i in 0..38u32 {   // crateras: fundo afundado, borda alta e clara
            let size = 0.07 + rnd(i, 33).powi(3) * 0.36;
            let k = dt(sub(d, dir(i, 31)), sub(d, dir(i, 31))).sqrt() / size;
            if k < 0.8 { h -= size * 0.11 * (1.0 - (k / 0.8).powi(2)); a *= 0.86 } else if k < 1.15 { let e = 1.0 - (k - 0.97).abs() / 0.18; h += size * 0.07 * e; a += 0.16 * e }
        }
        pos.push(mul(d, 1.0 + h)); alb.push(a.clamp(0.25, 1.15));
    }
    let seeds: [V; CHUNKS] = std::array::from_fn(|i| dir(i as u32, 51));
    let chunk = |d: V| { let w = add(d, [noise(mul(d, 3.5)) - 0.5, noise(add(mul(d, 3.5), [9.0; 3])) - 0.5, noise(add(mul(d, 3.5), [19.0; 3])) - 0.5]); (0..CHUNKS).max_by(|&a, &b| dt(w, seeds[a]).total_cmp(&dt(w, seeds[b]))).unwrap_or(0) };
    let mut nor = vec![[0.0; 3]; pos.len()];
    let ids: Vec<usize> = f.iter().map(|&[a, b, c]| {
        let n = cross(sub(pos[b], pos[a]), sub(pos[c], pos[a]));
        for v in [a, b, c] { nor[v] = add(nor[v], n) }
        chunk(norm(add(add(p[a], p[b]), p[c])))
    }).collect();
    let mut owner = std::collections::HashMap::new();
    for (i, v) in f.iter().enumerate() { for k in 0..3 { owner.insert((v[k], v[(k + 1) % 3]), ids[i]); } }
    let mut edge = vec![false; pos.len()];
    let mut center = [[0.0; 3]; CHUNKS];
    let faces = f.iter().zip(&ids).map(|(&v, &c)| {
        center[c] = add(center[c], p[v[0]]);
        let rim = std::array::from_fn(|k| owner.get(&(v[(k + 1) % 3], v[k])).is_some_and(|&o| o != c));
        for k in 0..3 { if rim[k] { edge[v[k]] = true; edge[v[(k + 1) % 3]] = true } }
        Face { v, chunk: c, rim }
    }).collect();
    Mesh { nor: nor.into_iter().map(norm).collect(), pos, alb, edge, faces, center: center.map(norm) }
}
fn mesh(big: bool) -> &'static Mesh { static M: [OnceLock<Mesh>; 2] = [OnceLock::new(), OnceLock::new()]; M[big as usize].get_or_init(|| build(if big { 4 } else { 2 })) }

/// Câmera: (x, y) da lua em unidades de raio, z para o observador, a 5 raios.
fn project(p: V, cx: f32, cy: f32, r: f32) -> Option<(f32, f32, f32)> {
    let k = 5.0 / (5.0 - p[2]);
    (p[2] < 4.2).then(|| (cx + p[0] * r * k, cy - p[1] * r * k, k))
}
fn tri(b: &mut Batch, p: [(f32, f32, u32); 3]) {
    let n = b.vertices.len() as u32;
    for (x, y, rgba) in p { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([n, n + 1, n + 2]);
}
const IMPACT: V = [-0.35, 0.3, 0.89];
/// Lua de raio `r` px em (cx, cy). `open`: 0 = inteira, 1 = estilhaçada; `crack`: avanço/brilho das trincas.
pub fn moon(b: &mut Batch, cx: f32, cy: f32, r: f32, open: f32, crack: f32, dim: f32, t: f32) {
    let m = mesh(r > 30.0);
    if open < 0.05 { glow(b, cx, cy, r * 1.9, r * 1.9, a(0xAFC0FF50, dim)) }
    let (sun, yaw, tilt) = (norm([-0.75, 0.45, 0.5]), t * 0.11, norm([1.0, 0.0, 0.25]));
    let turn = |p: V| rot(rot(p, [0.0, 1.0, 0.0], yaw), tilt, 0.22);
    // movimento de cada pedaço: para fora, girando em torno do próprio centro
    let motion: [(V, V, V, f32); CHUNKS] = std::array::from_fn(|i| {
        let c = m.center[i];
        let away = open * (0.35 + rnd(i as u32, 61) * 0.9);
        let spin = open * (rnd(i as u32, 62) - 0.5) * 2.6 + open * (t * 0.35 + i as f32).sin() * 0.12;
        (mul(c, 0.82), mul(c, away), dir(i as u32, 63), spin)
    });
    let impact = norm(IMPACT);
    let lit = |v: usize, n: V, q: V| -> u32 {
        let d = dt(n, sun);
        let day = (d * 0.85 + 0.15).max(0.0);
        let rim = (1.0 - n[2].max(0.0)).powi(3);
        let mut c = add(mul([215.0, 210.0, 202.0], m.alb[v] * (0.09 + day)), [30.0 * rim, 45.0 * rim, 90.0 * rim]);
        if open > 0.0 { let k = open * (1.0 - open * 0.75) * (-dt(n, norm(q))).max(0.15); c = add(c, mul([255.0, 130.0, 40.0], k)) }
        if m.edge[v] && crack > 0.0 {   // trinca: avança a partir do ponto de impacto
            let dist = (1.0 - dt(m.pos[v], impact)) * 0.5;
            let k = ((crack * 1.35 - dist) * 5.0).clamp(0.0, 1.0) * (0.4 + 0.6 * crack);
            c = mix(c, mix([255.0, 90.0, 20.0], [255.0, 235.0, 180.0], crack * 1.4 - dist), k);
        }
        rgba(mul(c, dim), 1.0)
    };
    let mut out: Vec<(f32, [(f32, f32, u32); 3])> = Vec::with_capacity(m.faces.len() * 2);
    for face in &m.faces {
        let (pivot, away, axis, spin) = motion[face.chunk];
        let place = |p: V| turn(add(add(rot(sub(p, pivot), axis, spin), pivot), away));
        let w = face.v.map(|v| place(m.pos[v]));
        let mut push = |q: [V; 3], c: [u32; 3]| {
            let s = q.map(|p| project(p, cx, cy, r));
            let (Some(x), Some(y), Some(z)) = (s[0], s[1], s[2]) else { return };
            out.push(((q[0][2] + q[1][2] + q[2][2]) / 3.0, [(x.0, x.1, c[0]), (y.0, y.1, c[1]), (z.0, z.1, c[2])]));
        };
        if dt(cross(sub(w[1], w[0]), sub(w[2], w[0])), sub([0.0, 0.0, 5.0], w[0])) > 0.0 {
            push(w, std::array::from_fn(|k| { let v = face.v[k]; lit(v, turn(rot(m.nor[v], axis, spin)), w[k]) }));
        } else if open > 0.01 {   // avesso da casca: pedaço maciço, rocha escura ainda quente
            push(w, face.v.map(|v| rgba(mul(mix([38.0, 32.0, 34.0], [150.0, 62.0, 28.0], (1.0 - open * 0.6) * (m.alb[v] - 0.3)), dim), 1.0)));
        }
        if open > 0.01 {   // paredes da fratura: rocha em brasa por dentro, esfriando
            for k in 0..3 {
                if !face.rim[k] { continue }
                let (i, j) = (face.v[k], face.v[(k + 1) % 3]);
                let (p, q, ip, iq) = (w[k], w[(k + 1) % 3], place(mul(m.pos[i], 0.38)), place(mul(m.pos[j], 0.38)));
                let heat = (1.0 - open * 0.55) * (0.85 + 0.15 * (t * 6.0 + i as f32).sin());
                let hot = rgba(mul(mix([120.0, 45.0, 25.0], [255.0, 190.0, 80.0], heat), dim), 1.0);
                let out_c = rgba(mul(mix([62.0, 55.0, 54.0], [125.0, 58.0, 34.0], heat), dim), 1.0);
                push([p, q, iq], [out_c, out_c, hot]);
                push([p, iq, ip], [out_c, hot, hot]);
            }
        }
    }
    out.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (_, p) in out { tri(b, p) }
}
/// Poeira e pedrinhas em órbita.
fn dust(b: &mut Batch, cx: f32, cy: f32, r: f32, dim: f32, t: f32, front: bool) {
    for i in 0..90u32 {
        let ang = i as f32 / 90.0 * TAU + t * (0.1 + rnd(i, 94) * 0.08) + rnd(i, 92);
        let d = 1.55 + rnd(i, 95) * 0.6;
        let p = rot([ang.cos() * d, (rnd(i, 96) - 0.5) * 0.12, ang.sin() * d], norm([1.0, 0.0, 0.35]), 0.32);
        if (p[2] > 0.0) != front { continue }
        let Some((x, y, k)) = project(p, cx, cy, r) else { continue };
        dot(b, x, y, r * k * (0.012 + rnd(i, 97).powi(4) * 0.05), rgba(mul([190.0, 185.0, 180.0], dim * (0.55 + 0.3 * p[2])), 0.95));
    }
}
/// Onde fica a lua: (cx, cy, raio). `main` = menu inicial (grande, no alto).
fn place(w: f32, h: f32, s: f32, main: bool) -> (f32, f32, f32) {
    let oy = (h - 240.0 * s) / 2.0;
    if main { (w / 2.0, oy + 52.0 * s, 40.0 * s) } else { (w - 40.0 * s, 36.0 * s, 19.0 * s) }
}
/// Fundo dos menus.
pub fn background(b: &mut Batch, w: f32, h: f32, s: f32, t: f32, main: bool) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, main);
    let (y, dim) = (y + (t * 0.7).sin() * 2.0 * s, if main { 1.0 } else { 0.65 });
    dust(b, x, y, r, dim, t, false);
    moon(b, x, y, r, 0.0, 0.16 + 0.05 * (t * 1.8).sin(), dim, t);
    dust(b, x, y, r, dim, t, true);
}
/// Fundo com a lua já estilhaçada (tela de carregamento).
pub fn broken(b: &mut Batch, w: f32, h: f32, s: f32, t: f32) {
    galaxy(b, w, h, s, t);
    let (x, y, r) = place(w, h, s, true);
    moon(b, x, y, r * 0.85, 0.8, 0.6, 1.0, t);
}
/// Bolas de fogo que esfriam em fumaça, em 3D (`q` = segundos após o estouro).
fn fire(b: &mut Batch, cx: f32, cy: f32, r: f32, q: f32) {
    for i in 0..46u32 {
        let age = q - rnd(i, 70) * 0.25;
        if age <= 0.0 { continue }
        let p = mul(dir(i, 71), (0.25 + rnd(i, 73) * 1.3) * (1.0 - (-age * 3.0).exp()));
        let Some((x, y, k)) = project(p, cx, cy, r) else { continue };
        let size = r * k * (0.22 + rnd(i, 74) * 0.35) * (0.5 + age.min(1.6));
        let heat = 1.0 - age * (0.8 + rnd(i, 75) * 0.5);
        let c = if heat > 0.55 { mix([255.0, 150.0, 40.0], [255.0, 245.0, 215.0], (heat - 0.55) * 2.2) } else if heat > 0.0 { mix([80.0, 30.0, 28.0], [255.0, 150.0, 40.0], heat * 1.8) } else { [42.0, 30.0, 40.0] };
        glow(b, x, y, size, size, rgba(c, (1.0 - age / 2.2) * if heat > 0.0 { 0.8 } else { 0.55 }));
    }
}
/// Faíscas e estilhaços incandescentes com rastro.
fn sparks(b: &mut Batch, cx: f32, cy: f32, r: f32, q: f32) {
    for i in 0..320u32 {
        let (d, sp, drag) = (dir(i, 81), 2.0 + rnd(i, 83).powi(2) * 7.0, 1.1 + rnd(i, 84));
        let at = |q: f32| project(mul(d, sp * (1.0 - (-q.max(0.0) * drag).exp()) / drag), cx, cy, r);
        let life = 1.0 - q / (0.8 + rnd(i, 85) * 2.0);
        if life <= 0.0 { continue }
        let (Some(h), Some(tail)) = (at(q), at(q - 0.07)) else { continue };
        let (dx, dy) = (h.0 - tail.0, h.1 - tail.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let wd = r * h.2 * (0.008 + rnd(i, 86) * 0.016);
        let (nx, ny) = (-dy / l * wd, dx / l * wd);
        let c = mix([255.0, 80.0, 20.0], [255.0, 240.0, 200.0], life * 1.4 - 0.3);
        poly(b, [(h.0 + nx, h.1 + ny, rgba(c, life)), (h.0 - nx, h.1 - ny, rgba(c, life)), (tail.0, tail.1, rgba(c, 0.0)), (tail.0, tail.1, rgba(c, 0.0))]);
    }
}
/// Onda de choque: anel 3D inclinado, borda forte e rastro suave.
fn shockwave(b: &mut Batch, cx: f32, cy: f32, r: f32, q: f32) {
    let k = (q / 1.3).min(1.0);
    if k >= 1.0 { return }
    let d = 0.8 + (1.0 - (1.0 - k).powi(3)) * 6.5;
    let at = |i: u32, d: f32| { let (s, c) = (i as f32 / 96.0 * TAU).sin_cos(); project(rot([c * d, 0.0, s * d], norm([1.0, 0.0, -0.3]), 0.34), cx, cy, r) };
    for i in 0..96 {
        let (Some(a0), Some(a1), Some(b1), Some(b0)) = (at(i, d), at(i + 1, d), at(i + 1, d * 0.8), at(i, d * 0.8)) else { continue };
        let (hot, cold) = (rgba([255.0, 225.0, 190.0], (1.0 - k) * 0.85), rgba([120.0, 150.0, 255.0], 0.0));
        poly(b, [(a0.0, a0.1, hot), (a1.0, a1.1, hot), (b1.0, b1.1, cold), (b0.0, b0.1, cold)]);
    }
}
/// Quadro da quebra; `k` = segundos desde o clique (0..BREAK).
pub fn breaking(w: u32, h: u32, t: f32, k: f32) -> Batch {
    let mut b = batch();
    let (fw, fh, s) = (w as f32, h as f32, rc_core::settings::gui_scale(h));
    galaxy(&mut b, fw, fh, s, t);
    let (x, y, r) = place(fw, fh, s, true);
    let charge = (k / 1.6).min(1.0);                        // 0–1,6 s: trincas se espalham e a lua treme
    let near = 1.0 - (1.0 - (k / 1.7).min(1.0)).powi(3);    // câmera se aproxima
    let hold = ((k - 1.6) / (BLAST - 1.6)).clamp(0.0, 1.0); // 1,6–1,85 s: silêncio, a lua se contrai
    let q = (k - BLAST).max(0.0);
    let boom = k >= BLAST;
    let y = y + (fh * 0.47 - y) * near;
    let r = r * (1.0 + 0.35 * near) * (1.0 - 0.1 * hold * if boom { 0.0 } else { 1.0 });
    let shake = if boom { 9.0 * s * (-q * 3.5).exp() } else { charge * charge * 2.2 * s * (1.0 - hold) };
    let (x, y) = (x + (k * 71.0).sin() * shake, y + (k * 97.0).cos() * shake);
    quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, 0.45 * charge * (1.0 - q)));   // o céu escurece antes
    if !boom {
        glow(&mut b, x, y, r * 2.4, r * 2.4, a(0xFF7A2870, charge * charge));
        moon(&mut b, x, y, r, 0.0, charge, 1.0 + hold * 0.25, t);
        for i in 0..70u32 {   // poeira sugada para o centro
            let f = (rnd(i, 98) - k * 1.1).rem_euclid(1.0);
            let d = dir(i, 99);
            dot(&mut b, x + d[0] * r * (1.1 + f * 2.5), y + d[1] * r * (1.1 + f * 2.5), s, a(0xFFC890FF, charge * (1.0 - f)));
        }
    } else {
        let open = 1.0 - (-q * 1.7).exp();   // estouro rápido, depois câmera lenta
        glow(&mut b, x, y, r * (2.0 + q * 2.0), r * (2.0 + q * 2.0), a(0xFF8030B0, 1.0 - q / 2.0));
        shockwave(&mut b, x, y, r, q);
        fire(&mut b, x, y, r, q);
        moon(&mut b, x, y, r, open * 1.25, 1.0 - q * 0.3, 1.0, t);
        sparks(&mut b, x, y, r, q);
        glow(&mut b, x, y, fw * 0.6, r * 0.09, a(0xFFF0E0E0, 1.0 - q * 1.5));   // risco de lente
        quad(&mut b, 0.0, 0.0, fw, fh, a(0xFFF6E8FF, 1.0 - q / 0.3));             // clarão
    }
    quad(&mut b, 0.0, 0.0, fw, fh, a(0x000000FF, (k - (BREAK - 0.5)) / 0.5));
    b
}
