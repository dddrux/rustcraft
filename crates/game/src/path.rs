//! A* simples em blocos para as pessoas: contorna paredes e buracos, sobe 1, desce até 3, evita água.
use rc_core::BlockPos;
use rc_world::{block::*, Blocks, World};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

pub type Cell = [i32; 3];
const MAX_NODES: usize = 2000;

fn solid(w: &World, bl: &Blocks, [x, y, z]: Cell) -> bool { let id = w.get(BlockPos::new(x, y, z)); (is_shaped(id) || bl.get(id).opaque) && !is_leaves(id) && !is_door(id) }   // porta: a pessoa abre

/// Dá para ir em linha reta (mesmo nível, chão firme, nada no corpo)? Evita andar em "escadinha".
pub fn straight(w: &World, bl: &Blocks, from: [f32; 3], to: Cell) -> bool {
    let y = (from[1] + 0.1).floor() as i32;
    if y != to[1] { return false }
    let (dx, dz) = (to[0] as f32 + 0.5 - from[0], to[2] as f32 + 0.5 - from[2]);
    let n = (dx.hypot(dz) / 0.2).ceil().max(1.0) as i32;
    (1..=n).all(|i| {
        let (x, z) = (from[0] + dx * i as f32 / n as f32, from[2] + dz * i as f32 / n as f32);
        [(-0.35, -0.35), (0.35, -0.35), (-0.35, 0.35), (0.35, 0.35)].iter().all(|&(a, b)| {
            let c = [(x + a).floor() as i32, y, (z + b).floor() as i32];
            let at = |h: i32| w.get(BlockPos::new(c[0], h, c[2]));
            let open = |h: i32| !solid(w, bl, [c[0], h, c[2]]) && !is_leaves(at(h)) && at(h) != WATER;
            open(y) && open(y + 1) && !is_door(at(y)) && solid(w, bl, [c[0], y - 1, c[2]])
        })
    })
}

/// Há na frente um degrau de 1 bloco que dá para pular? Parede alta (ou teto baixo) devolve falso.
pub fn hop(w: &World, bl: &Blocks, pos: [f32; 3], yaw: f32) -> bool {
    let (dx, dz, y) = (-yaw.sin(), yaw.cos(), (pos[1] + 0.1).floor() as i32);
    let blocks = |x: f32, h: i32, z: f32| { let c = [x.floor() as i32, h, z.floor() as i32]; solid(w, bl, c) || is_leaves(w.get(BlockPos::new(c[0], c[1], c[2]))) };
    let ahead = [-0.28, 0.0, 0.28].map(|s| (pos[0] + dx * 0.6 - dz * s, pos[2] + dz * 0.6 + dx * s));
    !blocks(pos[0], y + 2, pos[2]) && ahead.iter().any(|&(x, z)| blocks(x, y, z) && !blocks(x, y + 1, z) && !blocks(x, y + 2, z))
}

/// Parede alta logo à frente (2 blocos ou mais): pular de cara nela não adianta.
pub fn wall(w: &World, bl: &Blocks, pos: [f32; 3], yaw: f32) -> bool {
    let (x, y, z) = ((pos[0] - yaw.sin() * 0.6).floor() as i32, (pos[1] + 0.1).floor() as i32, (pos[2] + yaw.cos() * 0.6).floor() as i32);
    solid(w, bl, [x, y, z]) && (solid(w, bl, [x, y + 1, z]) || solid(w, bl, [x, y + 2, z]))
}

/// Caminho (sem a origem) até ficar a `reach` de `goal` (x, z); se não der, até o ponto mais perto achado.
pub fn find(w: &World, bl: &Blocks, start: Cell, goal: [f32; 2], reach: f32) -> Vec<Cell> {
    find_within(MAX_NODES, w, bl, start, goal, reach)
}
/// `find` com limite próprio de células visitadas (zumbis procuram mais longe).
pub fn find_within(max: usize, w: &World, bl: &Blocks, start: Cell, goal: [f32; 2], reach: f32) -> Vec<Cell> {
    let h = |c: Cell| (c[0] as f32 + 0.5 - goal[0]).hypot(c[2] as f32 + 0.5 - goal[1]);
    let leaf = |[x, y, z]: Cell| is_leaves(w.get(BlockPos::new(x, y, z)));
    let hard = |c: Cell| solid(w, bl, c) || leaf(c);   // folha sustenta, mas dá para quebrar e passar
    let wet = |[x, y, z]: Cell| w.get(BlockPos::new(x, y, z)) == WATER;
    let free = |c: Cell| !solid(w, bl, c) && !solid(w, bl, [c[0], c[1] + 1, c[2]]);
    let mut open = BinaryHeap::from([Reverse(((h(start) * 10.0) as u32, 0u32, start))]);
    let mut seen: HashMap<Cell, (u32, Cell)> = HashMap::from([(start, (0, start))]);
    let mut best = (h(start), start);
    while let Some(Reverse((_, g, c))) = open.pop() {
        if g > seen[&c].0 { continue }
        let d = h(c);
        if d < best.0 { best = (d, c) }
        if d <= reach { best = (d, c); break }
        if seen.len() > max { break }
        // (0, 0) = cavar a folha sob os pés (preso em cima da copa)
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)] {
            let (x, y, z) = (c[0] + dx, c[1], c[2] + dz);
            let next = if (dx, dz) == (0, 0) {
                Some([x, y - 1, z]).filter(|&n| leaf(n) && hard([x, y - 2, z]))
            } else if free([x, y, z]) {
                // chão logo abaixo (ou queda de até 3); água sustenta
                (0..=3).map(|down| [x, y - down, z]).take_while(|&n| !solid(w, bl, n)).find(|&n| wet(n) || hard([x, n[1] - 1, z]))
            } else {
                Some([x, y + 1, z]).filter(|&n| hard([x, y, z]) && !is_furniture(w.get(BlockPos::new(x, y, z))) && free(n) && !solid(w, bl, [c[0], c[1] + 2, c[2]]))
            };
            let Some(n) = next else { continue };
            let cost = g + if wet(n) { 50 } else { 10 } + 30 * (leaf(n) as u32 + leaf([n[0], n[1] + 1, n[2]]) as u32);
            if seen.get(&n).is_none_or(|s| cost < s.0) {
                seen.insert(n, (cost, c));
                open.push(Reverse((cost + (h(n) * 10.0) as u32, cost, n)));
            }
        }
    }
    let (mut at, mut path) = (best.1, vec![]);
    while at != start { path.push(at); at = seen[&at].1 }
    path.reverse();
    path
}
