//! Vilas prontas do gerador: terreno nivelado, casas 5x5 (porta virada para a rua, meio livre), praça com poço, ruas, postes e hortas.
use crate::{block::*, Biome, Chunk, World};
use crate::world::SEA;
use rc_core::BlockPos;
use std::{cell::RefCell, collections::HashMap};

pub const CELL: i32 = 224;
/// Raio nivelado e raio onde o terreno volta ao natural.
const FLAT: f32 = 23.0;
const EDGE: f32 = 34.0;
/// Cantos das casas em relação ao centro.
pub const HOUSES: [(i32, i32); 14] = [(-15, -13), (-8, -14), (4, -14), (11, -13), (-22, 3), (18, 3), (-15, 9), (-7, 11), (3, 11), (11, 9), (-22, -7), (18, -7), (-9, 18), (5, 18)];

/// Construções especiais (índice em `HOUSES`), na mesma planta 5x5.
pub const CHURCH: usize = 2;
pub const FORGE: usize = 5;
pub const BARN: usize = 7;
/// Ofício (`Person::trade`) de quem mora na construção especial: guarda, minerador, lavrador.
pub fn trade_of(i: usize) -> Option<u32> { match i { CHURCH => Some(2), FORGE => Some(4), BARN => Some(3), _ => None } }

/// Casas ao norte da rua principal têm a porta em +z.
fn faces_south(hz: i32) -> bool { hz < -2 }

/// Centro (x, chão, z) da vila da célula, se houver.
pub fn village_at(seed: u32, gx: i32, gz: i32) -> Option<(i32, i32, i32)> {
    if World::is_flat(seed) { return None }
    type Memo = HashMap<(u32, i32, i32), Option<(i32, i32, i32)>>;
    thread_local! { static MEMO: RefCell<Memo> = RefCell::default(); }
    if let Some(v) = MEMO.with(|m| m.borrow().get(&(seed, gx, gz)).copied()) { return v }
    let v = (0..4).find_map(|t| {
        let at = |k: u32| 40 + (World::noise(seed ^ k ^ (t << 8), gx, gz) * (CELL - 80) as f32) as i32;
        let (x, z) = (gx * CELL + at(0x7111), gz * CELL + at(0x7112));
        if matches!(World::biome(seed, x, z), Biome::Mountains | Biome::Swamp | Biome::Jungle | Biome::Desert | Biome::Shards | Biome::Mangrove | Biome::Badlands | Biome::Oasis) { return None }
        let h = World::raw_height(seed, x, z);
        let ok = |dx: i32, dz: i32| { let y = World::raw_height(seed, x + dx, z + dz); y > SEA && (y - h).abs() <= 5 };
        (h > SEA + 1 && h < 100 && [(18, 0), (-18, 0), (0, 18), (0, -18), (13, 13), (-13, -13), (13, -13), (-13, 13)].iter().all(|&(a, b)| ok(a, b))).then_some((x, h, z))
    });
    MEMO.with(|m| { let mut m = m.borrow_mut(); if m.len() > 4096 { m.clear() } m.insert((seed, gx, gz), v) });
    v
}
/// Vila cuja área alcança a coluna, com a distância (quadrada: maior eixo) até o centro.
pub fn near(seed: u32, x: i32, z: i32) -> Option<((i32, i32, i32), f32)> {
    let v = village_at(seed, x.div_euclid(CELL), z.div_euclid(CELL))?;
    let d = (x - v.0).abs().max((z - v.2).abs()) as f32;
    (d < EDGE).then_some((v, d))
}
pub(crate) fn level(seed: u32, x: i32, z: i32, h: i32) -> i32 {
    let Some((v, d)) = near(seed, x, z) else { return h };
    let k = ((d - FLAT) / (EDGE - FLAT)).clamp(0.0, 1.0);
    (v.1 as f32 + (h - v.1) as f32 * k).round() as i32
}

pub(crate) fn build(seed: u32, c: &mut Chunk, bx: i32, bz: i32) {
    for gx in (bx - 40).div_euclid(CELL)..=(bx + 55).div_euclid(CELL) { for gz in (bz - 40).div_euclid(CELL)..=(bz + 55).div_euclid(CELL) {
        let Some((vx, h, vz)) = village_at(seed, gx, gz) else { continue };
        if vx + 24 < bx || vx - 24 > bx + 15 || vz + 24 < bz || vz - 24 > bz + 15 { continue }
        let mut set = |dx: i32, y: i32, dz: i32, id: u16| {
            let (x, z) = (vx + dx, vz + dz);
            if x >= bx && x < bx + 16 && z >= bz && z < bz + 16 { c.set(BlockPos::new(x, h + y, z), id) }
        };
        // ruas: cruz central de 3 blocos e o caminho de cada porta
        for i in -17..=17 { for w in -1..=1 { set(w, 0, i, GRAVEL); set(i, 0, w, GRAVEL); set(i, 1, w, AIR); set(w, 1, i, AIR) } }
        for (hx, hz) in HOUSES {
            // casas ao norte abrem para +z, as demais para -z: toda porta olha para o centro
            let (door, front, row) = if faces_south(hz) { (hx + 2, hz + 5, hz + 6) } else { (hx + 2, hz - 1, hz - 2) };
            set(door, 0, front, GRAVEL); set(door, 1, front, AIR);
            for x in door.min(0)..=door.max(0) { set(x, 0, row, GRAVEL); set(x, 1, row, AIR) }
            for z in row.min(0)..=row.max(0) { set(0, 0, z, GRAVEL) }
        }
        // hortas com canal de água no meio
        for (fx, fz) in [(-9, 3), (5, 3), (-9, -6), (5, -6)] {
            for x in 0..5 { for z in 0..4 {
                let edge = x == 0 || x == 4;
                set(fx + x, 0, fz + z, if x == 2 { WATER } else if edge { LOG } else { FARMLAND });
                set(fx + x, 1, fz + z, if x == 1 || x == 3 { if fx < 0 { CROP_RIPE } else { CARROT_RIPE } } else { AIR });
            } }
        }
        // praça: piso em volta do poço, borda de pedregulho e bancos virados para ele
        for x in -4i32..=4 { for z in -4i32..=4 { set(x, 0, z, if x.abs() == 4 || z.abs() == 4 { COBBLE } else { GRAVEL }); set(x, 1, z, AIR) } }
        for z in [-1, 1] { set(-3, 1, z, CHAIR0 + 1); set(3, 1, z, CHAIR0) }
        // poço
        for x in -1..=1 { for z in -1..=1 {
            let (mid, corner) = (x == 0 && z == 0, x != 0 && z != 0);
            set(x, 0, z, if mid { WATER } else { COBBLE });
            set(x, 1, z, if mid { AIR } else { STONE_BRICK });
            for y in 2..=3 { set(x, y, z, if corner { WOOD0 + 16 } else { AIR }) }
            set(x, 4, z, SLAB0 + 12);
        } }
        // postes de luz e canteiros nas esquinas
        for (lx, lz) in [(2, 7), (-2, 7), (2, -10), (-2, -10), (10, 2), (-10, 2), (17, -2), (-17, 2)] {
            for y in 1..=3 { set(lx, y, lz, WOOD0 + 16) }
            set(lx, 4, lz, GLOWSTONE);
        }
        for (i, (hx, hz)) in HOUSES.into_iter().enumerate() {
            let pick = (World::noise(seed ^ 0x7113, vx + hx, vz + hz) * 997.0) as u16;
            let wall = match i { CHURCH => STONE_BRICK, FORGE => COBBLE, BARN => BRICK, _ => [PLANKS, WOOD0 + 3, WOOD0 + 7, STONE_BRICK][pick as usize % 4] };
            let post = [LOG, WOOD0, WOOD0 + 16][(pick / 4) as usize % 3];
            let m = [1u16, 5, 3, 4, 7, 0][(pick / 12 + i as u16) as usize % 6]; // material do telhado (ordem de STAIR_MATS)
            let (stair, slab) = (STAIR0 + m * 8, SLAB0 + if m == 7 { 16 } else { m * 2 });
            // formas diferentes: térrea ou alta, telhado de duas águas ou terraço com mureta
            let shape = match i { CHURCH | BARN => 1, FORGE => 2, _ => (pick / 7) % 4 };
            let (top, flat) = (if shape == 1 || shape == 3 { 4 } else { 3 }, shape >= 2);
            let back = faces_south(hz);
            let mz = |z: i32| if back { 4 - z } else { z };   // espelha porta e móveis
            for x in 0..5 { for z in 0..5 {
                let edge = x == 0 || x == 4 || z == 0 || z == 4;
                set(hx + x, 0, hz + z, if edge { COBBLE } else { PLANKS });
                for y in 1..=8 { set(hx + x, y, hz + z, AIR) }
                if !edge { continue }
                let corner = (x == 0 || x == 4) && (z == 0 || z == 4);
                for y in 1..=top {
                    let door = x == 2 && z == mz(0) && y < 3;
                    let window = (y == 2 || top == 4 && y == 3) && ((z == 4 && (x == 1 || x == 3)) || ((x == 0 || x == 4) && z == 2) || (z == 0 && (x == 1 || x == 3)));
                    if !door && !window { set(hx + x, y, hz + z, if corner { post } else if y == 1 { COBBLE } else { wall }) }
                }
            } }
            if flat {
                for x in 0..5 { for z in 0..5 {
                    let edge = x == 0 || x == 4 || z == 0 || z == 4;
                    set(hx + x, top + 1, hz + z, if edge { wall } else { PLANKS });
                    if edge && (x + z) % 2 == 0 { set(hx + x, top + 2, hz + z, slab) }
                } }
            } else {
            // telhado de duas águas com beiral
            for y in top + 1..top + 5 {
                let k = y - top - 1;   // degrau do telhado
                for z in [0, 4] { for x in k..=4 - k { set(hx + x, y, hz + z, wall) } }
                for z in -1..6 {
                    if k == 3 { set(hx + 2, y, hz + z, slab) } else { set(hx + k - 1, y, hz + z, stair); set(hx + 5 - k, y, hz + z, stair + 1) }
                }
            }
            }
            if i == BARN {
                // celeiro: portão largo sempre aberto, baú e fardos de trigo ao fundo
                for x in 1..=3 { for y in 1..=2 { set(hx + x, y, hz + mz(0), AIR) } }
                set(hx + 1, 1, hz + mz(3), CHEST);
                set(hx + 3, 1, hz + mz(3), PLANKS);
                set(hx + 1, 3, hz + mz(1), TORCH);
            } else {
                // porta (fechada, do lado da rua)
                let side = if back { 2 } else { 3 };
                set(hx + 2, 1, hz + mz(0), DOOR0 + side);
                set(hx + 2, 2, hz + mz(0), DOOR0 + 8 + side);
                set(hx + 1, 1, hz + mz(1), TORCH);
                set(hx + 1, 1, hz + mz(3), SOFA0 + if back { 3 } else { 2 });
                set(hx + 2, 1, hz + mz(3), TABLE);
                set(hx + 3, 1, hz + mz(3), CHAIR0);
                // canteiros na frente
                for (k, x) in [0, 4].into_iter().enumerate() {
                    set(hx + x, 0, hz + mz(-1), GRASS);
                    set(hx + x, 1, hz + mz(-1), FLOWER0 + (pick + k as u16 * 3) % FLOWERS_N);
                }
            }
            match i {
                CHURCH => {
                    // torre do sino sobre a entrada, com agulha e luz no alto
                    for y in top + 3..=top + 8 { for x in 1..=3 { for z in 0..3 {
                        let (rim, corner) = (x != 2 || z != 1, x != 2 && z != 1);
                        if rim && (y < top + 6 || corner) { set(hx + x, y, hz + mz(z), STONE_BRICK) }
                    } } }
                    set(hx + 2, top + 7, hz + mz(1), GLOWSTONE);
                    for x in 1..=3 { for z in 0..3 { set(hx + x, top + 9, hz + mz(z), slab) } }
                    for y in top + 9..=top + 11 { set(hx + 2, y, hz + mz(1), STONE_BRICK) }
                }
                FORGE => {
                    // ferraria: fornalha, brasa no chão e chaminé alta
                    set(hx + 3, 1, hz + mz(1), FURNACE);
                    set(hx + 3, 0, hz + mz(2), MAGMA);
                    for y in 1..=top + 4 { set(hx + 4, y, hz + mz(4), if y > top + 2 { BRICK } else { COBBLE }) }
                }
                _ => {}
            }
        }
    } }
}
