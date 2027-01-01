//! Marcos naturais de cada bioma: espigões de neve, troncos secos e pilares de terracota no deserto,
//! agulhas de rocha na savana. Tudo sai de (seed, coluna), então emenda entre chunks.
use crate::{block::*, world::{Biome, World, SEA}, Chunk};
use rc_core::BlockPos;

/// Quanto a copa/base de um marco pode passar da coluna de origem.
const R: i32 = 2;

pub(crate) fn build(seed: u32, c: &mut Chunk, bx: i32, bz: i32) {
    if World::is_flat(seed) { return }
    for x in bx - R..bx + 16 + R { for z in bz - R..bz + 16 + R {
        let n = World::noise(seed ^ 0xFEA7, x, z);
        if n >= 0.003 { continue }   // sorteio barato antes de consultar o bioma
        let bio = World::biome(seed, x, z);
        if !matches!(bio, Biome::Snow | Biome::Desert | Biome::Savanna) { continue }
        let (h, ..) = World::column(seed, x, z);
        if h <= SEA + 1 || crate::village::near(seed, x, z).is_some() { continue }
        let k = World::noise(seed ^ 0xFEA8, x, z);
        let mut set = |dx: i32, y: i32, dz: i32, id: u16| {
            let (px, pz) = (x + dx, z + dz);
            if px >= bx && px < bx + 16 && pz >= bz && pz < bz + 16 { c.set(BlockPos::new(px, h + y, pz), id) }
        };
        match bio {
            // espigão de neve que afina para cima
            Biome::Snow => {
                let top = 5 + (k * 9.0) as i32;
                for y in -1..=top {
                    let r = (R * (top - y) + top / 2) / top.max(1);
                    for dx in -r..=r { for dz in -r..=r { if dx.abs() + dz.abs() <= r { set(dx, y.max(-1), dz, SNOW) } } }
                }
                set(0, top + 1, 0, SNOW);
            }
            // tronco seco com dois galhos
            Biome::Desert if k < 0.6 => {
                let top = 2 + (k * 5.0) as i32;
                for y in 1..=top { set(0, y, 0, WOOD0 + 12) }
                set(1, top - 1, 0, crate::block::branch_of(WOOD0 + 12, 0, false));
                set(-1, top, 0, crate::block::branch_of(WOOD0 + 12, 0, false));
            }
            // agulha de rocha com faixas (terracota no deserto, pedra na savana)
            _ => {
                let top = 4 + (k * 7.0) as i32;
                let rock = |y: i32| if bio == Biome::Desert { if y % 4 == 3 { SAND } else { TERRACOTTA } } else if y % 3 == 0 { COBBLE } else { STONE };
                for y in -1..=top {
                    for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        if y <= top * (2 + dx + dz) / 4 { set(dx, y, dz, rock(y + 4)) }
                    }
                }
            }
        }
    } }
}
