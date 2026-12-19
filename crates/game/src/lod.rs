//! Malha de baixo detalhe (LOD) para chunks distantes: mapa de alturas em células de 4x4 blocos, cor média da textura do bloco do topo
//! e paredes só onde a célula vizinha é mais baixa. Um chunk vira ~20-80 quadriláteros (o completo passa de milhares).
use crate::hud::PAL;
use crate::mesh::shade;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{Blocks, World};
use std::collections::HashMap;

/// Distância (em chunks) a partir da qual o chunk usa LOD; a ida e a volta têm 1 chunk de histerese.
pub const START: i32 = 10;

fn emit(b: &mut Batch, a: usize, s: i32, o: [f32; 3], w: f32, h: f32, c: u32) {
    let (u, v) = ((a + 1) % 3, (a + 2) % 3);   // mesma convenção de eixos e de ordem dos vértices do mesher completo
    let q = b.vertices.len() as u32;
    for (du, dv) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)] { let mut p = o; p[u] += du; p[v] += dv; b.vertices.push(Vertex { pos: p, uv: [0, 0], rgba: c, tile: 0 }) }
    b.indices.extend(if s > 0 { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
}

/// Cor média (RGBA) do bloco: [topo, lado], lida do último mipmap (1 pixel) do atlas.
fn avg(bl: &Blocks, id: u16) -> [u32; 2] {
    let name = bl.get(id).tex;
    let one = |n: &str| { let t = atlas::tile(n, 0) as usize;
        if t == 0 { PAL.get(id as usize).copied().unwrap_or(0xFF00FFFF) }
        else { let c = atlas::pixels()[(t - 1) * atlas::STRIDE + atlas::MIP[4]]; ((c >> 16) & 255) << 24 | ((c >> 8) & 255) << 16 | (c & 255) << 8 | 255 } };
    match name { "grass_top" => [one("grass_top"), one("grass_side")], "log_oak" => [one("log_oak_top"), one("log_oak")], n => { let c = one(n); [c, c] } }
}

pub fn chunk(w: &World, bl: &Blocks, cp: ChunkPos) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    // altura (y do topo) e bloco da coluna mais alta da célula (gx, gz) em coordenadas de célula; None = chunk ainda não existe
    let cell = |gx: i32, gz: i32| -> Option<(i32, u16)> {
        let c = ChunkPos { x: gx.div_euclid(4), z: gz.div_euclid(4) };
        if !w.has(c) { return None }
        let top = w.chunk_top(c) as i32;
        let mut best = (0, 0u16);
        for dx in 0..4 { for dz in 0..4 {
            let (x, z) = (gx * 4 + dx, gz * 4 + dz);
            if let Some(y) = (0..top).rev().find(|&y| w.get(BlockPos::new(x, y, z)) != 0) { if y + 1 > best.0 { best = (y + 1, w.get(BlockPos::new(x, y, z))) } }
        } }
        Some(best)
    };
    let (bx, bz) = (cp.x * 4, cp.z * 4);
    let g: Vec<Option<(i32, u16)>> = (-1..=4).flat_map(|j| (-1..=4).map(move |i| (i, j))).map(|(i, j)| cell(bx + i, bz + j)).collect();
    let at = |i: i32, j: i32| g[((j + 1) * 6 + i + 1) as usize];
    let mut col: HashMap<u16, [u32; 2]> = HashMap::new();
    for j in 0..4 { for i in 0..4 {
        let Some((h, id)) = at(i, j) else { continue };
        if h == 0 { continue }
        let c = *col.entry(id).or_insert_with(|| avg(bl, id));
        let (x0, z0) = ((cp.x * 16 + i * 4) as f32, (cp.z * 16 + j * 4) as f32);
        emit(&mut b, 1, 1, [x0, h as f32, z0], 4.0, 4.0, shade(c[0], atlas::LEVELS[0]));
        for (di, dj, a, s) in [(1, 0, 0, 1), (-1, 0, 0, -1), (0, 1, 2, 1), (0, -1, 2, -1)] {
            let Some((nh, _)) = at(i + di, j + dj) else { continue };
            if nh >= h { continue }
            let k = atlas::LEVELS[if a == 0 { 1 } else { 2 }];
            let (hh, nf) = ((h - nh) as f32, nh as f32);
            match (a, s) {
                (0, 1) => emit(&mut b, 0, 1, [x0 + 4.0, nf, z0], hh, 4.0, shade(c[1], k)),
                (0, _) => emit(&mut b, 0, -1, [x0, nf, z0], hh, 4.0, shade(c[1], k)),
                (_, 1) => emit(&mut b, 2, 1, [x0, nf, z0 + 4.0], 4.0, hh, shade(c[1], k)),
                _ => emit(&mut b, 2, -1, [x0, nf, z0], 4.0, hh, shade(c[1], k)),
            }
        }
    } }
    b
}
