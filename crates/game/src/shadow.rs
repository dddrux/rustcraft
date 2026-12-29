//! Sombra do personagem: quanto de luz (céu ou tocha) chega até ele pelo ar.
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::{block::{boxes, is_shaped, is_torch}, Blocks, World};
use std::collections::{HashMap, HashSet, VecDeque};

/// Fator 0..1 para a cor do personagem. `day` (dia/noite) escurece só o céu, não a tocha:
/// o modelo vai no pipeline `Entity`, em que o desenho não aplica o dia de novo.
pub fn factor(w: &World, bl: &Blocks, p: [f32; 3], day: f32) -> f32 {
    let (sky, torch) = cached(w, bl, p.map(|v| v.floor() as i32), day);
    let held = w.held.map_or(0, |(h, e)| e as i32 - (h.x - p[0].floor() as i32).abs() - (h.y - p[1].floor() as i32).abs() - (h.z - p[2].floor() as i32).abs());
    let torch = torch.max(held);
    (bright(sky) * day).max(bright(torch)).min(1.0)
}

fn bright(l: i32) -> f32 { let f = l as f32 / 15.0; 0.12 + 0.88 * f / (4.0 - 3.0 * f) }

/// Pinta o modelo com a luz `k`.
pub fn apply(m: &mut Batch, k: f32) {
    if m.pipeline == Pipeline::Opaque { m.pipeline = Pipeline::Entity }
    for v in &mut m.vertices { v.rgba = crate::mesh::shade(v.rgba, k) }
}

/// Mapa de alturas do chunk para a sombra do sol (formato de `Backend::shadow_heights`).
pub fn heights(w: &World, bl: &Blocks, cp: rc_core::ChunkPos) -> [u8; 1024] {
    let top = w.chunk_top(cp).min(255);
    let mut out = [0u8; 1024];
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let (x, z) = (cp.x * 16 + (i % 16) as i32, cp.z * 16 + (i / 16) as i32);
        for y in (0..=top).rev() {
            let id = w.get(BlockPos::new(x, y, z));
            if id == 0 || !(bl.get(id).opaque || rc_world::block::is_leaves(id)) || is_torch(id) { continue }
            let half = is_shaped(id) && boxes(id).0[0][4] == 0.5;   // laje/escada de baixo
            px[0] = (y + !half as i32).min(255) as u8; px[1] = if half { 255 } else { 0 };
            break;
        }
    }
    out
}

fn levels(w: &World, bl: &Blocks, start: [i32; 3], day: f32) -> (i32, i32) {
    let cp = rc_core::ChunkPos { x: start[0] >> 4, z: start[2] >> 4 };
    let near = (-1..=1).any(|dx| (-1..=1).any(|dz| w.has_torch(rc_core::ChunkPos { x: cp.x + dx, z: cp.z + dz })));   // há tocha por perto?
    let solid = |id: u16| id != 0 && !rc_world::block::is_leaves(id) && bl.get(id).opaque;
    let mut tops: HashMap<(i32, i32), i32> = HashMap::new();   // bloco opaco mais alto de cada coluna
    let (mut seen, mut q) = (HashSet::from([start]), VecDeque::from([(start, 0)]));
    let (mut sky, mut torch) = (0, 0);
    while let Some(([x, y, z], d)) = q.pop_front() {
        if torch == 0 && (0..256).contains(&y) && is_torch(w.get(BlockPos::new(x, y, z))) { torch = 14 - d }
        if sky == 0 {
            let top = *tops.entry((x, z)).or_insert_with(|| (0..256).rev().find(|&h| solid(w.get(BlockPos::new(x, h, z)))).unwrap_or(-1));
            if y > top { sky = 15 - d }
        }
        if d >= 13 || (sky > 0 && (torch > 0 || !near || bright(14 - d) <= bright(sky) * day)) { break }   // com o céu escuro, continua procurando a tocha
        for n in [[x + 1, y, z], [x - 1, y, z], [x, y + 1, z], [x, y - 1, z], [x, y, z + 1], [x, y, z - 1]] {
            if (0..256).contains(&n[1]) && !seen.contains(&n) && !solid(w.get(BlockPos::new(n[0], n[1], n[2]))) { seen.insert(n); q.push_back((n, d + 1)) }
        }
    }
    (sky, torch)
}

/// (mundo, bloco, dia) -> (céu, tocha); vale por 5 ticks, para mobs juntos não repetirem a busca a cada quadro.
type Cache = HashMap<(usize, [i32; 3], u32), (i32, i32, u64)>;   // último: tick em que vence
fn cached(w: &World, bl: &Blocks, p: [i32; 3], day: f32) -> (i32, i32) {
    thread_local!(static C: std::cell::RefCell<Cache> = Default::default());
    let (now, key) = (w.time as u64, (w as *const World as usize, p, (day * 20.0) as u32));
    let life = 10 + (p[0] * 7 + p[1] * 3 + p[2] * 13).rem_euclid(11) as u64;   // vencem em ticks diferentes: sem pico
    C.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(&(s, t, end)) = c.get(&key) { if now < end && end <= now + 20 { return (s, t) } }
        if c.len() > 4096 { c.clear() }
        let (s, t) = levels(w, bl, p, day);
        c.insert(key, (s, t, now + life));
        (s, t)
    })
}
