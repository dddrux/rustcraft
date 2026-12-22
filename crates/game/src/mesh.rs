//! Mesher por chunk: faces voltadas para ar/transparente, fundidas em retângulos (greedy). Cor por bloco × sombreamento por face.
//! Mesma imagem do mesher ingênuo com ~10x menos triângulos: menos transformação, setup e varredura de bordas.
use crate::hud::PAL;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{block::{is_plant, LEAVES}, Blocks, World};

pub(crate) fn shade(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; f(24) << 24 | f(16) << 16 | f(8) << 8 | (c & 255) }

/// Luz do céu (0..15) numa área 48×48 em volta do chunk: desce direto (folha tira 1) e se espalha perdendo 1 por bloco.
fn skylight(w: &World, bl: &Blocks, cp: ChunkPos, h: usize) -> Vec<u8> {
    let at = |x: usize, y: usize, z: usize| (y * 48 + z) * 48 + x;
    let (mut l, mut solid, mut q) = (vec![0u8; 48 * 48 * h], vec![false; 48 * 48 * h], std::collections::VecDeque::new());
    for z in 0..48 { for x in 0..48 { let mut sky = 15u8; for y in (0..h).rev() {
        let id = w.get(BlockPos::new(cp.x * 16 + x as i32 - 16, y as i32 - 1, cp.z * 16 + z as i32 - 16));
        if y == 0 || (id != 0 && id != LEAVES && bl.get(id).opaque) { solid[at(x, y, z)] = true; sky = 0 } else if id == LEAVES { sky = sky.saturating_sub(1) }
        l[at(x, y, z)] = sky;
        if sky > 1 { q.push_back((x, y, z)) }
    } } }
    while let Some((x, y, z)) = q.pop_front() {
        let v = l[at(x, y, z)];
        for (nx, ny, nz) in [(x.wrapping_sub(1), y, z), (x + 1, y, z), (x, y.wrapping_sub(1), z), (x, y + 1, z), (x, y, z.wrapping_sub(1)), (x, y, z + 1)] {
            if nx < 48 && ny < h && nz < 48 { let i = at(nx, ny, nz); if !solid[i] && l[i] + 1 < v { l[i] = v - 1; q.push_back((nx, ny, nz)) } }
        }
    }
    l
}
/// Curva de brilho do vanilla (nível 0..15 -> 0..1), com um mínimo para a caverna não ficar preta.
fn bright(level: f32) -> f32 { let f = level / 15.0; 0.05 + 0.95 * f / (4.0 - 3.0 * f) }
fn gray(l: u8) -> u32 { l as u32 * 0x0101_0100 | 255 }

pub fn chunk(w: &World, bl: &Blocks, cp: ChunkPos) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    let top = w.chunk_top(cp) as usize;
    if top == 0 { return b }
    // cópia local com borda de 1 bloco: (x+1, y+1, z+1); y=-1 conta como opaco (sem face de baixo em y=0).
    let (dx, dy) = (18usize, top + 2);
    let at = |x: usize, y: usize, z: usize| (y * 18 + z) * 18 + x;
    let (mut ids, mut opq) = (vec![0u16; dx * dy * 18], vec![false; dx * dy * 18]);
    for y in 0..dy { for z in 0..18 { for x in 0..18 {
        let i = at(x, y, z);
        if y == 0 { opq[i] = true; continue }
        let id = w.get(BlockPos::new(cp.x * 16 + x as i32 - 1, y as i32 - 1, cp.z * 16 + z as i32 - 1));
        ids[i] = id; opq[i] = id != 0 && id != LEAVES && bl.get(id).opaque; // folha não esconde faces vizinhas
    } } }
    let sky = skylight(w, bl, cp, dy);
    let light = |p: [usize; 3]| sky[(p[1] * 48 + p[2] + 15) * 48 + p[0] + 15] as f32;
    // iluminação suave do vanilla: cada canto = média dos 4 blocos que o tocam (oclusão: opaco vale 0,2)
    let corners = |n: [usize; 3], u: usize, v: usize| -> [u8; 4] { [(false, false), (true, false), (true, true), (false, true)].map(|(pu, pv)| {
        let step = |mut p: [usize; 3], d: usize, up: bool| { p[d] = if up { p[d] + 1 } else { p[d] - 1 }; p };
        let (a, b) = (step(n, u, pu), step(n, v, pv));
        let c = step(a, v, pv);
        let solid = |p: [usize; 3]| opq[at(p[0], p[1], p[2])];
        let around = [(n, false), (a, solid(a)), (b, solid(b)), (c, solid(c) || (solid(a) && solid(b)))];
        let (mut ao, mut sum, mut count) = (0.0, 0.0, 0.0);
        for (p, hid) in around { ao += if hid { 0.2 } else { 1.0 }; if !hid { sum += light(p); count += 1.0 } }
        (ao / 4.0 * bright(sum / count) * 255.0).round() as u8
    }) };
    let dim = [16usize, top, 16];
    let mut mask: Vec<(u16, [u8; 4])> = vec![];
    for a in 0..3usize { for s in [-1i32, 1] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let (nu, nv) = (dim[u], dim[v]);
        let lvl = match (a, s) { (1, 1) => 0, (0, _) => 1, (1, _) => 3, _ => 2 };
        let k = atlas::LEVELS[lvl];
        for l in 0..dim[a] {
            // máscara da fatia: id do bloco com face visível (0 = nenhuma)
            mask.clear(); mask.resize(nu * nv, (0, [0; 4]));
            for j in 0..nv { for i in 0..nu {
                let mut p = [0usize; 3];
                p[a] = l + 1; p[u] = i + 1; p[v] = j + 1; let mut n = p; n[a] = (l as i32 + 1 + s) as usize;
                let id = ids[at(p[0], p[1], p[2])];
                if id != 0 && !is_plant(id) && !opq[at(n[0], n[1], n[2])] { mask[j * nu + i] = (id, corners(n, u, v)); if id == LEAVES { b.pipeline = Pipeline::Cutout } }
            } }
            for j in 0..nv { let mut i = 0; while i < nu {
                let key = mask[j * nu + i]; let (id, li) = key;
                if id == 0 { i += 1; continue }
                let (along_u, along_v) = (li[0] == li[1] && li[2] == li[3], li[0] == li[3] && li[1] == li[2]);   // funde só onde a luz não muda
                let mut w_ = 1; while along_u && i + w_ < nu && mask[j * nu + i + w_] == key { w_ += 1 }
                let mut h_ = 1;
                'g: while along_v && j + h_ < nv { for x in i..i + w_ { if mask[(j + h_) * nu + x] != key { break 'g } } h_ += 1 }
                for y in j..j + h_ { for x in i..i + w_ { mask[y * nu + x] = (0, [0; 4]) } }
                // textura do atlas (grama: topo / lateral / terra embaixo); sem textura no atlas -> cor lisa
                let name = bl.get(id).tex;
                let name = match name { "grass_top" => match (a, s) { (1, 1) => "grass_top", (1, _) => "dirt", _ => "grass_side" }, "log_oak" if a == 1 => "log_oak_top", n => n };
                let tile = atlas::tile(name, lvl);
                let c = if tile == 0 { shade(PAL.get(id as usize).copied().unwrap_or(0xFF00FFFF), k) } else { 0xFFFF_FFFF };
                let mut o = [cp.x as f32 * 16.0, 0.0, cp.z as f32 * 16.0];
                o[a] += (l + (s > 0) as usize) as f32; o[u] += i as f32; o[v] += j as f32;
                let q = b.vertices.len() as u32;
                for (ci, (du, dv)) in [(0, 0), (w_, 0), (w_, h_), (0, h_)].into_iter().enumerate() {
                    let mut p = o; p[u] += du as f32; p[v] += dv as f32;
                    // uv em 1/16 de texel: 256 por bloco; laterais com o topo da imagem para cima, sem espelhar
                    let (tx, ty) = match a { 0 => (if s > 0 { h_ - dv } else { dv }, w_ - du), 1 => (dv, du), _ => (if s > 0 { du } else { w_ - du }, h_ - dv) };
                    b.vertices.push(Vertex { pos: p, uv: [(tx * 256) as u16, (ty * 256) as u16], rgba: if tile == 0 { shade(c, li[ci] as f32 / 255.0) } else { gray(li[ci]) }, tile });
                }
                // diagonal pelo par mais claro, para a sombra não "torcer"
                let q_ = if (li[0] as u16 + li[2] as u16) < (li[1] as u16 + li[3] as u16) { [1, 2, 3, 0] } else { [0, 1, 2, 3] };
                let [q0, q1, q2, q3] = q_.map(|o| q + o);
                b.indices.extend(if s > 0 { [q0, q1, q2, q0, q2, q3] } else { [q0, q2, q1, q0, q3, q2] });
                i += w_;
            } }
        }
    } }
    // plantas: dois planos em diagonal, visíveis dos dois lados
    for y in 1..dy - 1 { for z in 1..17 { for x in 1..17 {
        let id = ids[at(x, y, z)];
        if !is_plant(id) { continue }
        b.pipeline = Pipeline::Cutout;
        let tile = atlas::tile(bl.get(id).tex, 0);
        let (ox, oy, oz) = ((cp.x * 16) as f32 + x as f32 - 1.0, y as f32 - 1.0, (cp.z * 16) as f32 + z as f32 - 1.0);
        for (a, c) in [(0.15, 0.85), (0.85, 0.15)] {
            let q = b.vertices.len() as u32;
            for (px, py, pz, u, v) in [(0.15, 0.0, a, 0, 256), (0.85, 0.0, c, 256, 256), (0.85, 1.0, c, 256, 0), (0.15, 1.0, a, 0, 0)] {
                b.vertices.push(Vertex { pos: [ox + px, oy + py, oz + pz], uv: [u, v], rgba: gray((bright(light([x, y, z])) * 255.0).round() as u8), tile });
            }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
        }
    } } }
    b
}
