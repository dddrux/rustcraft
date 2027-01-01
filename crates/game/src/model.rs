//! Geometria de caixas + corpo do jogador (3ª pessoa, tecla F5).
//! Proporções do ModelBiped/Steve do vanilla: cabeça 8³, tronco 8×12×4, braços e pernas 4×12×4 px, escala 0.9375 (1.875 bloco de altura).
//! As cores vêm da skin (`skin.rs`), no formato padrão do Minecraft, com a 2ª camada.
use crate::armor;
use rc_world::block::{CHICKEN_EGG, ITEM0};
use crate::{skin::{self, Part, ARM_L, ARM_R, HEAD, LEG_L, LEG_R, TORSO}, anim::{wrap, Snap}, hand::{ap, block_item, is_flat, mul, rot as grot, sc, tr, ID}, mesh::shade, player::Player};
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

/// Cor da skin numa caixa cujo centro em x é `cx` e cujo topo é `top`.
pub(crate) fn skin_px(part: &'static Part, over: bool, cx: f32, top: f32) -> impl Fn(usize, V3) -> u32 {
    let s = skin::current();
    move |i, p| s.color(part, over, i, [p[0] - cx, p[1] - top, p[2]])
}

/// Escala `q` em torno de `c`: a camada de cima fica um pouco para fora, na mesma grade de pixels.
pub(crate) fn grow(q: V3, c: V3, k: V3) -> V3 { std::array::from_fn(|i| c[i] + (q[i] - c[i]) * k[i]) }

// Caixa pintada pixel a pixel (1 px do modelo), fundindo vizinhos da mesma cor. `col(face, centro)`.
thread_local!(static LOD: std::cell::Cell<([f32; 3], f32)> = const { std::cell::Cell::new(([0.0; 3], f32::MAX)) });
/// Detalhe dos mobs: além de `near` blocos de `cam` cada quad junta 2x2 pixels; além do dobro, 4x4. `f32::MAX` desliga.
pub(crate) fn set_lod(cam: [f32; 3], near: f32) { LOD.with(|l| l.set((cam, near))) }
pub(crate) fn lod() -> ([f32; 3], f32) { LOD.with(|l| l.get()) }
/// Monta vários corpos dividindo entre os núcleos; a ordem da saída é a da entrada.
pub(crate) fn par_bodies<T: Sync>(jobs: &[T], build: impl Fn(&T) -> Batch + Sync) -> Vec<Batch> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(6).min(jobs.len() / 3);
        if n >= 2 {
            let (lod, build) = (lod(), &build);
            return std::thread::scope(|s| {
                let t: Vec<_> = jobs.chunks(jobs.len().div_ceil(n)).map(|part| s.spawn(move || { set_lod(lod.0, lod.1); part.iter().map(build).collect::<Vec<_>>() })).collect();
                t.into_iter().flat_map(|j| j.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
            });
        }
    }
    jobs.iter().map(build).collect()
}
thread_local!(static CULL: std::cell::Cell<Option<V3>> = const { std::cell::Cell::new(None) });
/// Câmera para `paint` descartar faces viradas de costas (None = desenha todas).
pub(crate) fn set_cull(eye: Option<V3>) { CULL.with(|c| c.set(eye)) }
pub(crate) fn paint(b: &mut Batch, min: V3, max: V3, tf: &dyn Fn(V3) -> V3, lit: &dyn Fn(V3) -> f32, col: &dyn Fn(usize, V3) -> u32) {
    let c = tf([0, 1, 2].map(|i| (min[i] + max[i]) * 0.5));
    let (cam, near) = LOD.with(|l| l.get());
    let far = (0..3).map(|i| (c[i] - cam[i]).powi(2)).sum::<f32>().sqrt();
    let step = if far > near * 2.0 { 4 } else if far > near { 2 } else { 1 };
    for a in 0..3usize { for s in 0..2usize {
        let (u, v, i) = ((a + 1) % 3, (a + 2) % 3, a * 2 + s);
        let (nu, nv) = (((max[u] - min[u]).round() as usize).max(1), ((max[v] - min[v]).round() as usize).max(1));
        let (nu, nv) = (((nu + step - 1) / step).max(1), ((nv + step - 1) / step).max(1));
        let pt = |x: f32, y: f32| { let mut p = [0.0; 3]; p[a] = if s == 1 { max[a] } else { min[a] }; p[u] = min[u] + x; p[v] = min[v] + y; p };
        // texel esticado p/ fechar a face exatamente: tamanho quebrado não sobra nem deixa fresta
        let (du, dv) = ((max[u] - min[u]) / nu.max(1) as f32, (max[v] - min[v]) / nv.max(1) as f32);
        let mid = tf(pt((max[u] - min[u]) * 0.5, (max[v] - min[v]) * 0.5));
        let out = sub(mid, c);
        if let Some(eye) = CULL.with(|e| e.get()) {
            let o = tf(pt(0.0, 0.0));
            let n = cross(sub(tf(pt(max[u] - min[u], 0.0)), o), sub(tf(pt(0.0, max[v] - min[v])), o));
            if dot(n, sub(eye, mid)) * dot(n, out) <= 0.0 { continue }
        }
        let k = lit(out);
        for y in 0..nv {
            let at = |x: usize| col(i, pt((x as f32 + 0.5) * du, (y as f32 + 0.5) * dv));
            let mut x = 0;
            while x < nu {
                let cl = at(x);
                let mut e = x + 1; while e < nu && at(e) == cl { e += 1 }
                let (x0, x1, y0, y1) = (x as f32, e as f32, y as f32, y as f32 + 1.0);
                if cl != 0 { quad(b, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| tf(pt(x * du, y * dv))), [[0; 2]; 4], 0, shade(cl, k), out) }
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

/// Dobra um membro (cotovelo/joelho) em y = `joint`. As duas metades se encontram no plano da bissetriz
/// (meia-esquadria): sem fresta por fora nem pontas entrando uma na outra, e a textura segue contínua.
fn bend(q: V3, joint: f32, a: f32, lower: bool) -> V3 {
    let a = a.clamp(-2.35, 2.35);
    let mut y = q[1] - joint;
    if y.abs() < 0.01 { y = q[2] * (a * 0.5).tan() * if lower { 1.0 } else { -1.0 } }
    let r = rot3([q[0], y, q[2]], [if lower { a } else { 0.0 }, 0.0, 0.0]);
    [r[0], r[1] + joint, r[2]]
}

/// Corpo completo na posição interpolada do jogador. `s` = animação interpolada, `sneak` = agachado.
/// Braço vindo de um mod: `tf` leva do espaço do braço (origem no ombro) ao mundo. As caixas são cortadas no cotovelo (y = 4).
pub(crate) fn mod_arm(b: &mut Batch, boxes: &[crate::mods::ArmBox], wrist: f32, tf: &dyn Fn(V3, bool) -> V3, lit: &dyn Fn(V3) -> f32) {
    let k = skin::current();
    for a in boxes {
        for (y0, y1, low) in [(a.min[1], a.max[1].min(4.0), false), (a.min[1].max(4.0), a.max[1].min(wrist), true)] {
            if y1 <= y0 { continue }
            let cut = if a.min[1] < 4.0 && a.max[1] > 4.0 { if low { 2 } else { 3 } } else { 6 };   // face interna da dobra
            paint(b, [a.min[0], y0, a.min[2]], [a.max[0], y1, a.max[2]], &|q| tf(a.turn(q), low), lit, &|i, p| {
                let (x, y) = a.texel(i, p);
                let c = k.pixel(x, y);
                if i == cut || a.over && c & 0xFF < 128 { 0 } else { c | 0xFF }
            });
        }
    }
}

pub fn player(p: &Player, s: &Snap, sneak: bool) -> Batch { body(p, s, sneak, None, false).0 }
/// Rastro da lâmina em 3ª pessoa durante um golpe de espada (translúcido); `None` fora do corte.
pub fn trail(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Option<Batch> {
    if s.combo == 0 || !rc_world::block::is_sword(item) || s.swing < 0.3 || s.swing > 0.8 { return None }
    let pts = body(p, s, sneak, Some((item, bl)), false).2;
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let fade = (1.0 - (s.swing - 0.55).max(0.0) * 4.0).clamp(0.0, 1.0);
    let rgb = if s.combo == 3 { 0xFFD050_00u32 } else { 0xBFE4_FF00 };
    for (i, q) in pts.chunks(2).enumerate() {
        let a = (200.0 * fade * (i as f32 + 0.5) / (pts.len() / 2) as f32) as u32;
        for (j, &pos) in q.iter().enumerate() { b.vertices.push(Vertex { pos, uv: [0, 0], rgba: rgb | if j == 0 { a / 5 } else { a }, tile: 0 }) }
        if i > 0 { let v = (i as u32 - 1) * 2; b.indices.extend([v, v + 1, v + 3, v, v + 3, v + 2, v, v + 3, v + 1, v, v + 2, v + 3]) }
    }
    Some(b)
}
/// Ferramentas (inclui os martelos, fora da faixa de ids das demais).
pub fn is_tool(id: u16) -> bool { (ITEM0..CHICKEN_EGG).contains(&rc_world::block::base_tool(id)) || rc_world::block::is_hammer(id) }

/// Corpo segurando o bloco `item` na mão direita (LayerHeldItem do vanilla).
pub fn player_with(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Batch { body(p, s, sneak, Some((item, bl)), false).0 }
/// Corpo visto pelos próprios olhos: exatamente o da 3ª pessoa (mesma pose e proporções), só sem a cabeça.
/// Nada é deformado; o corpo inteiro apenas desliza para ficar debaixo da câmera.
pub fn first_person(p: &Player, s: &Snap, sneak: bool, item: u16, bl: &Blocks) -> Batch {
    const NADO_RECUO: f32 = -0.3;
    const NADO_BAIXO: f32 = 0.22;
    const RECUO: f32 = 0.22;   // sem isso o tronco tampa as pernas ao olhar para baixo
    let (mut b, head, _) = body(p, s, sneak, Some((item, bl)), true);
    let cam = head_sway(p, s, sneak);   // o que a câmera já andou junto com a cabeça
    let (sy, cy) = (s.body.sin(), s.body.cos());
    let (dx, dz) = (cam[0] - head[0] + sy * RECUO, cam[2] - head[2] - cy * RECUO);
    // nadando ou rastejando o corpo deita: fica abaixo da câmera, com as braçadas entrando na visão
    // rastejar (emote) deita o corpo do mesmo jeito que o nado
    let flat = s.swim.max(if s.pose == 2 { s.pw } else { 0.0 });
    // rastejando os braços ficam menos à frente e mais baixos, para não taparem a visão
    let (recuo, baixo) = if s.pose == 2 && s.swim < 0.5 { (-0.12, 0.34) } else { (NADO_RECUO, NADO_BAIXO) };
    let (dx, dz) = (dx + sy * recuo * flat, dz - cy * recuo * flat);
    let dy = -head[1] * s.fly.max(flat) - baixo * flat;   // voando inclinado a cabeça desce: sobe o corpo junto para ele não ficar solto lá embaixo
    for v in &mut b.vertices { v.pos[0] += dx; v.pos[1] += dy; v.pos[2] += dz }
    crate::items3d::rod_move(|q| [q[0] + dx, q[1] + dy, q[2] + dz]);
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

fn body(p: &Player, s: &Snap, sneak: bool, held: Option<(u16, &Blocks)>, headless: bool) -> (Batch, V3, Vec<V3>) {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    // `ck` 0..1: transição suave entre em pé e agachado
    let ck = if sneak != p.sneak { sneak as i32 as f32 } else { p.crouch_k() };
    let mix_c = |a: f32, b: f32| a + (b - a) * ck;
    let c = Ctx { feet: [p.cam[0], p.cam[1] + s.oy, p.cam[2]], sy: s.body.sin(), cy: s.body.cos(), drop: 0.125 * ck };
    // voando não há passada: `amt` é só de andar e `go` é a velocidade de cruzeiro
    let fly = s.fly;
    let (ph, amt, sp) = (s.limb * 0.6662, s.amt * (1.0 - fly), s.swing);
    let go = s.amt * fly;
    // nado: deitado quando avança, quase em pé boiando
    let swim = s.swim;
    let go_w = (s.amt * 2.5).min(1.0);
    let (w_e, k_e) = (s.pw, s.pose);   // emote
    let (tilt_e, low_e) = match k_e { 1 => (-0.12, 0.586), 6 => (0.1 - p.ride[1] * 0.22, 0.586), 5 => (0.08 + p.ride[1] * 0.35 + (p.ride[2] * 2.0).sin() * 0.05, 0.586), 2 => (1.5, 0.6), 3 | 4 => (-PI / 2.0, 0.61), _ => (0.0, 0.0) };
    let crawl_a = (s.amt * 5.0).min(1.0);
    let cph = s.limb * 1.3;
    let lean = (swim * (0.2 + 1.2 * go_w + if p.dive { p.pitch * 0.8 } else { 0.0 }) + (1.0 - swim) * (s.run * 0.26 * (1.0 - fly) + amt * (0.05 - 0.14 * s.back)) + go * 1.2 + (1.0 - swim) * (1.0 - fly) * (1.0 - s.air) * (s.acc * 0.16 * (1.0 - 2.0 * s.back) + (2.0 * ph).sin().max(0.0) * amt * (0.012 + 0.033 * s.run)) - (s.vy * 0.9).clamp(-0.35, 0.35) * fly) * (1.0 - w_e) + tilt_e * w_e;
    // escalada: `pull` = puxando o corpo, `top` = passando a perna por cima da borda
    let (cw, ct_) = (s.climb, s.ck);
    let pull = (((ct_ - 0.15) / 0.55).clamp(0.0, 1.0) * PI).sin();
    let top = ((ct_ - 0.55) / 0.45).clamp(0.0, 1.0);
    // subir/descer degrau ou bloco: peso da pose (sobe e volta)
    let free = (1.0 - w_e) * (1.0 - swim) * (1.0 - fly) * (1.0 - cw);
    let (wu, wd) = ((s.up.clamp(0.0, 1.0) * PI).sin() * free, (s.down.clamp(0.0, 1.0) * PI).sin() * free);
    let lean = lean + cw * (top * PI).sin() * 0.6 + wu * 0.22 + wd * 0.08;
    let run = s.run;
    let head_rx = p.pitch - lean * 0.85;
    // parado: respiração (~4 s por ciclo, inspira mais rápido do que solta) e peso trocando de um lado para o outro
    let calm = (1.0 - s.amt * 4.0).max(0.0) * (1.0 - fly) * (1.0 - s.air) * (1.0 - s.water) * (1.0 - swim);
    let w = s.age * 0.078;
    let breath = ((w + 0.35 * w.sin()).sin() * 0.5 + 0.5) * calm;
    let shift = (s.age * 0.021).sin() * calm;
    // espada: golpe e guarda movem o corpo todo (a vista em 1ª pessoa fica como era)
    let sword = !headless && held.is_some_and(|h| rc_world::block::is_sword(h.0));
    let able = (1.0 - w_e) * (1.0 - cw) * (1.0 - swim) * (1.0 - fly);
    let (atk, wa) = if sword && s.combo > 0 { crate::slash::pose(s.combo, sp) } else { ([0.0; 16], 0.0) };
    let (wa, wg) = (wa * able, if sword { s.guard * able } else { 0.0 });
    let gd = crate::slash::GUARD;
    // valor `i` da pose por cima do valor normal `v`: primeiro a guarda, depois o golpe
    let posed = |v: f32, i: usize, g: f32| { let v = v + (gd[i] - v) * wg * g; v + (atk[i] - v) * wa };
    let still = (1.0 - amt * 2.0).max(0.0) * (1.0 - s.air);   // pernas só posam paradas; no golpe, sempre
    let lean = posed(lean, 9, still);
    // tronco (com torção do golpe e inclinação ao agachar)
    let by = if wa + wg > 0.0 { posed(0.0, 8, 1.0) } else if sp > 0.0 { (sp.sqrt() * 2.0 * PI).sin() * 0.2 } else { 0.0 };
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
    paint(&mut b, [-4.0, 0.0, -2.0], [4.0, 12.0, 2.0], &chest, &level, &skin_px(&TORSO, false, 0.0, 0.0));
    paint(&mut b, [-4.0, 0.0, -2.0], [4.0, 12.0, 2.0], &|q| chest(grow(q, [0.0, 6.0, 0.0], [1.06, 1.01, 1.12])), &level, &skin_px(&TORSO, true, 0.0, 0.0));
    if let Some(m) = armor::worn(p, 1) { armor::torso(&mut b, m, &chest, &level) }
    if let Some(m) = armor::worn(p, 2) { armor::hips(&mut b, m, &chest, &level) }
    let roll = s.bank * (0.1 + 0.07 * s.run + 0.3 * go) * (1.0 - swim) + (s.age * 0.34).cos() * 0.2 * swim * go_w;
    // braços
    let (st, ct) = twist.sin_cos();
    let (mut rp, mut lp) = ([-5.0 * ct, 2.0, 5.0 * st], [5.0 * ct, 2.0, -5.0 * st]);
    let dir = 1.0 - 2.0 * s.back;
    let (lag, fwd) = ((0.22 + 0.1 * run) * dir, amt * (0.08 + 0.1 * run) * (1.0 - s.air));
    let (mut ra, mut la) = ([(ph - lag + PI).cos() * amt * (1.0 + 0.5 * run) - fwd, 0.0, 0.05 * run], [(ph - lag).cos() * amt * (1.0 + 0.5 * run) - fwd, 0.0, -0.05 * run]);
    if wa + wg > 0.0 { rp = [-by.cos() * 5.0, 2.0, by.sin() * 5.0]; lp = [by.cos() * 5.0, 2.0, -by.sin() * 5.0] }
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
            // braçada de peito, os dois braços juntos: estica à frente, abre e volta rente ao corpo
            let _ = o;
            let (sn, cs) = (s.age * 0.2).sin_cos();
            let tread = [-0.75 + 0.2 * sn, side * 0.25 * cs, side * (0.8 + 0.2 * cs)];
            let (ps, pc) = (s.age * 0.28).sin_cos();
            let crawl = [-2.2 - 0.7 * pc, 0.0, side * (0.08 + 1.1 * ps.max(0.0))];
            let target: V3 = std::array::from_fn(|i| tread[i] + wrap(crawl[i] - tread[i]) * go_w);
            for i in 0..3 { arm[i] += wrap(target[i] - arm[i]) * swim }
        }
    }
    let (iz, ix) = ((s.age * 0.09).cos() * 0.05 + 0.05, (s.age * 0.067).sin() * 0.05);
    ra[2] += iz; ra[0] += ix; la[2] -= iz; la[0] -= ix;
    // giro parado: braços balançam ao contrário das pernas
    let sway = (s.fl[1] - s.fl[0]) * 0.16 * if sp > 0.0 { 0.0 } else { 1.0 };
    ra[0] += sway; la[0] -= sway;
    // subindo/descendo: braço contrário à perna da frente vai à frente, e abrem para equilibrar
    let arms = if sp > 0.0 { 0.0 } else { 1.0 };
    ra[0] += s.lead * (wu * 0.55 + wd * 0.2) * arms; la[0] -= s.lead * (wu * 0.55 + wd * 0.2) * arms;
    ra[2] += wd * 0.35 + wu * 0.08; la[2] -= wd * 0.35 + wu * 0.08;
    // aceno: braço para o alto balançando de um lado para o outro
    let jig = 0.25 * (s.age * 1.1).sin();
    ra[0] += (-2.9 + jig - ra[0]) * s.cheer;
    la[0] += (-2.9 - jig - la[0]) * s.cheer;
    ra[0] += (-2.9 - ra[0]) * s.wave;
    ra[2] += (0.4 + 0.4 * (s.age * 0.9).sin() - ra[2]) * s.wave;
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
            6 => [-0.85 + p.ride[1] * 0.35, 0.0, -side * 0.06],   // remando: estica e puxa
            5 => [-0.8 - (p.ride[2] * 2.0).sin() * 0.1, 0.0, -side * 0.08],   // mãos nas rédeas
            _ => *arm,
        };
        for i in 0..3 { arm[i] += (t[i] - arm[i]) * w_e }
    }
    // mãos sobem até a borda, puxam alternadas e terminam empurrando para baixo
    for (arm, side) in [(&mut ra, 1.0f32), (&mut la, -1.0)] {
        let hand = side * (ct_ * PI * 6.0).sin() * 0.3 * pull;
        // andando pendurado: uma mão de cada vez
        let hand = hand + (s.limb * 1.5 + if side < 0.0 { PI } else { 0.0 }).sin().max(0.0) * s.amt * (1.0 - top);
        let t = [-2.9 + 2.5 * top + hand, 0.0, side * (0.08 + 0.3 * (top * PI).sin())];
        for i in 0..3 { arm[i] += (t[i] - arm[i]) * cw }
    }
    if s.zed { for (arm, side) in [(&mut ra, 1.0f32), (&mut la, -1.0)] { *arm = [-1.5 + (s.age * 0.12 + side).sin() * 0.08, 0.0, side * 0.05] } }
    // armas e ferramentas: guarda à frente e golpe próprio; trocar de item leva o braço para trás
    let item = held.map_or(0, |h| h.0);
    let free_arm = (1.0 - w_e) * (1.0 - cw) * (1.0 - swim);
    if sword && s.combo > 0 {   // vem da pose, abaixo
    } else if rc_world::block::is_sword(item) {   // corte na diagonal, atravessando o corpo
        let cut = (sp * PI).sin();
        ra[0] -= (0.35 + 0.5 * cut) * free_arm; ra[1] -= 0.9 * cut * free_arm; ra[2] += 0.25 * cut * free_arm;
    } else if is_tool(item) {   // picareta, machado...: ergue e desce com força
        ra[0] -= (0.2 + 0.8 * (sp * 2.0 * PI).sin()) * free_arm;
    }
    ra[0] += (1.0 - s.equip) * 0.9 * free_arm;
    for i in 0..3 { ra[i] = posed(ra[i], i, 1.0); la[i] = posed(la[i], 4 + i, 1.0) }
    let off = if held.is_some() { p.hotbar.inv.off.id } else { 0 };
    if off != 0 { la[0] -= 0.9 * free_arm }   // ergue a segunda mão para o item aparecer
    // comendo: mão direita na boca, mastigando
    let chew = -1.6 + (s.age * PI * 0.5).sin() * 0.15;
    for (i, t) in [chew, -0.55, 0.0].into_iter().enumerate() { ra[i] += (t - ra[i]) * s.eat * free_arm }
    // controle remoto: braço estendido apontando para onde se olha; ao apertar, um tranco para a frente
    if item == rc_world::block::REMOTE {
        let push = if s.press > 0.0 { ((1.0 - s.press) * PI).sin() } else { 0.0 };
        for (i, t) in [-1.42 + p.pitch - 0.2 * push, -0.1, 0.0].into_iter().enumerate() { ra[i] += (t - ra[i]) * s.equip * free_arm }
    }
    // bazuca no ombro: direita no cabo (cotovelo bem dobrado), esquerda cruzada segurando por baixo
    let bazooka = matches!(item, rc_world::block::BAZOOKA | rc_world::block::MEGA_BAZOOKA);
    let carry = if bazooka { free_arm * s.equip } else { 0.0 };
    for (arm, t) in [(&mut ra, [-0.3 + p.pitch * 0.5, 0.0, 0.3]), (&mut la, [-1.5 + p.pitch, 0.8, 0.0])] {
        for i in 0..3 { arm[i] += (t[i] - arm[i]) * carry }
    }
    let elbow_e = match k_e { 1 => -0.15, 5 => -0.7, 6 => -0.75 - p.ride[1] * 0.5, 2 => -0.5, 4 => -1.5, _ => -0.05 };
    // cotovelos: dobram mais quando o braço vai à frente; ~80° correndo
    let elbow = |a: f32| -(0.5 * rise + 0.35 * fall + 0.14 * calm + 0.05 * breath + 0.12 * amt + 1.2 * run + (-a).clamp(0.0, 1.2) * 0.45 * gait);
    let custom = if s.zed { None } else { crate::mods::arms(skin::current().slim()) };   // zumbi não usa modelo de jogador
    let mut bent = [elbow(ra[0]), elbow(la[0])];
    if s.cell > 0.0 { crate::phone::arms(s.cell, s.selfie, s.cpose, p.pitch, wrap(p.yaw - s.body), s.age, &mut ra, &mut la, &mut bent) }
    for (piv, rot, x0, part) in [(rp, ra, -3.0, &ARM_R), (lp, la, -1.0, &ARM_L)] {
        let e0 = elbow(rot[0]); let elbow = e0 + (elbow_e - e0) * w_e;
        let elbow = elbow + (-0.2 - 1.4 * pull - elbow) * cw;
        let elbow = elbow + (if x0 < -2.0 { -1.9 } else { -0.2 } - elbow) * carry;
        let elbow = posed(elbow, if x0 < -2.0 { 3 } else { 7 }, 1.0);
        let elbow = if s.cell > 0.0 { bent[(x0 > -2.0) as usize] } else { elbow };
        // gesto: o antebraço termina no punho e a mão é montada dedo a dedo
        let fingers = x0 > -2.0 && s.cell > 0.7 && s.selfie && s.cpose != 0;
        if s.cell > 0.35 {
            let tf = |q: V3| world(&c, piv, rot, bend(q, 4.0, elbow, true));
            let solid = |b: &mut Batch, min: V3, max: V3, col: u32| paint(b, min, max, &tf, &level, &|_, _| col);
            if x0 < -2.0 && !s.selfie {   // aparelho (na selfie a lente é a própria vista): corpo escuro, tela virada para quem segura, lente atrás
                solid(&mut b, [-2.5, 10.0, -3.5], [0.5, 10.8, 2.0], 0x1C1C_22FF);
                solid(&mut b, [-2.2, 9.9, -3.1], [0.2, 10.0, 1.6], 0x6FA8_D0FF);
                solid(&mut b, [-0.4, 10.8, -3.1], [0.2, 10.9, -2.5], 0x0505_08FF);
            }
            if fingers {
                let skin = skin_px(part, false, x0 + 2.0, -2.0)(3, [1.0, 10.0, 0.0]);
                let dim = (skin >> 1 & 0x7F7F_7F00) + (skin >> 2 & 0x3F3F_3F00) | 0xFF;   // 75%: dedo dobrado
                for (min, max, bent_in) in crate::phone::hand(s.cpose) {
                    solid(&mut b, min, max, if bent_in { dim } else { skin });
                }
            }
        }
        let (base, over, wide) = (skin_px(part, false, x0 + 2.0, -2.0), skin_px(part, true, x0 + 2.0, -2.0), |q| grow(q, [x0 + 2.0, 4.0, 0.0], [1.12, 1.01, 1.12]));
        // selfie: o antebraço do celular passa por trás da lente e sai pelo canto do quadro (sem mãozona na frente)
        let len = if x0 < -2.0 && s.selfie { 1.0 + 0.9 * ((s.cell - 0.4) / 0.6).max(0.0) } else { 1.0 };
        let far = |q: V3| if q[1] > 4.0 { [q[0], 4.0 + (q[1] - 4.0) * len, q[2]] } else { q };
        if let Some(arms) = &custom { mod_arm(&mut b, &arms[(x0 > -2.0) as usize], if fingers { 7.0 } else { f32::MAX }, &|q, low| world(&c, piv, rot, bend(far(q), 4.0, elbow, low)), &level) }
        for (y0, y1, low) in [(-2.0, 4.0, false), (4.0, if fingers { 7.0 } else { 10.0 }, true)] {
            if custom.is_none() {
                let cap = if low { 2 } else { 3 };   // face interna da dobra: não desenha
                paint(&mut b, [x0, y0, -2.0], [x0 + 4.0, y1, 2.0], &|q| world(&c, piv, rot, bend(far(q), 4.0, elbow, low)), &level, &|i, p| if i == cap { 0 } else { base(i, p) });
                // manga: sem tampa no cotovelo, só no ombro e no punho
                paint(&mut b, [x0, y0, -2.0], [x0 + 4.0, y1, 2.0], &|q| world(&c, piv, rot, bend(far(wide(q)), 4.0, elbow, low)), &level, &|i, p| if i == cap { 0 } else { over(i, p) });
            }
            if let Some(m) = armor::worn(p, 1) { armor::arm(&mut b, m, x0, y0 < 0.0, &|q| world(&c, piv, rot, bend(q, 4.0, elbow, low)), &level) }
        }
    }
    // pernas: o joelho dobra quando a perna vem para a frente
    let (ly, lz) = (mix_c(12.0 * bend_t.cos(), 9.0), mix_c(0.1 + 12.0 * bend_t.sin(), 4.0));
    let walk_l = |v: f32, side: f32| (v * (0.72 + 0.28 * run) * (1.0 - 0.3 * s.back) * amt) * (1.0 - s.air * 0.7) + s.air * 0.45 * side;
    let mut reach = 0f32;   // altura (px) da perna de apoio: o quadril desce até o pé tocar o chão
    for (x, ph, side, part) in [(-1.9f32, ph, -1.0, &LEG_R), (1.9, ph + PI, 1.0, &LEG_L)] {
        // de lado: a perna do lado do movimento abre o passo e a outra empurra
        let lead = if side * s.bank < 0.0 { 1.0 } else { 0.35 };
        let spread = s.bank * ph.sin().max(0.0) * 0.38 * lead * gait - side * s.bank.abs() * 0.05;
        // pé plantado: a perna inteira fica no yaw do pé enquanto o quadril gira por cima
        let i = (side > 0.0) as usize;
        let k_t = (1.0 - w_e) * (1.0 - swim) * (1.0 - cw) * (1.0 - fly);
        let foot = wrap(s.fy[i] - s.body).clamp(-1.25, 1.25) * k_t;
        let (fs, fc) = (foot - twist).sin_cos();
        let (piv, rot) = ([x * fc, ly, lz - x * fs], [walk_l(ph.cos(), side) * (1.0 - 0.35 * s.bank.abs()) - 0.12 * run * amt, -twist * 0.7, spread]);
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
        let (sn, cs) = (s.age * 0.18 + o).sin_cos();
        let beat = (s.age * 0.5 + o).sin();
        let water = [(-0.45 + 0.35 * sn) * (1.0 - go_w) + beat * 0.3 * go_w, 0.0, -side * (0.16 + 0.1 * cs) * (1.0 - go_w)];
        for i in 0..3 { rot[i] += (water[i] - rot[i]) * swim }
        let knee = knee + ((0.95 + 0.45 * cs) * (1.0 - go_w) + (0.2 + 0.25 * beat.max(0.0)) * go_w - knee) * swim;
        // emote: pernas
        let kick = (cph * 1.0 + if side < 0.0 { PI } else { 0.0 }).sin() * crawl_a;
        let (te, ke) = match k_e { 1 => ([-1.45, 0.0, -side * 0.14], 0.1), 6 => ([-1.4 - p.ride[1] * 0.08, 0.0, -side * 0.1], 0.35 - p.ride[1] * 0.25), 5 => ([-1.05, 0.0, -side * 0.42], 1.15), /* pernas abraçando a montaria */ 2 => ([0.0, 0.0, -side * 0.12], 0.08 + 0.8 * kick.max(0.0)), 3 => ([0.0, 0.0, -side * 0.08], 0.0), 4 => ([if side < 0.0 { -0.3 } else { 0.0 }, 0.0, -side * 0.04], if side < 0.0 { 0.6 } else { 0.05 }), _ => (rot, knee) };
        for i in 0..3 { rot[i] += (te[i] - rot[i]) * w_e }
        let knee = knee + (ke - knee) * w_e;
        // pés raspando a parede alternados; no fim o joelho direito sobe na borda
        let step = (ct_ * PI * 6.0 + if side < 0.0 { 0.0 } else { PI }).sin() * pull;
        let high = (top * PI).sin() * if side < 0.0 { 1.0 } else { 0.25 };
        for (i, t) in [-0.35 - 0.6 * step.max(0.0) - 1.4 * high, 0.0, -side * 0.05].into_iter().enumerate() { rot[i] += (t - rot[i]) * cw }
        let knee = knee + (0.3 + 1.1 * step.max(0.0) + 1.6 * high - knee) * cw;
        // giro parado: o pé que dá o passo levanta e aponta para o novo lado
        let lift = s.fl[i] * k_t;
        rot[0] -= 0.4 * lift;
        rot[1] += foot;
        rot[2] -= side * 0.1 * lift;
        let knee = knee + 0.85 * lift;
        // subir: a perna da frente levanta o joelho até a borda e a outra empurra; descer: estica à frente e a de trás dobra
        let front = side * s.lead > 0.0;
        rot[0] += if front { -1.15 * wu - 0.55 * wd } else { 0.28 * wu + 0.1 * wd };
        let knee = knee + if front { 1.5 * wu + 0.15 * wd } else { 0.25 * wu + 1.0 * wd };
        let leg = (side > 0.0) as usize;
        rot[0] = posed(rot[0], 10 + leg, still);
        let knee = posed(knee, 12 + leg, still);
        reach = reach.max(6.0 * rot[0].cos() + 6.0 * (rot[0] + knee).cos());
        let (base, over, wide) = (skin_px(part, false, 0.0, 0.0), skin_px(part, true, 0.0, 0.0), |q| grow(q, [0.0, 6.0, 0.0], [1.1, 1.008, 1.1]));
        for (y0, y1, low) in [(0.0, 6.0, false), (6.0, 12.0, true)] {
            let cap = if low { 2 } else { 3 };
            paint(&mut b, [-2.0, y0, -2.0], [2.0, y1, 2.0], &|q| world(&c, piv, rot, bend(q, 6.0, knee, low)), &level, &|i, p| if i == cap { 0 } else { base(i, p) });
            paint(&mut b, [-2.0, y0, -2.0], [2.0, y1, 2.0], &|q| world(&c, piv, rot, bend(wide(q), 6.0, knee, low)), &level, &|i, p| if i == cap { 0 } else { over(i, p) });
            if let Some(m) = armor::worn(p, 2) { armor::leg(&mut b, m, y0, &|q| world(&c, piv, rot, bend(q, 6.0, knee, low)), &level) }
            if let Some(m) = armor::worn(p, 3).filter(|_| y0 > 0.0) { armor::boot(&mut b, m, &|q| world(&c, piv, rot, bend(q, 6.0, knee, low)), &level) }
        }
    }
    // cabeça: segue yaw/pitch do olhar (relativo ao corpo)
    let (piv, rot) = ([0.0, ck - 0.3 * breath, 0.0], [head_rx - 0.025 * breath + 0.3 * fall + 0.15 * s.land, { let y = wrap(p.yaw - s.body); y + (y.clamp(-1.3, 1.3) - y) * cw }, shift * 0.02 + roll * 0.7]);
    let head_e = match k_e { 1 => [p.pitch, wrap(p.yaw - s.body).clamp(-1.3, 1.3), 0.0], 2 => [-1.25, 0.0, 0.0], 4 => [0.12, 0.45, 0.18], _ => [0.0; 3] };
    let rot: V3 = std::array::from_fn(|i| rot[i] + (head_e[i] - rot[i]) * w_e);
    // selfie: o rosto vira para a lente, que fica à direita do olhar
    let rot: V3 = if s.selfie { [rot[0], rot[1] + 0.55 * s.cell, rot[2]] } else { rot };
    let tf = |q: V3| world(&c, piv, rot, grow(q, [0.0; 3], [1.0 + s.baby; 3]));
    if !headless { paint(&mut b, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &tf, &level, &skin_px(&HEAD, false, 0.0, -8.0)) }
    if !headless { paint(&mut b, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &|q| tf(grow(q, [0.0, -4.0, 0.0], [1.125; 3])), &level, &skin_px(&HEAD, true, 0.0, -8.0)) }
    if let Some(m) = armor::worn(p, 0).filter(|_| !headless) { armor::helmet(&mut b, m, &tf, &level) }
    if bazooka && !headless {
        // apoiada no ombro direito, seguindo a mira; +x da arma = frente, +y = cima
        let aim = [p.pitch, wrap(p.yaw - s.body).clamp(-1.3, 1.3), 0.0];
        let k = 0.25 + 0.75 * s.equip;
        let tf = |q: V3| world(&c, [-6.2, -2.3, -1.0], aim, [q[2] * k, -q[1] * k, -q[0] * k]);
        crate::items3d::bazooka(&mut b, &tf, item, &|_, n| { let l = level(n); if l > 0.99 { 0 } else if l > 0.7 { 1 } else if l > 0.6 { 2 } else { 3 } });
    }
    let mut trail = Vec::new();
    if let Some((item, bl)) = held.filter(|h| h.0 != 0 && !bazooka) {
        // LayerHeldItem: gira -90° em X e 180° em Y, vai à mão (1/16, 0.125, -0.625) e aplica o "thirdperson_righthand" do bloco
        // (translação y 2.5/16, rot X 75 e Y 45, escala 0.375); tudo no espaço do braço direito, então segue o balanço/golpe.
        let mut m = ID;
        // "thirdperson_righthand": handheld (ferramentas), generated (demais itens planos) ou bloco
        let held_remote = item == rc_world::block::REMOTE;
        let disp = if held_remote { [tr(0.0, 0.0, 0.0), ID, ID, sc(0.7)] }
            else if item == rc_world::block::FISHING_ROD { [tr(0.0, 4.0 / 16.0, 2.5 / 16.0), grot(90.0, 1), grot(55.0, 2), sc(0.85)] }
            else if is_tool(item) { [tr(0.0, 4.0 / 16.0, 0.5 / 16.0), grot(-90.0, 1), grot(55.0, 2), sc(0.85)] }
            else if crate::items3d::grip(item) == Some(false) { [tr(0.0, 2.0 / 16.0, 2.0 / 16.0), grot(90.0, 0), grot(180.0, 1), sc(0.45)] }   // em pé, virado para a frente
            else if is_flat(item) { [tr(0.0, 3.0 / 16.0, 1.0 / 16.0), ID, ID, sc(0.55)] }
            else { [tr(0.0, 2.5 / 16.0, 0.0), grot(75.0, 0), grot(45.0, 1), sc(0.375)] };
        // o item novo cresce na mão ao ser sacado; `wrist` estende a lâmina para fora do punho
        let hand_m = |wrist: f32| {
            let mut m = ID;
            for t in [grot(-90.0, 0), grot(180.0, 1), tr(1.0 / 16.0, 0.125, -0.625), grot(wrist, 0)].into_iter().chain(disp).chain([sc(0.25 + 0.75 * s.equip), tr(-0.5, -0.5, -0.5)]) { m = mul(&m, &t) }
            m
        };
        let wrist = -posed(0.0, 14, 1.0);
        m = mul(&m, &hand_m(wrist));
        // o item vai na mão: mesmo ombro, mesma rotação e mesma dobra de cotovelo do braço direito
        let e = elbow(ra[0]); let e = e + (elbow_e - e) * w_e;
        let e = posed(e + (-0.2 - 1.4 * pull - e) * cw, 3, 1.0);
        let tf = |v: V3| world(&c, rp, ra, bend(ap(&m, v).map(|x| x * 16.0), 4.0, e, true));
        // rastro: onde a lâmina passou nos últimos instantes do corte
        if wa > 0.0 {
            for n in 0..=8 {
                let t = (sp - 0.2 * (8 - n) as f32 / 8.0).clamp(0.3, 0.56);
                let q = crate::slash::pose(s.combo, t).0;
                let by = q[8];
                let (piv, m) = ([-by.cos() * 5.0, 2.0, by.sin() * 5.0], hand_m(-q[14]));
                for v in [[0.55, 0.55, 0.5], [1.05, 1.05, 0.5]] { trail.push(world(&c, piv, [q[0], q[1], q[2]], bend(ap(&m, v).map(|x| x * 16.0), 4.0, q[3], true))) }
            }
        }
        if held_remote { crate::hand::remote(&mut b, &|q| tf(q.map(|v| v + 0.5)), s.press) }
        else { block_item(&mut b, &tf, item, bl, &|_, n| { let l = level(n); if l > 0.99 { 0 } else if l > 0.7 { 1 } else if l > 0.6 { 2 } else { 3 } }) }
    }
    // segunda mão: mesmo desenho, no braço esquerdo
    if let Some((_, bl)) = held.filter(|_| off != 0 && !bazooka) {
        let disp = if is_flat(off) { [tr(0.0, 3.0 / 16.0, 1.0 / 16.0), ID, ID, sc(0.55)] } else { [tr(0.0, 2.5 / 16.0, 0.0), grot(75.0, 0), grot(45.0, 1), sc(0.375)] };
        let mut m = ID;
        for t in [grot(-90.0, 0), grot(180.0, 1), tr(-1.0 / 16.0, 0.125, -0.625)].into_iter().chain(disp).chain([tr(-0.5, -0.5, -0.5)]) { m = mul(&m, &t) }
        let e = elbow(la[0]); let e = e + (elbow_e - e) * w_e;
        let e = e + (-0.2 - 1.4 * pull - e) * cw;
        let tf = |v: V3| world(&c, lp, la, bend(ap(&m, v).map(|x| x * 16.0), 4.0, e, true));
        block_item(&mut b, &tf, off, bl, &|_, n| { let l = level(n); if l > 0.99 { 0 } else if l > 0.7 { 1 } else if l > 0.6 { 2 } else { 3 } });
    }
    // corpo inteiro: inclina em torno do quadril, sobe/desce no passo e afunda ao pousar
    // 2 subidas por ciclo (pernas se cruzando) e o peso vai para o lado da perna de apoio
    // sobe e desce vem da geometria das pernas; correndo há uma fase de voo entre as passadas
    let plant = (12.0 - reach + (12.0 - 12.0 * bend_t.cos()) * (1.0 - ck)).max(0.0) * 0.0586 * (1.0 - s.air * (1.0 - s.land)) * (1.0 - fly) * (1.0 - swim) * (1.0 - s.water) * (1.0 - cw);
    let (bob, dip) = (atk[15] * wa * 0.45 + ph.cos().abs() * 0.11 * run * gait * (1.0 - s.air) + float * 0.05 * (fly - go) + (s.age * 0.2).sin() * 0.06 * swim, s.land * 0.03);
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
    if held.is_some() { crate::items3d::rod_move(fit); }   // `head_sway` remonta o corpo sem item
    let eye = [c.feet[0], c.feet[1] + p.eye_h(), c.feet[2]];
    let head = sub(fit(eye), eye);
    for v in &mut trail { *v = fit(*v) }
    (b, head, trail)
}

/// Desenha um modelo 3D na interface: gira `yaw`, projeta sem perspectiva (câmera em +z), encaixa em `rect` (x, y, w, h)
/// sem esticar e ordena de trás para frente (a interface não tem teste de profundidade).
pub fn project(src: &Batch, out: &mut Batch, yaw: f32, [x, y, w, h]: [f32; 4]) {
    let (s, c) = yaw.sin_cos();
    // leve inclinação para ver o topo
    let v: Vec<V3> = src.vertices.iter().map(|v| { let [px, py, pz] = v.pos; let (rx, rz) = (px * c + pz * s, pz * c - px * s); [rx, py * 0.97 - rz * 0.22, rz * 0.97 + py * 0.22] }).collect();
    if v.is_empty() { return }
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &v { for a in 0..2 { lo[a] = lo[a].min(p[a]); hi[a] = hi[a].max(p[a]) } }
    let k = (w / (hi[0] - lo[0])).min(h / (hi[1] - lo[1]));
    let (ox, oy) = (x + w / 2.0 - (lo[0] + hi[0]) / 2.0 * k, y + h / 2.0 + (lo[1] + hi[1]) / 2.0 * k);
    let mut tris: Vec<&[u32]> = src.indices.chunks_exact(3).collect();
    let depth = |t: &[u32]| t.iter().map(|&i| v[i as usize][2]).sum::<f32>();
    tris.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
    let base = out.vertices.len() as u32;
    for (p, old) in v.iter().zip(&src.vertices) { out.vertices.push(Vertex { pos: [ox + p[0] * k, oy - p[1] * k, 0.0], uv: [0, 0], rgba: old.rgba, tile: 0 }) }
    for t in tris { out.indices.extend(t.iter().map(|&i| base + i)) }
}

#[cfg(test)]
mod rod_tests {
    use super::*;
    #[test]
    fn line_starts_on_the_rod() {
        let (p, bl) = (Player::default(), rc_world::block::vanilla());
        let s = Snap { run: 1.0, amt: 1.0, limb: 2.0, ..Default::default() };
        for first in [true, false] {
            crate::items3d::rod_begin(true);
            let rod = rc_world::block::FISHING_ROD;
            let b = if first { first_person(&p, &s, false, rod, &bl) } else { player_with(&p, &s, false, rod, &bl) };
            let t = crate::items3d::rod_end().unwrap();
            let d = b.vertices.iter().map(|v| (0..3).map(|i| (v.pos[i] - t[i]).powi(2)).sum::<f32>().sqrt()).fold(f32::MAX, f32::min);
            assert!(d < 0.06, "{first} {d}");
        }
    }
}
