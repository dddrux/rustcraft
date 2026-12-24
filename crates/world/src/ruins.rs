//! Ruínas modernas: quarteirões raros de prédios e casas destruídos, com musgo (folhas).
//! Tudo sai de (seed, coluna), então emenda entre chunks sem depender de vizinhos.
use crate::{block::*, world::{World, SEA}, Chunk};
use rc_core::BlockPos;

const CELL: i32 = 192;   // no máximo uma cidade por célula
const LOT: i32 = 13;     // lote: 9 de construção + 4 de rua
const LOTS: i32 = 4;

impl World {
    /// Canto da cidade da célula, se houver.
    pub fn ruin_origin(seed: u32, cx: i32, cz: i32) -> Option<(i32, i32)> {
        let r = |k: u32| Self::noise(seed ^ k, cx, cz);
        let span = (CELL - LOT * LOTS) as f32;
        (r(0x1C17) < 0.35).then(|| (cx * CELL + (r(0x1C18) * span) as i32, cz * CELL + (r(0x1C19) * span) as i32))
    }
    pub(crate) fn ruins(seed: u32, c: &mut Chunk, x: i32, z: i32) {
        let Some((ox, oz)) = Self::ruin_origin(seed, x.div_euclid(CELL), z.div_euclid(CELL)) else { return };
        let (dx, dz) = (x - ox, z - oz);
        if !(0..LOT * LOTS).contains(&dx) || !(0..LOT * LOTS).contains(&dz) { return }
        let (lx, lz, u, v) = (dx / LOT, dz / LOT, dx % LOT, dz % LOT);
        let (mx, mz) = (ox + lx * LOT + 4, oz + lz * LOT + 4);
        let base = Self::column(seed, mx, mz).0;
        if base <= SEA { return }
        let h = Self::column(seed, x, z).0;
        let n = |k: u32, y: i32| Self::noise3(seed ^ k, x, y, z);
        let mut set = |y: i32, id: u16| c.set(BlockPos::new(x, y, z), id);
        if u > 8 || v > 8 {   // rua rachada
            if h > SEA { set(h, if n(0x51, 0) < 0.25 { LEAVES } else if n(0x52, 0) < 0.5 { GRAVEL } else { COBBLE }); for y in h + 1..h + 25 { set(y, AIR) } }
            return;
        }
        for y in h + 1..base { set(y, COBBLE) }             // fundação
        for y in base + 1..=(h.max(base) + 24) { set(y, AIR) }   // limpa morro e árvores
        set(base, if n(0x53, 0) < 0.3 { LEAVES } else { STONE_BRICK });
        if lx == 0 && lz == 0 {   // praça: o quadrado partido (a lua), sem um canto
            let ring = (2..=6).contains(&u) && (2..=6).contains(&v) && (u == 2 || u == 6 || v == 2 || v == 6);
            if ring && !(u > 4 && v > 4) { set(base, SNOW) }
            return;
        }
        let kind = Self::noise(seed ^ 0x54, mx, mz);
        let (mat, top) = if kind < 0.5 { (STONE_BRICK, 13) } else { (BRICK, 5) };   // prédio ou casa
        let edge = u == 0 || u == 8 || v == 0 || v == 8;
        // parede quebrada: altura varia em blocos grandes, um lado inteiro desaba
        let broken = Self::noise3(seed ^ 0x55, x.div_euclid(3), 0, z.div_euclid(3));
        let wall = ((top as f32) * (0.25 + broken * 0.75) - (u + v) as f32 * 0.25) as i32 + (n(0x56, 0) * 2.0) as i32;
        for k in 1..=wall.clamp(0, top) {
            let window = k % 4 >= 2 && (u % 4 == 2 || v % 4 == 2);
            if edge && !window && n(0x57, k) > 0.08 { set(base + k, if n(0x58, k) < 0.18 { LEAVES } else if n(0x59, k) < 0.25 { COBBLE } else { mat }) }
            else if !edge && k % 4 == 0 && n(0x5A, k) < 0.55 { set(base + k, if n(0x5B, k) < 0.2 { LEAVES } else { STONE }) }   // laje de andar furada
        }
        if !edge && n(0x5C, 1) < 0.18 { set(base + 1, if n(0x5D, 1) < 0.5 { COBBLE } else { LEAVES }) }   // entulho
    }
}
