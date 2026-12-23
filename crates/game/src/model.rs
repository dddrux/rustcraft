//! Geometria de caixas + corpo do jogador (3ª pessoa, tecla F5).
//! Proporções do ModelBiped/Steve do vanilla: cabeça 8³, tronco 8×12×4, braços e pernas 4×12×4 px, escala 0.9375 (1.875 bloco de altura).
//! Sem PNG de skin (não há decodificador ainda): as cores são as do Steve, pintadas por face (rosto 8×8 em pixels).
use crate::{anim::{wrap, Snap}, hand::{ap, block_item, mul, rot as grot, sc, tr, ID}, mesh::shade, player::Player};
use rc_world::Blocks;
use rc_gfx::{Batch, Pipeline, Vertex};
use std::f32::consts::PI;

pub type V3 = [f32; 3];
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

/// Quad com a frente voltada para `out` (a ordem dos índices é escolhida pela geometria, não pela ordem dos pontos).
pub fn quad(b: &mut Batch, p: [V3; 4], uv: [[u16; 2]; 4], tile: u16, col: u32, out: V3) {
    let q = b.vertices.len() as u32;
    for i in 0..4 { b.vertices.push(Vertex { pos: p[i], uv: uv[i], rgba: col, tile }) }
    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    b.indices.extend(if dot(n, out) >= 0.0 { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
}

/// Caixa [min,max] levada por `tf` ao destino. `face(i, normal)` devolve (rgba, tile) ou None p/ pular a face.
/// i: 0 -x, 1 +x, 2 -y, 3 +y, 4 -z, 5 +z (no espaço da caixa). UV no mesmo esquema do mesher (256 = 1 bloco).
pub fn cuboid(b: &mut Batch, min: V3, max: V3, tf: &dyn Fn(V3) -> V3, face: &dyn Fn(usize, V3) -> Option<(u32, u16)>) {
    let c = tf([0, 1, 2].map(|i| (min[i] + max[i]) * 0.5));
    for a in 0..3usize { for s in [-1i32, 1] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let (mut pts, mut uvs) = ([[0.0; 3]; 4], [[0u16; 2]; 4]);
        for (k, (du, dv)) in [(0u16, 0u16), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            let mut p = [0.0; 3];
            p[a] = if s > 0 { max[a] } else { min[a] };
            p[u] = if du == 1 { max[u] } else { min[u] };
            p[v] = if dv == 1 { max[v] } else { min[v] };
            pts[k] = tf(p);
            let (tx, ty) = match a { 0 => (if s > 0 { 1 - dv } else { dv }, 1 - du), 1 => (dv, du), _ => (if s > 0 { du } else { 1 - du }, 1 - dv) };
            uvs[k] = [tx * 256, ty * 256];
        }
        let fc = [0, 1, 2].map(|i| pts.iter().map(|p| p[i]).sum::<f32>() / 4.0);
        let out = sub(fc, c);
        if let Some((col, tile)) = face(a * 2 + (s > 0) as usize, out) { quad(b, pts, uvs, tile, col, out) }
    } }
}

const SKIN: u32 = 0xC99672FF; const SKIN2: u32 = 0xB58160FF; const HAIR: u32 = 0x3B2715FF; const HAIR2: u32 = 0x513820FF;
const SHIRT: u32 = 0x18A8A8FF; const SHIRT2: u32 = 0x118787FF; const PANTS: u32 = 0x3D47A6FF; const PANTS2: u32 = 0x303880FF;
const SHOE: u32 = 0x6E6E74FF; const SOLE: u32 = 0x3A3A40FF; const BELT: u32 = 0x4A3420FF;
/// Rosto 8×8 (H/h cabelo, S/s pele, W olho, E íris, B barba, M boca).
const FACE: [&str; 8] = ["HHhHHHhH", "HhHHhHHH", "HhSSSShH", "ShhSShhS", "SWESSEWS", "SSSssSSS", "SSBMMBSS", "SsBBBBsS"];
fn face_col(c: u8) -> u32 { match c { b'H' => HAIR, b'h' => HAIR2, b'W' => 0xFFFFFFFF, b'E' => 0x3F55A8FF, b's' => SKIN2, b'B' => 0x6B432BFF, b'M' => 0x9A584AFF, _ => SKIN } }
fn hair(p: V3) -> u32 { if (p[0].floor() as i32 * 3 + p[1].floor() as i32 + p[2].floor() as i32 * 5).rem_euclid(5) < 2 { HAIR2 } else { HAIR } }

/// Cabeça (y -8..0, frente = face 4).
fn head_px(i: usize, p: V3) -> u32 {
    let row = (p[1] + 8.0) as usize;
    match i {
        4 => face_col(FACE[row.min(7)].as_bytes()[((p[0] + 4.0) as usize).min(7)]),
        2 | 5 => if i == 5 && row == 7 { SKIN2 } else { hair(p) },
        3 => SKIN2,
        _ if row < 3 || (row < 6 && p[2] > 0.0) => hair(p),
        _ if row == 4 && p[2] > -1.0 && p[2] < 0.0 => SKIN2,   // orelha
        _ => SKIN,
    }
}
fn torso_px(i: usize, p: V3) -> u32 {
    let (x, y) = (p[0].abs(), p[1]);
    if i == 4 && y < 2.0 && x < 2.0 - y.floor() { SKIN }   // gola em V
    else if y > 11.0 { BELT } else if y > 10.0 || x > 3.0 || (i == 4 && y < 3.0 && x < 3.0 - y.floor()) { SHIRT2 } else { SHIRT }
}
/// Braço: `y` de 0 (ombro) a 12 (mão).
pub(crate) fn arm_px(y: f32) -> u32 { if y < 3.0 { SHIRT } else if y < 4.0 { SHIRT2 } else if y > 11.0 { SKIN2 } else { SKIN } }
fn leg_px(i: usize, p: V3) -> u32 {
    let y = p[1];
    if y > 11.0 { SOLE } else if y > 9.0 { SHOE } else if i < 2 || (y > 6.0 && y < 7.0) || y < 1.0 { PANTS2 } else { PANTS }
}

/// Caixa pintada pixel a pixel (1 px do modelo), fundindo vizinhos da mesma cor. `col(face, centro)`.
pub(crate) fn paint(b: &mut Batch, min: V3, max: V3, tf: &dyn Fn(V3) -> V3, lit: &dyn Fn(V3) -> f32, col: &dyn Fn(usize, V3) -> u32) {
    let c = tf([0, 1, 2].map(|i| (min[i] + max[i]) * 0.5));
    for a in 0..3usize { for s in 0..2usize {
        let (u, v, i) = ((a + 1) % 3, (a + 2) % 3, a * 2 + s);
        let (nu, nv) = ((max[u] - min[u]).round() as usize, (max[v] - min[v]).round() as usize);
        let pt = |x: f32, y: f32| { let mut p = [0.0; 3]; p[a] = if s == 1 { max[a] } else { min[a] }; p[u] = min[u] + x; p[v] = min[v] + y; p };
        let mid = tf(pt(nu as f32 * 0.5, nv as f32 * 0.5));
        let out = sub(mid, c);
        let k = lit(out);
        for y in 0..nv {
            let at = |x: usize| col(i, pt(x as f32 + 0.5, y as f32 + 0.5));
            let mut x = 0;
            while x < nu {
                let cl = at(x);
                let mut e = x + 1; while e < nu && at(e) == cl { e += 1 }
                let (x0, x1, y0, y1) = (x as f32, e as f32, y as f32, y as f32 + 1.0);
                quad(b, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| tf(pt(x, y))), [[0; 2]; 4], 0, shade(cl, k), out);
                x = e;
            }
        }
    } }
}

/// Brilho por orientação da face no mundo (mesmos níveis do atlas: topo 1, leste/oeste .8, norte/sul .65, base .5).
fn level(n: V3) -> f32 {
    let a = n.map(f32::abs);
    if a[1] >= a[0] && a[1] >= a[2] { if n[1] > 0.0 { 1.0 } else { 0.5 } } else if a[0] >= a[2] { 0.8 } else { 0.65 }
}

fn rot3(p: V3, r: V3) -> V3 {   // ordem do ModelRenderer: X, depois Y, depois Z
    let (c, s) = (r[0].cos(), r[0].sin()); let p = [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c];
    let (c, s) = (r[1].cos(), r[1].sin()); let p = [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c];
    let (c, s) = (r[2].cos(), r[2].sin()); [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}

struct Ctx { feet: V3, sy: f32, cy: f32, drop: f32 }
/// Ponto do modelo (px; y para baixo, frente = -z) -> mundo. Equivale ao scale(-1,-1,1) + rotação de yaw do RenderLivingBase.
fn world(c: &Ctx, pivot: V3, rot: V3, q: V3) -> V3 {
    const S: f32 = 0.0625 * 0.9375;
    let m = rot3(q, rot);
    let (x, y, z) = ((pivot[0] + m[0]) * S, (24.0 - pivot[1] - m[1]) * S - c.drop, -(pivot[2] + m[2]) * S);
    [c.feet[0] + x * c.cy - z * c.sy, c.feet[1] + y, c.feet[2] + x * c.sy + z * c.cy]
}

/// Dobra a metade de baixo de um membro (cotovelo/joelho) em torno de y = `joint`.
fn bend(q: V3, joint: f32, a: f32) -> V3 { let r = rot3([q[0], q[1] - joint, q[2]], [a, 0.0, 0.0]); [r[0], r[1] + joint, r[2]] }

/// Corpo completo na posição interpolada do jogador. `s` = animação interpolada, `sneak` = agachado.
pub fn player(p: &Player, s: &Snap, sneak: bool) -> Batch { body(p, s, sneak, None) }
/// Corpo segurando o bloco `item` na mão direita (LayerHeldItem do vanilla).
pub fn player_with(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Batch { body(p, s, sneak, Some((item, bl))) }

fn body(p: &Player, s: &Snap, sneak: bool, held: Option<(u16, &Blocks)>) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    let c = Ctx { feet: p.cam, sy: s.body.sin(), cy: s.body.cos(), drop: if sneak { 0.125 } else { 0.0 } };
    let (ph, amt, sp) = (s.limb * 0.6662, s.amt, s.swing);
    // nado: deitado quando avança, quase em pé boiando
    let swim = s.swim;
    let lean = swim * (0.25 + 1.15 * (amt * 2.0).min(1.0)) + (1.0 - swim) * s.run * 0.26;
    let run = s.run;
    let head_rx = p.pitch - lean * 0.85;
    // tronco (com torção do golpe e inclinação ao agachar)
    let by = if sp > 0.0 { (sp.sqrt() * 2.0 * PI).sin() * 0.2 } else { 0.0 };
    let brot = [if sneak { 0.5 } else { 0.0 }, by, 0.0];
    paint(&mut b, [-4.0, 0.0, -2.0], [4.0, 12.0, 2.0], &|q| world(&c, [0.0; 3], brot, q), &level, &torso_px);
    // braços
    let (mut rp, mut lp) = ([-5.0, 2.0, 0.0], [5.0, 2.0, 0.0]);
    let (mut ra, mut la) = ([(ph + PI).cos() * amt * (1.0 + 0.5 * run), 0.0, 0.05 * run], [ph.cos() * amt * (1.0 + 0.5 * run), 0.0, -0.05 * run]);
    if sp > 0.0 {
        rp = [-by.cos() * 5.0, 2.0, by.sin() * 5.0]; lp = [by.cos() * 5.0, 2.0, -by.sin() * 5.0];
        ra[1] += by; la[1] += by; la[0] += by;
        let f = 1.0 - (1.0 - sp).powi(4);
        ra[0] -= (f * PI).sin() * 1.2 + (sp * PI).sin() * -(head_rx - 0.7) * 0.75;
        ra[1] += by * 2.0; ra[2] += (sp * PI).sin() * -0.4;
    }
    if sneak { ra[0] += 0.4; la[0] += 0.4 }
    // pulo/queda: braços abrem (mais na queda)
    let fall = ((p.prev[1] - p.pos[1]) * 1.5).clamp(0.0, 0.8);
    let open = s.air * (0.35 + fall);
    ra[2] += open; la[2] -= open; ra[0] -= s.air * 0.25; la[0] -= s.air * 0.25;
    // braçada alternada (crawl)
    if swim > 0.01 && sp == 0.0 {
        let st = s.age * 0.32;
        for (arm, ph, side) in [(&mut ra, 0.0, 1.0), (&mut la, PI, -1.0)] {
            let stroke = [-PI * 0.55 - (st + ph).sin() * 1.5, 0.0, side * (0.25 + (st + ph).cos().max(0.0) * 0.55)];
            for i in 0..3 { arm[i] += (stroke[i] - arm[i]) * swim }
        }
    }
    let (iz, ix) = ((s.age * 0.09).cos() * 0.05 + 0.05, (s.age * 0.067).sin() * 0.05);
    ra[2] += iz; ra[0] += ix; la[2] -= iz; la[0] -= ix;
    // na água: braços remam em círculos
    if s.water > 0.01 && sp == 0.0 {
        let (sn, cs) = (s.age * 0.25).sin_cos();
        for (arm, side) in [(&mut ra, 1.0), (&mut la, -1.0)] { arm[0] += (-0.5 + 0.35 * sn) * s.water; arm[2] += side * (0.5 + 0.35 * cs) * s.water }
    }
    // cotovelos: levemente dobrados andando, ~80° correndo
    let elbow = -(0.2 * amt + 1.2 * run);
    for (piv, rot, x0) in [(rp, ra, -3.0), (lp, la, -1.0)] {
        paint(&mut b, [x0, -2.0, -2.0], [x0 + 4.0, 4.0, 2.0], &|q| world(&c, piv, rot, q), &level, &|_, p| arm_px(p[1] + 2.0));
        paint(&mut b, [x0, 4.0, -2.0], [x0 + 4.0, 10.0, 2.0], &|q| world(&c, piv, rot, bend(q, 4.0, elbow)), &level, &|_, p| arm_px(p[1] + 2.0));
    }
    // pernas: o joelho dobra quando a perna vem para a frente
    let (ly, lz) = if sneak { (9.0, 4.0) } else { (12.0, 0.1) };
    let kick = (s.age * 0.25).sin() * 0.35;
    let walk_l = |v: f32, side: f32| (v * (1.4 + 0.2 * run) * amt) * (1.0 - s.air * 0.7) + kick * side * s.water + s.air * 0.45 * side;
    for (x, ph, side) in [(-1.9, ph, -1.0), (1.9, ph + PI, 1.0)] {
        let (piv, rot) = ([x, ly, lz], [walk_l(ph.cos(), side), 0.0, 0.0]);
        let knee = ph.sin().max(0.0) * (1.0 + 0.9 * run) * amt * (1.0 - s.air) + s.air * 0.5 + s.land * 0.5;
        paint(&mut b, [-2.0, 0.0, -2.0], [2.0, 6.0, 2.0], &|q| world(&c, piv, rot, q), &level, &leg_px);
        paint(&mut b, [-2.0, 6.0, -2.0], [2.0, 12.0, 2.0], &|q| world(&c, piv, rot, bend(q, 6.0, knee)), &level, &leg_px);
    }
    // cabeça: segue yaw/pitch do olhar (relativo ao corpo)
    let (piv, rot) = ([0.0, if sneak { 1.0 } else { 0.0 }, 0.0], [head_rx, wrap(p.yaw - s.body), 0.0]);
    let tf = |q: V3| world(&c, piv, rot, q);
    paint(&mut b, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &tf, &level, &head_px);
    if let Some((item, bl)) = held.filter(|h| h.0 != 0) {
        // LayerHeldItem: gira -90° em X e 180° em Y, vai à mão (1/16, 0.125, -0.625) e aplica o "thirdperson_righthand" do bloco
        // (translação y 2.5/16, rot X 75 e Y 45, escala 0.375); tudo no espaço do braço direito, então segue o balanço/golpe.
        let mut m = ID;
        for t in [grot(-90.0, 0), grot(180.0, 1), tr(1.0 / 16.0, 0.125, -0.625), tr(0.0, 2.5 / 16.0, 0.0), grot(75.0, 0), grot(45.0, 1), sc(0.375), tr(-0.5, -0.5, -0.5)] { m = mul(&m, &t) }
        let piv = if sneak { [rp[0], rp[1] + 3.2, rp[2]] } else { rp };
        let tf = |v: V3| world(&c, piv, ra, ap(&m, v).map(|x| x * 16.0));
        block_item(&mut b, &tf, item, bl, &|_, n| { let l = level(n); if l > 0.99 { 0 } else if l > 0.7 { 1 } else if l > 0.6 { 2 } else { 3 } });
    }
    // corpo inteiro: inclina em torno do quadril, sobe/desce no passo e afunda ao pousar
    let (bob, dip) = ((ph.sin().abs() - 0.5) * 0.06 * (1.0 + 1.2 * run) * amt * (1.0 - swim) * (1.0 - s.air), s.land * 0.12);
    let (ls, lc) = lean.sin_cos();
    let hip = c.feet[1] + 0.75;
    for v in &mut b.vertices {
        let (dx, dy, dz) = (v.pos[0] - c.feet[0], v.pos[1] - hip, v.pos[2] - c.feet[2]);
        let (fwd, side) = (-dx * c.sy + dz * c.cy, dx * c.cy + dz * c.sy);
        let (f2, y2) = (fwd * lc + dy * ls, dy * lc - fwd * ls);
        // as solas ficam no chão: o afundar cresce com a altura
        let h = ((v.pos[1] - c.feet[1]) / 0.75).clamp(0.0, 1.0);
        v.pos = [c.feet[0] - f2 * c.sy + side * c.cy, hip + y2 + (bob - dip) * h, c.feet[2] + f2 * c.cy + side * c.sy];
    }
    b
}
