//! World Edit: `//pos1 //pos2 //set //replace //walls //copy //paste //stack //undo`.
use crate::Game;
use rc_core::BlockPos;

const MAX: i64 = 32768;

pub const TREES: [&str; 5] = ["carvalho", "salgueiro", "palmeira", "ipe", "baoba"];
/// Blocos de uma árvore, relativos à base do tronco. Troncos vêm por último para ficarem por cima da lista.
fn tree(kind: &str) -> Option<Vec<([i32; 3], u16)>> {
    use rc_world::block::{LEAVES, LOG, WOOL0};
    let mut v = std::collections::BTreeMap::new();
    let mut ball = |v: &mut std::collections::BTreeMap<[i32; 3], u16>, c: [i32; 3], r: i32, flat: i32, id: u16| {
        for x in -r..=r { for z in -r..=r { for y in -r / flat..=r / flat { if x * x + z * z + y * y * flat * flat <= r * r + 1 { v.insert([c[0] + x, c[1] + y, c[2] + z], id); } } } }
    };
    let (height, wide) = match kind { "salgueiro" => (6, 0), "palmeira" => (8, 0), "ipe" => (6, 0), "baoba" => (9, 1), "carvalho" => (5, 0), _ => return None };
    match kind {
        "carvalho" => ball(&mut v, [0, 5, 0], 2, 1, LEAVES),
        "salgueiro" => {   // copa larga com ramos pendurados
            ball(&mut v, [0, 6, 0], 4, 2, LEAVES);
            for (x, z) in [(4, 0), (-4, 0), (0, 4), (0, -4), (3, 2), (-3, -2), (2, -3), (-2, 3)] { for y in 2..6 { v.insert([x, y, z], LEAVES); } }
        }
        "palmeira" => for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {   // quatro folhas compridas que caem
            for i in 0..=4 { v.insert([dx * i, height - (i - 2).max(0) / 1 + 1 - (i == 0) as i32, dz * i], LEAVES); }
        },
        "ipe" => { ball(&mut v, [0, 7, 0], 3, 1, WOOL0 + 4); ball(&mut v, [2, 5, 1], 2, 1, WOOL0 + 4) }   // copa toda florida
        _ => ball(&mut v, [0, 10, 0], 5, 3, LEAVES),   // baobá: tronco grosso e copa achatada
    }
    for x in -wide..=wide { for z in -wide..=wide { for y in 0..height { v.insert([x, y, z], LOG); } } }
    Some(v.into_iter().collect())
}

/// A muda vira árvore, se houver espaço para o tronco. Folhas e flores só ocupam o que está livre.
pub fn grow_sapling(w: &mut rc_world::World, at: BlockPos) -> bool {
    use rc_world::block::{is_leaves, is_plant, is_sapling, LOG, SAPLING0};
    let id = w.get(at);
    if !is_sapling(id) { return false }
    let Some(cells) = tree(TREES[(id - SAPLING0) as usize]) else { return false };
    let put = |c: [i32; 3]| BlockPos::new(at.x + c[0], at.y + c[1], at.z + c[2]);
    let free = |w: &rc_world::World, p: BlockPos| w.loaded(p) && { let o = w.get(p); o == 0 || is_leaves(o) || is_plant(o) };
    if !cells.iter().filter(|c| c.1 == LOG).all(|c| free(w, put(c.0))) { return false }
    for (c, b) in cells { let p = put(c); if free(w, p) { w.set(p, b) } }
    true
}

#[derive(Default)]
pub struct Edit { pos: [Option<BlockPos>; 2], clip: Vec<([i32; 3], u16)>, undo: Vec<Vec<(BlockPos, u16)>> }

impl Game {
    /// Os dois cantos em ordem (menor, maior).
    fn selection(&self) -> Result<([i32; 3], [i32; 3]), String> {
        let (Some(a), Some(b)) = (self.edit.pos[0], self.edit.pos[1]) else { return Err("Marque //pos1 e //pos2".into()) };
        let lo = [a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)];
        let hi = [a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)];
        if (0..3).map(|i| (hi[i] - lo[i]) as i64 + 1).product::<i64>() > MAX { return Err(format!("Seleção grande demais (máx. {MAX})")) }
        Ok((lo, hi))
    }
    fn selected(&self) -> Result<Vec<(BlockPos, u16)>, String> {
        let (lo, hi) = self.selection()?;
        let mut v = vec![];
        for x in lo[0]..=hi[0] { for y in lo[1]..=hi[1] { for z in lo[2]..=hi[2] {
            let p = BlockPos::new(x, y, z);
            if !self.world.loaded(p) { return Err("Fora do mundo carregado".into()) }
            v.push((p, self.world.get(p)));
        } } }
        Ok(v)
    }
    /// Aplica as mudanças e guarda o que havia, para o `//undo`.
    fn edit_apply(&mut self, changes: Vec<(BlockPos, u16)>) -> usize {
        let mut old = vec![];
        for (p, id) in changes {
            if !self.world.loaded(p) || self.world.get(p) == id { continue }
            old.push((p, self.world.get(p)));
            self.world.set(p, id);
        }
        let n = old.len();
        if n > 0 { self.edit.undo.push(old); if self.edit.undo.len() > 10 { self.edit.undo.remove(0); } }
        n
    }
    /// `cmd` sem as barras.
    pub(crate) fn world_edit(&mut self, cmd: &str, a: &[&str]) -> Result<String, String> {
        let block = |g: &Game, s: &str| if s == "air" { Ok(0) } else { g.blocks.id(s.strip_prefix("minecraft:").unwrap_or(s)).ok_or_else(|| format!("Bloco desconhecido: {s}")) };
        let feet = self.player.pos.map(|v| v.floor() as i32);
        Ok(match (cmd, a.len()) {
            ("pos1" | "pos2", 0) => {
                let p = BlockPos::new(feet[0], feet[1], feet[2]);
                self.edit.pos[(cmd == "pos2") as usize] = Some(p);
                format!("{cmd}: {}, {}, {}", p.x, p.y, p.z)
            }
            ("set", 1) => { let id = block(self, a[0])?; let v = self.selected()?.into_iter().map(|c| (c.0, id)).collect(); format!("{} blocos mudados", self.edit_apply(v)) }
            ("replace", 2) => { let (from, to) = (block(self, a[0])?, block(self, a[1])?); let v = self.selected()?.into_iter().filter(|c| c.1 == from).map(|c| (c.0, to)).collect(); format!("{} blocos trocados", self.edit_apply(v)) }
            ("walls", 1) => {
                let id = block(self, a[0])?;
                let (lo, hi) = self.selection()?;
                let v = self.selected()?.into_iter().filter(|c| c.0.x == lo[0] || c.0.x == hi[0] || c.0.z == lo[2] || c.0.z == hi[2]).map(|c| (c.0, id)).collect();
                format!("{} blocos nas paredes", self.edit_apply(v))
            }
            ("copy", 0) => {
                self.edit.clip = self.selected()?.into_iter().map(|(p, id)| ([p.x - feet[0], p.y - feet[1], p.z - feet[2]], id)).collect();
                format!("{} blocos copiados", self.edit.clip.len())
            }
            ("paste", 0) => {
                if self.edit.clip.is_empty() { return Err("Nada copiado".into()) }
                let v = self.edit.clip.iter().map(|&([x, y, z], id)| (BlockPos::new(feet[0] + x, feet[1] + y, feet[2] + z), id)).collect();
                format!("{} blocos colados", self.edit_apply(v))
            }
            // repete a seleção N vezes em fileira, na direção do olhar
            ("stack", 1) => {
                let n: i32 = a[0].parse().ok().filter(|n| (1..=32).contains(n)).ok_or("Use de 1 a 32")?;
                let (fx, fz) = crate::build::facing(self.player.yaw);
                let (lo, hi) = self.selection()?;
                let (w, d) = (hi[0] - lo[0] + 1, hi[2] - lo[2] + 1);
                let src = self.selected()?;
                if src.len() as i64 * n as i64 > MAX { return Err(format!("Grande demais (máx. {MAX})")) }
                let v = (1..=n).flat_map(|k| src.iter().map(move |&(p, id)| (BlockPos::new(p.x + fx * w * k, p.y, p.z + fz * d * k), id))).collect();
                format!("{} blocos repetidos", self.edit_apply(v))
            }
            // árvores fora do padrão, plantadas três blocos à frente
            ("tree", 1) => {
                let (fx, fz) = crate::build::facing(self.player.yaw);
                let cells = tree(a[0]).ok_or_else(|| format!("Tipos: {}", TREES.join(", ")))?;
                let v = cells.into_iter().filter_map(|([x, y, z], id)| {
                    let p = BlockPos::new(feet[0] + fx * 5 + x, feet[1] + y, feet[2] + fz * 5 + z);
                    (self.world.loaded(p) && self.world.get(p) == 0).then_some((p, id))
                }).collect();
                format!("{} blocos plantados", self.edit_apply(v))
            }
            ("undo", 0) => {
                let old = self.edit.undo.pop().ok_or("Nada para desfazer")?;
                let n = old.len();
                for (p, id) in old { if self.world.loaded(p) { self.world.set(p, id) } }
                format!("{n} blocos restaurados")
            }
            _ => return Err("Uso: //pos1 //pos2 //set b //replace a b //walls b //copy //paste //stack n //undo".into()),
        })
    }
}

#[cfg(test)]
mod testes {
    use crate::Game;
    #[test] fn set_e_undo() {
        let mut g = Game::new(&[]);
        let feet = g.player.pos;
        g.player.pos = [feet[0], 100.0, feet[2]];
        g.world_edit("pos1", &[]).unwrap();
        g.player.pos = [feet[0] + 2.0, 101.0, feet[2] + 2.0];
        g.world_edit("pos2", &[]).unwrap();
        let r = g.world_edit("set", &["stone"]);
        if let Ok(m) = r { assert_eq!(m, "18 blocos mudados"); assert_eq!(g.world_edit("undo", &[]).unwrap(), "18 blocos restaurados") }
    }
}

#[cfg(test)]
mod testes_arvore {
    #[test] fn todas_tem_tronco() {
        for k in super::TREES { assert!(super::tree(k).unwrap().iter().any(|c| c.0 == [0, 0, 0] && c.1 == rc_world::block::LOG), "{k}") }
    }
}

#[cfg(test)]
mod testes_muda {
    use super::*;
    #[test] fn todas_as_mudas_viram_arvore() {
        use rc_world::block::{LOG, SAPLING0};
        for k in 0..TREES.len() as u16 {
            let mut w = rc_world::World::flat(1);
            let p = BlockPos::new(8, 10, 8);
            w.set(p, SAPLING0 + k);
            assert!(grow_sapling(&mut w, p), "{}", TREES[k as usize]);
            assert_eq!(w.get(p), LOG);
        }
    }
}
