//! Vida do ambiente em voxel: borboletas, vagalumes e pássaros. Só visual (sem estado, sem rede):
//! cada bicho é função do tempo e da célula do mundo, então todos os jogadores veem o mesmo.
use crate::model::cuboid;
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::{block::*, World};

const CELL: i32 = 8;
const BIRD_CELL: i32 = 48;

fn hash(x: i32, z: i32, k: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (z as u32).wrapping_mul(0x85EB_CA6B) ^ k;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// Caixa em volta de `at`, girada por `yaw`; medidas em 1/16 de bloco.
fn part(b: &mut Batch, at: [f32; 3], yaw: (f32, f32), min: [f32; 3], max: [f32; 3], col: u32) {
    let (s, c) = yaw;
    cuboid(b, min, max, &|p| [at[0] + (p[0] * c - p[2] * s) / 16.0, at[1] + p[1] / 16.0, at[2] + (p[0] * s + p[2] * c) / 16.0], &|_, _| Some((col, 0)));
}

/// Asa que bate: sai do corpo com `span` de comprimento, levantada pelo seno de `a`.
fn wing(b: &mut Batch, at: [f32; 3], yaw: (f32, f32), side: f32, a: f32, span: f32, depth: f32, col: u32) {
    let (s, c) = yaw;
    let (fs, fc) = a.sin_cos();
    cuboid(b, [0.0, 0.0, -depth], [span, 0.25, depth], &|p| {
        let (x, y) = (side * (p[0] * fc + 0.4), p[0] * fs + p[1]);
        [at[0] + (x * c - p[2] * s) / 16.0, at[1] + y / 16.0, at[2] + (x * s + p[2] * c) / 16.0]
    }, &|_, _| Some((col, 0)));
}

/// Chão (primeiro bloco não vazio) perto da altura `y`.
fn ground(w: &World, x: i32, y: i32, z: i32) -> Option<(i32, u16)> {
    (y - 10..=y + 6).rev().map(|h| (h, w.get(BlockPos::new(x, h, z)))).find(|g| g.1 != AIR)
}

/// `t` em ticks (com fração), `day` = hora do mundo (0..24000).
pub fn batch(w: &World, eye: [f32; 3], t: f32, day: u64, rain: bool) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
    water_life(w, eye, t, &mut b);
    if rain { return b }
    let night = (13000..23000).contains(&day);
    let [ex, ey, ez] = eye;
    let (cx, cz) = ((ex.floor() as i32).div_euclid(CELL), (ez.floor() as i32).div_euclid(CELL));
    for gx in cx - 3..=cx + 3 { for gz in cz - 3..=cz + 3 {
        let h = hash(gx, gz, if night { 7 } else { 3 });
        if h % if night { 2 } else { 3 } != 0 { continue }
        let (x, z) = (gx * CELL + (h >> 4 & 7) as i32, gz * CELL + (h >> 8 & 7) as i32);
        let Some((gy, id)) = ground(w, x, ey.floor() as i32, z) else { continue };
        // só em campo: grama ou planta (nunca sobre água, telhado ou dentro de caverna)
        if !(id == GRASS || is_plant(id)) { continue }
        let ph = (h >> 12 & 255) as f32 * 0.1;
        let base = [x as f32 + 0.5, gy as f32 + 1.6, z as f32 + 0.5];
        if night {
            for k in 0..3 {
                let q = ph + k as f32 * 2.1;
                let at = [base[0] + (t * 0.017 + q).sin() * 2.5, base[1] + (t * 0.041 + q * 2.0).sin() * 0.6, base[2] + (t * 0.023 + q * 1.3).cos() * 2.5];
                if (t * 0.11 + q * 3.0).sin() > -0.2 { part(&mut b, at, (0.0, 1.0), [-0.8; 3], [0.8; 3], 0xE8FF6AFF) }
            }
        } else {
            let at = |t: f32| [base[0] + (t * 0.021 + ph).sin() * 2.0 + (t * 0.057).sin() * 0.3, base[1] - 0.3 + (t * 0.09 + ph).sin() * 0.3, base[2] + (t * 0.016 + ph).cos() * 2.0];
            let (p, n) = (at(t), at(t + 2.0));
            let yaw = (p[0] - n[0]).atan2(n[2] - p[2]).sin_cos();
            let col = [0xF2A33AFF, 0x4FA8F0FF, 0xF4E04DFF, 0xE868A8FF, 0xF2F2F2FF][(h >> 20) as usize % 5];
            part(&mut b, p, yaw, [-0.4, -0.3, -1.6], [0.4, 0.5, 1.6], 0x2A2018FF);
            for side in [-1.0, 1.0] { wing(&mut b, p, yaw, side, (t * 1.3 + ph).sin() * 1.1, 3.6, 2.2, col) }
        }
    } }
    if night { return b }
    // bandos de pássaros voando em círculos, alto
    let (bx, bz) = ((ex.floor() as i32).div_euclid(BIRD_CELL), (ez.floor() as i32).div_euclid(BIRD_CELL));
    for gx in bx - 1..=bx + 1 { for gz in bz - 1..=bz + 1 {
        let h = hash(gx, gz, 11);
        if h % 2 != 0 { continue }
        let r = 8.0 + (h >> 4 & 7) as f32;
        let alt = 96.0 + (h >> 8 & 15) as f32;
        let col = [0x2E2E34FF, 0xE8E8E8FF, 0x8A5A38FF, 0x3A6CA8FF][(h >> 14) as usize % 4];
        for k in 0..2 + (h >> 18 & 1) as i32 {
            let a = t * 0.012 + (h >> 20 & 63) as f32 * 0.1 - k as f32 * 0.22;
            let p = [(gx * BIRD_CELL + BIRD_CELL / 2) as f32 + a.cos() * (r + k as f32), alt + (a * 3.0 + k as f32).sin() * 0.7, (gz * BIRD_CELL + BIRD_CELL / 2) as f32 + a.sin() * (r + k as f32)];
            let yaw = a.sin_cos();   // tangente do círculo
            part(&mut b, p, yaw, [-1.0, -1.0, -3.0], [1.0, 1.0, 3.0], col);
            part(&mut b, p, yaw, [-0.8, -0.2, 2.6], [0.8, 1.4, 4.4], col);
            part(&mut b, p, yaw, [-0.4, 0.2, 4.4], [0.4, 0.7, 5.4], 0xF0A030FF);
            part(&mut b, p, yaw, [-0.9, -0.2, -5.0], [0.9, 0.2, -3.0], col);
            for side in [-1.0, 1.0] { wing(&mut b, p, yaw, side, (t * 0.55 + k as f32).sin() * 0.7, 7.0, 1.6, col) }
        }
    } }
    b
}

/// Cardumes e algas: só onde há água com fundo (aparecem em qualquer hora e com chuva).
thread_local!(static HARVESTED: std::cell::RefCell<std::collections::HashSet<(i32, i32)>> = Default::default());

/// Há talo de alga na célula `(gx, gz)` da grade de 4×4? Devolve a coluna.
fn stalk(gx: i32, gz: i32) -> Option<(i32, i32)> {
    let h = hash(gx, gz, 23);
    (h % 2 == 0).then_some((gx * 4 + (h >> 4 & 3) as i32, gz * 4 + (h >> 8 & 3) as i32))
}
/// Colhe o talo que o raio atravessa (até 4 blocos, dentro da água).
pub(crate) fn harvest(w: &World, eye: [f32; 3], dir: [f32; 3]) -> bool {
    for k in 1..=40 {
        let q: [i32; 3] = std::array::from_fn(|a| (eye[a] + dir[a] * k as f32 * 0.1).floor() as i32);
        let id = w.get(BlockPos::new(q[0], q[1], q[2]));
        if id != WATER { if id == 0 { continue } return false }
        let cell = (q[0].div_euclid(4), q[2].div_euclid(4));
        // o talo sai do fundo: só conta perto dele
        let near_floor = (1..=3).any(|d| w.get(BlockPos::new(q[0], q[1] - d, q[2])) != WATER);
        if near_floor && stalk(cell.0, cell.1) == Some((q[0], q[2])) && HARVESTED.with(|s| s.borrow_mut().insert((q[0], q[2]))) { return true }
    }
    false
}

fn water_life(w: &World, eye: [f32; 3], t: f32, b: &mut Batch) {
    const W: i32 = 4;
    let (cx, cy, cz) = ((eye[0].floor() as i32).div_euclid(W), eye[1].floor() as i32, (eye[2].floor() as i32).div_euclid(W));
    let at = |x, y, z| w.get(BlockPos::new(x, y, z));
    for gx in cx - 5..=cx + 5 { for gz in cz - 5..=cz + 5 {
        let h = hash(gx, gz, 23);
        let (x, z) = (gx * W + (h >> 4 & 3) as i32, gz * W + (h >> 8 & 3) as i32);
        // superfície da água perto do jogador e, abaixo dela, o fundo
        let Some(top) = (cy - 12..=cy + 4).rev().find(|&y| at(x, y, z) == WATER) else { continue };
        let Some(floor) = (top - 12..top).rev().find(|&y| at(x, y, z) != WATER) else { continue };
        let depth = top - floor;
        let ph = (h >> 12 & 255) as f32 * 0.1;
        if h % 2 == 0 {
            if HARVESTED.with(|s| s.borrow().contains(&(x, z))) { continue }
            // alga: talo de pedaços que balançam mais quanto mais alto
            let n = (depth * 3 - 1).min(4 + (h >> 20 & 3) as i32);
            for k in 0..n {
                let sway = (t * 0.05 + ph + k as f32 * 0.6).sin() * k as f32 * 0.035;
                let p = [x as f32 + 0.5 + sway, floor as f32 + 1.0 + k as f32 * 0.3, z as f32 + 0.5];
                let col = if k % 2 == 0 { 0x2E7A3CFF } else { 0x46A050FF };
                part(b, p, (0.0, 1.0), [-1.2, 0.0, -0.4], [1.2, 5.2, 0.4], col);
            }
        } else if h % 4 == 1 && depth >= 1 {
            let col = [0xF08A30FF, 0x6AA8D8FF, 0xC8C8D0FF, 0xE0C040FF][(h >> 20) as usize % 4];
            let a = t * 0.03 + ph;
            let p = [x as f32 + 0.5 + a.cos() * 0.9, top as f32 - (depth as f32 * 0.4).min(1.2) + 0.5 + (a * 2.0).sin() * 0.12, z as f32 + 0.5 + a.sin() * 0.9];
            // só nada se o ponto ainda for água
            if at(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32) != WATER { continue }
            let yaw = a.sin_cos();
            let tail = (t * 0.6 + ph).sin();
            part(b, p, yaw, [-0.8, -1.4, -2.6], [0.8, 1.4, 2.6], col);
            part(b, p, yaw, [-0.6, -0.9, 2.6], [0.6, 0.9, 3.6], col);
            part(b, p, yaw, [tail * 0.6 - 0.3, -1.6, -4.6], [tail * 0.6 + 0.3, 1.6, -2.6], col);
            part(b, p, yaw, [-0.9, 0.2, 1.6], [0.9, 0.8, 2.2], 0x101418FF);
        }
    } }
}

#[cfg(test)]
mod harvest_tests {
    use super::*;
    #[test]
    fn seaweed_is_picked_once() {
        let mut w = World::flat(1);
        let (x, z) = (0..).find_map(|g| stalk(g, 0)).unwrap();
        for y in 4..8 { w.set(BlockPos::new(x, y, z), WATER) }
        let eye = [x as f32 + 0.5, 9.0, z as f32 + 0.5];
        assert!(harvest(&w, eye, [0.0, -1.0, 0.0]) && !harvest(&w, eye, [0.0, -1.0, 0.0]));
    }
}
