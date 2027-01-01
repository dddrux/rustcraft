//! Árvores com formato próprio: pinheiro gigante, bétula alta, palmeira, árvore seca, salgueiro e mangue.
use crate::{block::{branch_of, leaves_of, AIR, WATER}, Biome, Chunk, World};
use rc_core::BlockPos;

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl World {
    /// Planta a árvore especial do bioma, só na parte dentro do chunk. `false` = usa a árvore comum.
    pub(crate) fn special_tree(c: &mut Chunk, seed: u32, cp: rc_core::ChunkPos, (x, h, z): (i32, i32, i32), th: i32, bio: Biome, log: u16) -> bool {
        let pick = Self::noise(seed ^ 0x5A17, x, z);
        let willow = bio == Biome::Swamp && pick < 0.6;
        if !willow && !matches!(bio, Biome::GiantTaiga | Biome::OldBirch | Biome::Oasis | Biome::Badlands | Biome::Mangrove) { return false }
        let mut put = |px: i32, y: i32, pz: i32, id: u16, wood: bool| {
            if px.div_euclid(16) != cp.x || pz.div_euclid(16) != cp.z { return }
            let p = BlockPos::new(px, y, pz);
            let old = c.get(p);
            if old == AIR || wood && (old == WATER || crate::block::is_leaves(old)) { c.set(p, id) }
        };
        let (leaf, top) = (leaves_of(log), h + th);
        let disc = |put: &mut dyn FnMut(i32, i32, i32, u16, bool), cx: i32, y: i32, cz: i32, r: i32| {
            for dx in -r..=r { for dz in -r..=r { if dx * dx + dz * dz <= r * r + (r > 1) as i32 { put(cx + dx, y, cz + dz, leaf, false) } } }
        };
        match bio {
            // tronco 2x2 bem alto, saias de folhas alternadas
            Biome::GiantTaiga => {
                for (ox, oz) in [(0, 0), (1, 0), (0, 1), (1, 1)] { for y in h - 2..=top { put(x + ox, y, z + oz, log, true) } }
                for i in 0..th - 3 { let r = if i < 2 { 1 + i } else { 2 + (i % 2) * 2 - (i % 4 == 3) as i32 }; disc(&mut put, x, top + 1 - i, z, r.min(4)) }
                disc(&mut put, x, top + 2, z, 1);
                put(x, top + 3, z, leaf, false);
            }
            Biome::OldBirch => {
                for y in h + 1..=top { put(x, y, z, log, true) }
                for (dy, r) in [(-3, 1), (-2, 2), (-1, 1), (0, 2), (1, 1), (2, 0)] { disc(&mut put, x, top + dy, z, r) }
            }
            // palmeira: tronco curvado e folhas caindo nas pontas
            Biome::Oasis => {
                let (lx, lz) = SIDES[(pick * 4.0) as usize % 4];
                let bend = |y: i32| if y > h + th * 2 / 3 { 1 } else { 0 };
                for y in h + 1..=top { put(x + lx * bend(y), y, z + lz * bend(y), log, true); if y == h + th * 2 / 3 { put(x + lx, y, z + lz, log, true) } }
                let (cx, cz) = (x + lx, z + lz);
                put(cx, top + 1, cz, leaf, false);
                for (dx, dz) in SIDES {
                    for k in 1..=4 { put(cx + dx * k, top + 1 - (k == 3) as i32 - 2 * (k == 4) as i32, cz + dz * k, leaf, false) }
                    put(cx + dx * 3, top, cz + dz * 3, leaf, false);
                }
                for (dx, dz) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] { put(cx + dx, top + 1, cz + dz, leaf, false); put(cx + dx * 2, top, cz + dz * 2, leaf, false) }
            }
            // árvore seca: tronco nu com dois galhos
            Biome::Badlands => {
                for y in h + 1..=top { put(x, y, z, log, true) }
                // galhos retos (peças no mesmo eixo se encostam): grosso no tronco, fino na ponta
                for i in 0..2 {
                    let (dx, dz) = SIDES[((pick * 4.0) as usize + i * 3) % 4];
                    let y = (top - 2 * i as i32).max(h + 2);
                    let axis = if dx != 0 { 0 } else { 2 };
                    for k in 1..=2 { put(x + dx * k, y, z + dz * k, branch_of(log, axis, k == 1), true) }
                }
            }
            // mangue: raízes abertas e copa baixa e cheia
            Biome::Mangrove => {
                for y in h + 3..=top { put(x, y, z, log, true) }
                for y in h + 1..h + 3 { put(x, y, z, branch_of(log, 1, true), true) }
                for (dx, dz) in SIDES {
                    let axis = if dx != 0 { 0 } else { 2 };
                    put(x + dx, h + 2, z + dz, branch_of(log, axis, false), true);
                    for y in h - 1..h + 2 { put(x + dx * 2, y, z + dz * 2, branch_of(log, 1, false), true) }
                }
                for (dy, r) in [(-1, 2), (0, 3), (1, 2), (2, 1)] { disc(&mut put, x, top + dy, z, r) }
            }
            // salgueiro: copa larga com cortinas penduradas
            _ => {
                for y in h + 1..=top { put(x, y, z, log, true) }
                for (dy, r) in [(-1, 3), (0, 3), (1, 2), (2, 1)] { disc(&mut put, x, top + dy, z, r) }
                for dx in -3..=3i32 { for dz in -3..=3i32 {
                    if dx.abs().max(dz.abs()) < 3 && dx.abs() + dz.abs() < 4 || dx * dx + dz * dz > 10 { continue }
                    let drop = (Self::noise(seed ^ 0x1110, x + dx, z + dz) * (th as f32 - 1.0)) as i32;
                    for k in 1..=drop { put(x + dx, top - 1 - k, z + dz, leaf, false) }
                } }
            }
        }
        true
    }
}
