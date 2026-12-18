//! Mesher por chunk: só faces voltadas para ar/transparente. Cor por bloco × sombreamento por face.
use crate::hud::PAL;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{Batch, Pipeline, Vertex};
use rc_world::{Blocks, World};

fn shade(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; f(24) << 24 | f(16) << 16 | f(8) << 8 | (c & 255) }

pub fn chunk(w: &World, bl: &Blocks, cp: ChunkPos) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![] };
    for y in 0..w.chunk_top(cp) { for z in 0..16 { for x in 0..16 {
        let p = BlockPos::new(cp.x * 16 + x, y, cp.z * 16 + z);
        let id = w.get(p);
        if id == 0 { continue }
        let col = PAL.get(id as usize).copied().unwrap_or(0xFF00FFFF);
        for a in 0..3usize { for s in [-1i32, 1] {
            let mut n = [p.x, p.y, p.z]; n[a] += s;
            if (a == 1 && n[1] < 0) || bl.get(w.get(BlockPos::new(n[0], n[1], n[2]))).opaque { continue }
            let c = shade(col, match (a, s) { (1, 1) => 1.0, (1, _) => 0.5, (0, _) => 0.8, _ => 0.65 });
            let (u, v) = ((a + 1) % 3, (a + 2) % 3);
            let mut o = [p.x as f32, p.y as f32, p.z as f32]; if s > 0 { o[a] += 1.0 }
            let i = b.vertices.len() as u32;
            for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                let mut q = o; q[u] += du; q[v] += dv;
                b.vertices.push(Vertex { pos: q, uv: [0, 0], rgba: c });
            }
            b.indices.extend(if s > 0 { [i, i + 1, i + 2, i, i + 2, i + 3] } else { [i, i + 2, i + 1, i, i + 3, i + 2] });
        } }
    } } }
    b
}
