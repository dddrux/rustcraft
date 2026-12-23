//! Geometria de caixas + corpo do jogador (3ª pessoa, tecla F5).
//! Proporções do ModelBiped/Steve do vanilla: cabeça 8³, tronco 8×12×4, braços e pernas 4×12×4 px, escala 0.9375 (1.875 bloco de altura).
//! Sem PNG de skin (não há decodificador ainda): as cores são as do Steve, pintadas por face (rosto 8×8 em pixels).
use rc_world::block::{CHICKEN_EGG, ITEM0};
use crate::{anim::{wrap, Snap}, hand::{ap, block_item, is_flat, mul, rot as grot, sc, tr, ID}, mesh::shade, player::Player};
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

// 2ª camada da skin (cor 0 = transparente): chapéu de cabelo, gola e barra da camisa, punho da manga.
fn hat_px(i: usize, p: V3) -> u32 {
    let row = (p[1] + 8.0) as usize;
    let on = match i { 2 => true, 3 => false, 4 => row == 0 || (row == 1 && p[0].abs() > 2.0), 5 => row < 6, _ => row < 2 || (row < 5 && p[2] > 1.0) };
    if on { hair(p) } else { 0 }
}
fn jacket_px(i: usize, p: V3) -> u32 { if i != 2 && i != 3 && (p[1] > 11.0 || (p[1] < 1.0 && p[0].abs() > 2.0)) { if p[1] > 11.0 { BELT } else { SHIRT2 } } else { 0 } }
/// Escala `q` em torno de `c`: a camada de cima fica um pouco para fora, na mesma grade de pixels.
fn grow(q: V3, c: V3, k: V3) -> V3 { std::array::from_fn(|i| c[i] + (q[i] - c[i]) * k[i]) }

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
                if cl != 0 { quad(b, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| tf(pt(x, y))), [[0; 2]; 4], 0, shade(cl, k), out) }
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
pub fn player(p: &Player, s: &Snap, sneak: bool) -> Batch { body(p, s, sneak, None, false).0 }
/// Corpo segurando o bloco `item` na mão direita (LayerHeldItem do vanilla).
pub fn player_with(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Batch { body(p, s, sneak, Some((item, bl)), false).0 }
/// Corpo visto pelos próprios olhos: exatamente o da 3ª pessoa (mesma pose e proporções), só sem a cabeça.
/// Nada é deformado; o corpo inteiro apenas desliza para ficar debaixo da câmera.
pub fn first_person(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Batch {
    const RECUO: f32 = 0.22;   // sem isso o tronco tampa as pernas ao olhar para baixo
    let (mut b, head) = body(p, s, sneak, Some((item, bl)), true);
    let cam = head_sway(p, s, sneak);   // o que a câmera já andou junto com a cabeça
    let (sy, cy) = (s.body.sin(), s.body.cos());
    let (dx, dz) = (cam[0] - head[0] + sy * RECUO, cam[2] - head[2] - cy * RECUO);
    let dy = -head[1] * s.fly;   // voando inclinado a cabeça desce: sobe o corpo junto para ele não ficar solto lá embaixo
    for v in &mut b.vertices { v.pos[0] += dx; v.pos[1] += dy; v.pos[2] += dz }
    b
}

/// Quanto a cabeça do corpo se deslocou do olho "em pé" ao correr (inclinação, passada, ginga): a câmera em 1ª pessoa soma isto.
pub fn head_sway(p: &Player, s: &Snap, sneak: bool) -> V3 {
    let k = s.run * (1.0 - s.fly) * (1.0 - s.swim);
    if k < 0.001 || p.pose != 0 { return [0.0; 3] }
    let mut o = body(p, s, sneak, None, true).1.map(|v| v * k);
    let h = o[0].hypot(o[2]);
    if h > 0.22 { o[0] *= 0.22 / h; o[2] *= 0.22 / h }   // não atravessa a parede à frente
    o
}

fn body(p: &Player, s: &Snap, sneak: bool, held: Option<(u16, &Blocks)>, headless: bool) -> (Batch, V3) {
    let mut b = Batch { faces: [0; 6], hide: 0, pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    // `ck` 0..1: transição suave entre em pé e agachado
    let ck = if sneak != p.sneak { sneak as i32 as f32 } else { p.crouch_k() };
    let mix_c = |a: f32, b: f32| a + (b - a) * ck;
    let c = Ctx { feet: p.cam, sy: s.body.sin(), cy: s.body.cos(), drop: 0.125 * ck };
    // voando não há passada: `amt` é só de andar e `go` é a velocidade de cruzeiro
    let fly = s.fly;
    let (ph, amt, sp) = (s.limb * 0.6662, s.amt * (1.0 - fly), s.swing);
    let go = s.amt * fly;
    // nado: deitado quando avança, quase em pé boiando
    let swim = s.swim;
    let go_w = (s.amt * 2.5).min(1.0);
    let (w_e, k_e) = (s.pw, s.pose);   // emote
    let (tilt_e, low_e) = match k_e { 1 => (-0.12, 0.586), 2 => (1.5, 0.6), 3 | 4 => (-PI / 2.0, 0.61), _ => (0.0, 0.0) };
    let crawl_a = (s.amt * 5.0).min(1.0);
    let cph = s.limb * 1.3;
    let lean = (swim * (0.2 + 1.2 * go_w) + (1.0 - swim) * (s.run * 0.26 * (1.0 - fly) + amt * (0.05 - 0.14 * s.back)) + go * 1.2 + (1.0 - swim) * (1.0 - fly) * (1.0 - s.air) * (s.acc * 0.16 * (1.0 - 2.0 * s.back) + (2.0 * ph).sin().max(0.0) * amt * (0.012 + 0.033 * s.run)) - (s.vy * 0.9).clamp(-0.35, 0.35) * fly) * (1.0 - w_e) + tilt_e * w_e;
    let run = s.run;
    let head_rx = p.pitch - lean * 0.85;
    // parado: respiração (~4 s por ciclo, inspira mais rápido do que solta) e peso trocando de um lado para o outro
    let calm = (1.0 - s.amt * 4.0).max(0.0) * (1.0 - fly) * (1.0 - s.air) * (1.0 - s.water) * (1.0 - swim);
    let w = s.age * 0.078;
    let breath = ((w + 0.35 * w.sin()).sin() * 0.5 + 0.5) * calm;
    let shift = (s.age * 0.021).sin() * calm;
    // tronco (com torção do golpe e inclinação ao agachar)
    let by = if sp > 0.0 { (sp.sqrt() * 2.0 * PI).sin() * 0.2 } else { 0.0 };
    // marcha: ombros giram contra o quadril (pé direito à frente = ombro esquerdo à frente)
    let leap = s.air * run;   // salto correndo: pose própria no lugar da passada
    let rising = (s.vy * 3.0 + 0.5).clamp(0.0, 1.0);
    let gait = amt * (1.0 - s.air) * (1.0 - swim) * (1.0 - w_e);
    let twist = -ph.cos() * (0.11 + 0.07 * run) * gait;
    // pouso: o tronco dobra para a frente e o quadril vai para trás
    let bend_t = s.land * 0.55 * (1.0 - ck);
    let brot = [mix_c(bend_t, 0.5), by + twist, 0.0];
    // o peito enche: cresce para a frente, para os lados e sobe, com a cintura parada
    let chest = |q: V3| { let k = (1.0 - q[1] / 12.0) * breath; world(&c, [0.0; 3], brot, [q[0] * (1.0 + 0.05 * k), q[1] - 0.35 * k, q[2] * (1.0 + if q[2] < 0.0 { 0.22 } else { 0.08 } * k)]) };
    paint(&mut b, [-4.0, 0.0, -2.0], [4.0, 12.0, 2.0], &chest, &level, &torso_px);
    paint(&mut b, [-4.0, 0.0, -2.0], [4.0, 12.0, 2.0], &|q| chest(grow(q, [0.0, 6.0, 0.0], [1.06, 1.01, 1.12])), &level, &jacket_px);
    let roll = s.bank * (0.1 + 0.07 * s.run + 0.3 * go) * (1.0 - swim) + (s.age * 0.34).cos() * 0.2 * swim * go_w;
    // braços
    let (st, ct) = twist.sin_cos();
    let (mut rp, mut lp) = ([-5.0 * ct, 2.0, 5.0 * st], [5.0 * ct, 2.0, -5.0 * st]);
    let dir = 1.0 - 2.0 * s.back;
    let (lag, fwd) = ((0.22 + 0.1 * run) * dir, amt * (0.08 + 0.1 * run) * (1.0 - s.air));
    let (mut ra, mut la) = ([(ph - lag + PI).cos() * amt * (1.0 + 0.5 * run) - fwd, 0.0, 0.05 * run], [(ph - lag).cos() * amt * (1.0 + 0.5 * run) - fwd, 0.0, -0.05 * run]);
    if sp > 0.0 {
        rp = [-by.cos() * 5.0, 2.0, by.sin() * 5.0]; lp = [by.cos() * 5.0, 2.0, -by.sin() * 5.0];
        ra[1] += by; la[1] += by; la[0] += by;
        let f = 1.0 - (1.0 - sp).powi(4);
        ra[0] -= (f * PI).sin() * 1.2 + (sp * PI).sin() * -(head_rx - 0.7) * 0.75;
        ra[1] += by * 2.0; ra[2] += (sp * PI).sin() * -0.4;
    }
    for arm in [&mut ra, &mut la] { arm[0] *= 1.0 - 0.45 * s.back * (1.0 - swim) * if sp > 0.0 { 0.0 } else { 1.0 } }   // de costas os braços balançam menos
    ra[0] += 0.4 * ck; la[0] += 0.4 * ck;
    // o braço de fora abre para equilibrar
    ra[2] += (-s.bank).max(0.0) * 0.3; la[2] -= s.bank.max(0.0) * 0.3;
    // ombros sobem e os braços se afastam um pouco ao inspirar
    rp[1] -= 0.35 * breath; lp[1] -= 0.35 * breath; rp[0] -= 0.15 * breath; lp[0] += 0.15 * breath;
    ra[2] += 0.04 * breath; la[2] -= 0.04 * breath;
    // pulo: braços sobem à frente; queda longa: braços para o alto girando para se equilibrar
    let rise = (s.vy * 3.0).clamp(0.0, 1.0) * s.air;
    let fall = ((-s.vy - 0.3) * 1.8).clamp(0.0, 1.0) * s.air;
    let open = s.air * 0.35 * (1.0 - 0.6 * run) + fall * 1.5;
    ra[2] += open; la[2] -= open;
    for (arm, o) in [(&mut ra, 0.0), (&mut la, PI * 0.8)] {
        let (sn, cs) = (s.age * 0.75 + o).sin_cos();
        arm[0] += (-s.air * 0.25 - rise * 0.8) * (1.0 - 0.7 * run) + sn * 0.7 * fall; arm[2] += cs * 0.3 * fall * if o == 0.0 { 1.0 } else { -1.0 };
    }
    let k = -ph.cos();   // +1: a perna do lado -1 vai à frente
    for (arm, k) in [(&mut ra, k), (&mut la, -k)] { arm[0] += (-0.1 + 0.8 * k - arm[0]) * leap * (1.0 - swim) * if sp > 0.0 { 0.0 } else { 1.0 } }
    // nado: `go_w` 0 = boiando em pé (mãos varrendo a água), 1 = crawl
    if swim > 0.01 && sp == 0.0 {
        for (arm, o, side) in [(&mut ra, 0.0, 1.0f32), (&mut la, PI, -1.0)] {
            let a = s.age * 0.34 + o;   // volta completa: puxa por baixo d'água e recupera por cima
            let (sn, cs) = (s.age * 0.2 + o * 0.15).sin_cos();
            let tread = [-0.75 + 0.3 * sn, side * 0.35 * cs, side * (0.85 + 0.25 * cs)];
            let crawl = [a, 0.0, side * (0.12 + 0.3 * a.sin().max(0.0))];
            let target: V3 = std::array::from_fn(|i| tread[i] + wrap(crawl[i] - tread[i]) * go_w);
            for i in 0..3 { arm[i] += wrap(target[i] - arm[i]) * swim }
        }
    }
    let (iz, ix) = ((s.age * 0.09).cos() * 0.05 + 0.05, (s.age * 0.067).sin() * 0.05);
    ra[2] += iz; ra[0] += ix; la[2] -= iz; la[0] -= ix;
    // na água: braços remam em círculos
    if s.water > 0.01 && swim < 0.99 && sp == 0.0 {
        let (sn, cs) = (s.age * 0.25).sin_cos();
        for (arm, side) in [(&mut ra, 1.0), (&mut la, -1.0)] { let w = s.water * (1.0 - swim); arm[0] += (-0.3 + 0.2 * sn) * w; arm[2] += side * (0.3 + 0.2 * cs) * w }
    }
    // pouso: braços vão à frente e abrem para segurar o equilíbrio
    ra[0] -= s.land * 0.7; la[0] -= s.land * 0.7; ra[2] += s.land * 0.45; la[2] -= s.land * 0.45;
    // voo: parado, braços abertos flutuando; em velocidade, vão para trás junto ao corpo
    let float = (s.age * 0.13).sin();
    for (arm, side) in [(&mut ra, 1.0f32), (&mut la, -1.0)] {
        arm[0] += (-0.15 + 0.08 * float) * (fly - go) + 0.12 * go;
        arm[2] += side * ((0.38 + 0.1 * float) * (fly - go) + 0.1 * go);
    }
    for (arm, side) in [(&mut ra, 1.0f32), (&mut la, -1.0)] {
        let t = match k_e {
            1 => [0.45, 0.0, side * 0.22],
            2 => [-3.0 + side * (cph.sin() * 0.45 * crawl_a), 0.0, side * 0.3],
            3 => [0.0, 0.0, side * 0.16],
            4 => [-0.55, 0.0, -side * 0.45],
            _ => *arm,
        };
        for i in 0..3 { arm[i] += (t[i] - arm[i]) * w_e }
    }
    let elbow_e = match k_e { 1 => -0.15, 2 => -0.5, 4 => -1.5, _ => -0.05 };
    // cotovelos: dobram mais quando o braço vai à frente; ~80° correndo
    let elbow = |a: f32| -(0.5 * rise + 0.35 * fall + 0.14 * calm + 0.05 * breath + 0.12 * amt + 1.2 * run + (-a).clamp(0.0, 1.2) * 0.45 * gait);
    for (piv, rot, x0) in [(rp, ra, -3.0), (lp, la, -1.0)] {
        let e0 = elbow(rot[0]); let elbow = e0 + (elbow_e - e0) * w_e;
        paint(&mut b, [x0, -2.0, -2.0], [x0 + 4.0, 4.0, 2.0], &|q| world(&c, piv, rot, q), &level, &|_, p| arm_px(p[1] + 2.0));
        paint(&mut b, [x0, -2.0, -2.0], [x0 + 4.0, 4.0, 2.0], &|q| world(&c, piv, rot, grow(q, [x0 + 2.0, 1.0, 0.0], [1.12, 1.02, 1.12])), &level, &|i, p| if i != 3 && p[1] > 3.0 { SHIRT2 } else { 0 });
        paint(&mut b, [x0, 4.0, -2.0], [x0 + 4.0, 10.0, 2.0], &|q| world(&c, piv, rot, bend(q, 4.0, elbow)), &level, &|_, p| arm_px(p[1] + 2.0));
    }
    // pernas: o joelho dobra quando a perna vem para a frente
    let (ly, lz) = (mix_c(12.0 * bend_t.cos(), 9.0), mix_c(0.1 + 12.0 * bend_t.sin(), 4.0));
    let walk_l = |v: f32, side: f32| (v * (0.72 + 0.28 * run) * (1.0 - 0.3 * s.back) * amt) * (1.0 - s.air * 0.7) + s.air * 0.45 * side;
    let mut reach = 0f32;   // altura (px) da perna de apoio: o quadril desce até o pé tocar o chão
    for (x, ph, side) in [(-1.9f32, ph, -1.0), (1.9, ph + PI, 1.0)] {
        // de lado: a perna do lado do movimento abre o passo e a outra empurra
        let lead = if side * s.bank < 0.0 { 1.0 } else { 0.35 };
        let spread = s.bank * ph.sin().max(0.0) * 0.38 * lead * gait - side * s.bank.abs() * 0.05;
        let (piv, rot) = ([x * ct, ly, lz + x * st], [walk_l(ph.cos(), side) * (1.0 - 0.35 * s.bank.abs()) - 0.12 * run * amt, -twist * 0.7, spread]);
        // joelho: flexão grande no balanço (pé no ar) e pequena ao receber o peso (calcanhar no chão)
        let swing_k = (ph + 0.4 * dir * ph.sin()).sin().max(0.0).powf(1.3) * (1.15 + 0.85 * run);
        let load_k = (-ph.sin()).max(0.0) * (-ph.cos()).max(0.0) * (0.55 + 0.3 * run);
        // joelho da perna que descansa fica um pouco solto
        let rest = (-side * shift).max(0.0) * 0.16;
        // no pulo um joelho sobe mais que o outro; caindo as pernas pedalam no ar
        let pedal = (s.age * 0.6 + if side < 0.0 { 0.0 } else { PI }).sin() * fall;
        let tuck = rise * (1.0 - 0.7 * run) * if side < 0.0 { 0.9 } else { 0.35 };
        let knee = (swing_k + load_k) * amt * (1.0 - s.air) + rest + s.air * 0.35 + tuck + fall * 0.35 + pedal.max(0.0) * 0.7 + s.land * 1.7;
        let mut rot = [rot[0] - rest * 0.5 - tuck * 0.8 - pedal * 0.45 - s.land * 0.95, rot[1], rot[2] - side * (fall * 0.18 + s.land * 0.08)];
        let front = (1.0 - ph.cos()) * 0.5;   // 1 = esta perna lidera o salto
        let mix = |a: f32, b: f32| a + (b - a) * front;
        let thigh = mix(0.2 + 0.5 * rising, -0.35 - 0.65 * rising);
        rot[0] += (thigh - rot[0]) * leap;
        let knee = knee + (mix(0.3 + 0.8 * rising, 0.3 + 1.0 * rising) - knee) * leap;
        // voo: pernas soltas e desencontradas pairando; esticadas e juntas em cruzeiro
        let flutter = (s.age * 0.55 + if side < 0.0 { 0.0 } else { PI }).sin();
        rot[0] += (side * 0.14 + 0.06 * float) * (fly - go) + flutter * 0.1 * go;
        rot[2] *= 1.0 - fly;
        let knee = knee + (if side < 0.0 { 0.55 } else { 0.2 }) * (fly - go) + flutter.max(0.0) * 0.18 * go;
        // pernas na água: pedalada alternada boiando, batida curta e rápida no crawl
        let o = if side < 0.0 { 0.0 } else { PI };
        let (sn, cs) = (s.age * 0.3 + o).sin_cos();
        let beat = (s.age * 0.95 + o).sin();
        let water = [(-0.45 + 0.35 * sn) * (1.0 - go_w) + beat * 0.38 * go_w, 0.0, -side * (0.16 + 0.1 * cs) * (1.0 - go_w)];
        for i in 0..3 { rot[i] += (water[i] - rot[i]) * swim }
        let knee = knee + ((0.95 + 0.45 * cs) * (1.0 - go_w) + (0.2 + 0.25 * beat.max(0.0)) * go_w - knee) * swim;
        // emote: pernas
        let kick = (cph * 1.0 + if side < 0.0 { PI } else { 0.0 }).sin() * crawl_a;
        let (te, ke) = match k_e { 1 => ([-1.45, 0.0, -side * 0.14], 0.1), 2 => ([0.0, 0.0, -side * 0.12], 0.08 + 0.8 * kick.max(0.0)), 3 => ([0.0, 0.0, -side * 0.08], 0.0), 4 => ([if side < 0.0 { -0.3 } else { 0.0 }, 0.0, -side * 0.04], if side < 0.0 { 0.6 } else { 0.05 }), _ => (rot, knee) };
        for i in 0..3 { rot[i] += (te[i] - rot[i]) * w_e }
        let knee = knee + (ke - knee) * w_e;
        reach = reach.max(6.0 * rot[0].cos() + 6.0 * (rot[0] + knee).cos());
        paint(&mut b, [-2.0, 0.0, -2.0], [2.0, 6.0, 2.0], &|q| world(&c, piv, rot, q), &level, &leg_px);
        paint(&mut b, [-2.0, 6.0, -2.0], [2.0, 12.0, 2.0], &|q| world(&c, piv, rot, bend(q, 6.0, knee)), &level, &leg_px);
    }
    // cabeça: segue yaw/pitch do olhar (relativo ao corpo)
    let (piv, rot) = ([0.0, ck - 0.3 * breath, 0.0], [head_rx - 0.025 * breath + 0.3 * fall + 0.15 * s.land, wrap(p.yaw - s.body), shift * 0.02 + roll * 0.7]);
    let head_e = match k_e { 1 => [p.pitch, wrap(p.yaw - s.body).clamp(-1.3, 1.3), 0.0], 2 => [-1.25, 0.0, 0.0], 4 => [0.12, 0.45, 0.18], _ => [0.0; 3] };
    let rot: V3 = std::array::from_fn(|i| rot[i] + (head_e[i] - rot[i]) * w_e);
    let tf = |q: V3| world(&c, piv, rot, q);
    if !headless { paint(&mut b, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &tf, &level, &head_px) }
    if !headless { paint(&mut b, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &|q| tf(grow(q, [0.0, -4.0, 0.0], [1.125; 3])), &level, &hat_px) }
    if let Some((item, bl)) = held.filter(|h| h.0 != 0) {
        // LayerHeldItem: gira -90° em X e 180° em Y, vai à mão (1/16, 0.125, -0.625) e aplica o "thirdperson_righthand" do bloco
        // (translação y 2.5/16, rot X 75 e Y 45, escala 0.375); tudo no espaço do braço direito, então segue o balanço/golpe.
        let mut m = ID;
        // "thirdperson_righthand": handheld (ferramentas), generated (demais itens planos) ou bloco
        let disp = if (ITEM0..CHICKEN_EGG).contains(&item) { [tr(0.0, 4.0 / 16.0, 0.5 / 16.0), grot(-90.0, 1), grot(55.0, 2), sc(0.85)] }
            else if is_flat(item) { [tr(0.0, 3.0 / 16.0, 1.0 / 16.0), ID, ID, sc(0.55)] }
            else { [tr(0.0, 2.5 / 16.0, 0.0), grot(75.0, 0), grot(45.0, 1), sc(0.375)] };
        for t in [grot(-90.0, 0), grot(180.0, 1), tr(1.0 / 16.0, 0.125, -0.625)].into_iter().chain(disp).chain([tr(-0.5, -0.5, -0.5)]) { m = mul(&m, &t) }
        let piv = [rp[0], rp[1] + 3.2 * ck, rp[2]];
        let tf = |v: V3| world(&c, piv, ra, ap(&m, v).map(|x| x * 16.0));
        block_item(&mut b, &tf, item, bl, &|_, n| { let l = level(n); if l > 0.99 { 0 } else if l > 0.7 { 1 } else if l > 0.6 { 2 } else { 3 } });
    }
    // corpo inteiro: inclina em torno do quadril, sobe/desce no passo e afunda ao pousar
    // 2 subidas por ciclo (pernas se cruzando) e o peso vai para o lado da perna de apoio
    // sobe e desce vem da geometria das pernas; correndo há uma fase de voo entre as passadas
    let plant = (12.0 - reach + (12.0 - 12.0 * bend_t.cos()) * (1.0 - ck)).max(0.0) * 0.0586 * (1.0 - s.air * (1.0 - s.land)) * (1.0 - fly) * (1.0 - swim) * (1.0 - s.water);
    let (bob, dip) = (ph.cos().abs() * 0.11 * run * gait * (1.0 - s.air) + float * 0.05 * (fly - go) + (s.age * 0.2).sin() * 0.06 * swim, s.land * 0.03);
    let sway = ph.sin() * 0.035 * gait * (1.0 - 0.6 * run) + shift * 0.022;
    let (ls, lc) = lean.sin_cos();
    let (rs, rc) = (roll * (1.0 - w_e)).sin_cos();
    let hip = c.feet[1] + 0.75;
    let fit = |q: V3| -> V3 {
        let (dx, dy, dz) = (q[0] - c.feet[0], q[1] - hip, q[2] - c.feet[2]);
        let (fwd, side) = (-dx * c.sy + dz * c.cy, dx * c.cy + dz * c.sy);
        let (f2, y2) = (fwd * lc + dy * ls, dy * lc - fwd * ls);
        // as solas ficam no chão: o afundar cresce com a altura
        let h = ((q[1] - c.feet[1]) / 0.75).clamp(0.0, 1.0);
        let side = side + sway * h;
        let up = hip + y2 + (bob * h - plant - dip * h) * (1.0 - w_e) - low_e * w_e - c.feet[1];
        let (side, up) = (side * rc - up * rs, side * rs + up * rc);   // tomba em torno dos pés
        [c.feet[0] - f2 * c.sy + side * c.cy, c.feet[1] + up, c.feet[2] + f2 * c.cy + side * c.sy]
    };
    for v in &mut b.vertices { v.pos = fit(v.pos) }
    let eye = [c.feet[0], c.feet[1] + p.eye_h(), c.feet[2]];
    let head = sub(fit(eye), eye);
    (b, head)
}
