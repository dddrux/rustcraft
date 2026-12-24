//! A* simples em blocos para as pessoas: contorna paredes e buracos, sobe 1, desce até 3, evita água.
use rc_core::BlockPos;
use rc_world::{block::*, Blocks, World};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

pub type Cell = [i32; 3];
const MAX_NODES: usize = 2000;

fn solid(w: &World, bl: &Blocks, [x, y, z]: Cell) -> bool { let id = w.get(BlockPos::new(x, y, z)); is_shaped(id) || bl.get(id).opaque }

/// Caminho (sem a origem) até ficar a `reach` de `goal` (x, z); se não der, até o ponto mais perto achado.
pub fn find(w: &World, bl: &Blocks, start: Cell, goal: [f32; 2], reach: f32) -> Vec<Cell> {
    let h = |c: Cell| (c[0] as f32 + 0.5 - goal[0]).hypot(c[2] as f32 + 0.5 - goal[1]);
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
        if seen.len() > MAX_NODES { break }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, y, z) = (c[0] + dx, c[1], c[2] + dz);
            let next = if free([x, y, z]) {
                // chão logo abaixo (ou queda de até 3); água sustenta
                (0..=3).map(|down| [x, y - down, z]).take_while(|&n| !solid(w, bl, n)).find(|&n| wet(n) || solid(w, bl, [x, n[1] - 1, z]))
            } else {
                Some([x, y + 1, z]).filter(|&n| solid(w, bl, [x, y, z]) && free(n) && !solid(w, bl, [c[0], c[1] + 2, c[2]]))
            };
            let Some(n) = next else { continue };
            let cost = g + if wet(n) { 50 } else { 10 };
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
