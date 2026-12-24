//! Quebrar um tronco leva a árvore dali para cima, bloco a bloco em efeito dominó (ela não tomba).
use rc_core::BlockPos;
use rc_world::{block::*, World};
use std::collections::{HashSet, VecDeque};

fn ground(id: u16) -> bool { matches!(id, GRASS | DIRT | SNOW) }
fn at(p: BlockPos, x: i32, y: i32, z: i32) -> BlockPos { BlockPos::new(p.x + x, p.y + y, p.z + z) }
const FACES: [(i32, i32, i32); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

/// Tronco de outra árvore: coluna que desce até o chão fora do pé 2x2 desta.
fn other_trunk(w: &World, base: BlockPos, mut p: BlockPos) -> bool {
    if (p.x - base.x).abs() <= 1 && (p.z - base.z).abs() <= 1 { return false }
    while is_log(w.get(p)) { p.y -= 1 }
    ground(w.get(p))
}

/// Chamar antes de tirar `base`. Devolve o que some junto (troncos e folhas dali para cima) e em quantos ticks,
/// sem mexer no mundo. Vazio se não for tronco em pé de árvore natural (galho deitado, sem folhas, ou junto de tábuas).
pub fn fell(w: &World, base: BlockPos) -> Vec<(u32, BlockPos, u16)> {
    let id = w.get(base);
    if !is_log(id) || log_axis(id) != 1 { return Vec::new() }
    let (species, leaf) = (log_base(id), leaves_of(log_base(id)));
    let (mut seen, mut logs, mut natural) = (HashSet::from([base]), vec![base], false);
    let mut i = 0;
    while i < logs.len() && logs.len() < 256 {
        let p = logs[i];
        i += 1;
        for (x, y, z) in FACES { let n = w.get(at(p, x, y, z)); natural |= n == leaf; if is_planks(n) { return Vec::new() } }
        for x in -1..=1 { for y in -1..=1 { for z in -1..=1 {
            let q = at(p, x, y, z);
            let n = w.get(q);
            if q.y < base.y || (q.x - base.x).abs() > 6 || (q.z - base.z).abs() > 6 || !is_log(n) || log_base(n) != species { continue }
            if seen.insert(q) && !other_trunk(w, base, q) { logs.push(q) }
        } } }
    }
    if !natural { return Vec::new() }
    let gone: HashSet<BlockPos> = logs.iter().copied().collect();
    // folhas ligadas à copa; ficam as que estão tão perto ou mais de um tronco que continua em pé
    let mut queue: VecDeque<(BlockPos, u8)> = logs.iter().map(|&p| (p, 0)).collect();
    let mut leaves = Vec::new();
    while let Some((p, d)) = queue.pop_front() {
        for (x, y, z) in FACES {
            let q = at(p, x, y, z);
            if d < 6 && q.y >= base.y && w.get(q) == leaf && seen.insert(q) { queue.push_back((q, d + 1)); leaves.push(q) }
        }
    }
    let stump = |q: BlockPos| q.y < base.y && (q.x - base.x).abs() <= 1 && (q.z - base.z).abs() <= 1;   // toco que sobra
    let dist = |a: BlockPos, b: BlockPos| (a.x - b.x).abs().max((a.y - b.y).abs()).max((a.z - b.z).abs());
    let cut: Vec<BlockPos> = leaves.into_iter().filter(|&l| {
        let mine = logs.iter().map(|&p| dist(l, p)).min().unwrap_or(0);
        !(-mine..=mine).any(|x| (-mine..=mine).any(|y| (-mine..=mine).any(|z| { let q = at(l, x, y, z); is_log(w.get(q)) && !gone.contains(&q) && !stump(q) })))
    }).collect();
    // onda: quanto mais longe do corte, mais tarde; as folhas vêm logo atrás
    let when = |p: BlockPos| 2 + 2 * ((p.y - base.y) + (p.x - base.x).abs().max((p.z - base.z).abs())) as u32;
    logs[1..].iter().map(|&p| (when(p), p, w.get(p))).chain(cut.into_iter().map(|p| (when(p) + 4, p, leaf))).collect()
}
