//! Malha de baixo detalhe (LOD) em 3 níveis para chunks distantes: mapa de alturas em células de 2x2, 4x4 ou 8x8 blocos,
//! com a MESMA textura do bloco do topo (repetida por bloco: o mipmap suaviza), topos fundidos em retângulos e paredes só onde a vizinhança é mais baixa.
//! Árvores só entram no nível 1; nos mais longes elas somem e o chão aparece limpo.
use crate::hud::PAL;
use crate::mesh::shade;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{Blocks, World};

/// A cada 8 chunks a resolução cai pela metade: 0-8 completo (16 por chunk), 8-16 células de 2 blocos (8 por chunk),
/// 16-24 de 4 (4 por chunk), 24+ de 8 (2 por chunk). A volta tem 1 chunk de histerese.
pub const START: [i32; 3] = [8, 16, 24];
const STEP: [usize; 3] = [2, 4, 8];

/// Quadrilátero no plano do eixo `a` (convenção do mesher completo: eixos u,v, ordem dos vértices e UV em blocos × 256).
fn emit(b: &mut Batch, a: usize, s: i32, o: [f32; 3], w: usize, h: usize, tile: u16, c: u32) {
    let (u, v) = ((a + 1) % 3, (a + 2) % 3);
    let q = b.vertices.len() as u32;
    for (du, dv) in [(0, 0), (w, 0), (w, h), (0, h)] {
        let mut p = o; p[u] += du as f32; p[v] += dv as f32;
        let (tx, ty) = match a { 0 => (if s > 0 { h - dv } else { dv }, w - du), 1 => (dv, du), _ => (if s > 0 { du } else { w - du }, h - dv) };
        b.vertices.push(Vertex { pos: p, uv: [(tx * 256).min(65535) as u16, (ty * 256).min(65535) as u16], rgba: c, tile });
    }
    b.indices.extend(if s > 0 { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
}

/// (tile do atlas já com o brilho do nível, cor lisa se o bloco não tem textura)
fn face(bl: &Blocks, id: u16, a: usize, lvl: usize) -> (u16, u32) {
    let (id, t) = (id & 1023, (id >> 10) as usize);
    let name = bl.get(id).tex;
    let name = match name { "grass_top" => if a == 1 { "grass_top" } else { "grass_side" }, n if a == 1 && n.starts_with("log_") => atlas::top_of(n), n => n };
    let tile = atlas::tile(atlas::tinted(name, t), lvl);
    (tile, if tile == 0 { shade(PAL.get(rc_world::block::like(id) as usize).copied().unwrap_or(0xFF00FFFF), atlas::LEVELS[lvl]) } else { 0xFFFF_FFFF })
}

/// `level` 1..=3. Devolve a malha do chunk `cp`.
pub fn chunk(w: &World, bl: &Blocks, cp: ChunkPos, level: u8) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    let st = STEP[(level.clamp(1, 3) - 1) as usize];
    let trees = st == 2;
    // altura (y do topo) e bloco de cada coluna, com 1 bloco de borda: hm[(z+1)*18 + x+1]; None = chunk vizinho ainda não existe
    let mut hm: Vec<Option<(i32, u16)>> = vec![None; 18 * 18];
    let tints = crate::mesh::tints(w, cp);
    for z in -1..=16i32 { for x in -1..=16i32 {
        let (wx, wz) = (cp.x * 16 + x, cp.z * 16 + z);
        let c = ChunkPos { x: wx.div_euclid(16), z: wz.div_euclid(16) };
        if !w.has(c) { continue }
        let top = w.chunk_top(c) as i32;
        let hit = (0..top).rev().map(|y| (y, w.get(BlockPos::new(wx, y, wz)))).find(|&(_, id)| id != 0 && !rc_world::block::is_plant(id) && !rc_world::block::is_torch(id) && (trees || !(bl.get(id).tex == "leaves_oak" || bl.get(id).tex.starts_with("log_"))));
        hm[((z + 1) * 18 + x + 1) as usize] = Some(hit.map_or((0, 0), |(y, id)| {
            let t = if id == rc_world::block::GRASS || rc_world::block::is_leaves(id) { tints[(z.clamp(0, 15) * 16 + x.clamp(0, 15)) as usize] } else { 0 };
            (y + 1, id | (t as u16) << 10)
        }));
    } }
    let col = |x: i32, z: i32| hm[((z + 1) * 18 + x + 1) as usize];
    let n = 16 / st;
    // célula = coluna mais alta (e seu bloco)
    let mut cells = vec![(0i32, 0u16); n * n];
    for j in 0..n { for i in 0..n {
        let mut best = (0, 0u16);
        for dz in 0..st { for dx in 0..st { if let Some(c) = col((i * st + dx) as i32, (j * st + dz) as i32) { if c.0 > best.0 { best = c } } } }
        cells[j * n + i] = best;
    } }
    let (ox, oz) = (cp.x as f32 * 16.0, cp.z as f32 * 16.0);
    // topos: retângulos gulosos de células com mesma altura e bloco
    let mut done = vec![false; n * n];
    for j in 0..n { for i in 0..n {
        let k = cells[j * n + i];
        if done[j * n + i] || k.0 == 0 { continue }
        let mut cw = 1; while i + cw < n && !done[j * n + i + cw] && cells[j * n + i + cw] == k { cw += 1 }
        let mut ch = 1;
        'g: while j + ch < n { for x in i..i + cw { if done[(j + ch) * n + x] || cells[(j + ch) * n + x] != k { break 'g } } ch += 1 }
        for y in j..j + ch { for x in i..i + cw { done[y * n + x] = true } }
        let (tile, c) = face(bl, k.1, 1, 0);
        emit(&mut b, 1, 1, [ox + (i * st) as f32, k.0 as f32, oz + (j * st) as f32], ch * st, cw * st, tile, c);
    } }
    // paredes: de cada célula até a coluna VIZINHA mais baixa (real, não a célula vizinha), então não sobra buraco contra chunks completos
    for j in 0..n { for i in 0..n {
        let (h, id) = cells[j * n + i];
        if h == 0 { continue }
        let (x0, z0) = ((i * st) as i32, (j * st) as i32);
        for (a, s) in [(0usize, 1i32), (0, -1), (2, 1), (2, -1)] {
            let low = (0..st as i32).filter_map(|t| match (a, s) {
                (0, 1) => col(x0 + st as i32, z0 + t), (0, _) => col(x0 - 1, z0 + t), (_, 1) => col(x0 + t, z0 + st as i32), _ => col(x0 + t, z0 - 1),
            }).map(|c| c.0).min();
            let Some(nh) = low else { continue };
            if nh >= h { continue }
            let (tile, c) = face(bl, id, a, if a == 0 { 1 } else { 2 });
            let (wx, wz, hh) = (ox + x0 as f32, oz + z0 as f32, (h - nh) as usize);
            match (a, s) {
                (0, 1) => emit(&mut b, 0, 1, [wx + st as f32, nh as f32, wz], hh, st, tile, c),
                (0, _) => emit(&mut b, 0, -1, [wx, nh as f32, wz], hh, st, tile, c),
                (_, 1) => emit(&mut b, 2, 1, [wx, nh as f32, wz + st as f32], st, hh, tile, c),
                _ => emit(&mut b, 2, -1, [wx, nh as f32, wz], st, hh, tile, c),
            }
        }
    } }
    b
}
