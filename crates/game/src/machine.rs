//! Cana (crescimento), funil (move 1 item a cada 8 ticks) e pistão (botão direito estende/recolhe; não há redstone).
use super::*;
use crate::chest::{put, EMPTY};
use crate::inv::{Stack, MAX};
use rc_core::BlockPos;
use rc_world::block::*;

fn add(p: BlockPos, d: [i32; 3], k: i32) -> BlockPos { BlockPos::new(p.x + d[0] * k, p.y + d[1] * k, p.z + d[2] * k) }
/// Cana: sobre outra cana, ou em grama/terra/areia com água ao lado.
pub(crate) fn cane_fits(w: &World, c: BlockPos) -> bool {
    let b = BlockPos::new(c.x, c.y - 1, c.z);
    let under = w.get(b);
    under == CANE || (is_soil(under) || under == SAND) && [2, 3, 4, 5].iter().any(|&d| w.get(add(b, DIRS[d], 1)) == WATER)
}
/// Cresce o topo até 3 de altura.
pub(crate) fn grow_cane(w: &mut World, p: BlockPos) {
    let up = BlockPos::new(p.x, p.y + 1, p.z);
    let low = (1..3).filter(|&k| w.get(BlockPos::new(p.x, p.y - k, p.z)) == CANE).count();
    if w.get(up) == AIR && low < 2 { w.set(up, CANE) }
}
/// Quantas canas caem ao quebrar `p` (as que estão acima).
pub(crate) fn canes_above(w: &World, p: BlockPos) -> u8 { (1..16).take_while(|&k| w.get(BlockPos::new(p.x, p.y + k, p.z)) == CANE).count() as u8 }
/// Quebrou `id` em `p`: a outra metade do pistão estendido acompanha. true = era a cabeça (devolver o pistão).
pub(crate) fn piston_broken(w: &mut World, p: BlockPos, id: u16) -> bool {
    if is_extended(id) {
        let h = add(p, DIRS[piston_dir(id)], 1);
        if w.get(h) == HEAD0 + piston_dir(id) as u16 { w.set(h, AIR) }
    } else if is_head(id) {
        let b = add(p, DIRS[piston_dir(id)], -1);
        if w.get(b) == PISTON0 + 6 + piston_dir(id) as u16 { w.set(b, AIR); return true }
    }
    false
}
fn immovable(id: u16) -> bool { matches!(id, BEDROCK | CHEST | FURNACE | FURNACE_LIT) || is_hopper(id) || is_extended(id) || is_head(id) || is_door(id) }

impl Game {
    pub(crate) fn tick_hoppers(&mut self) {
        let mut keys: Vec<_> = self.chests.keys().copied().collect();
        keys.sort_unstable();
        for k in keys {
            let p = BlockPos::new(k.0, k.1, k.2);
            let id = self.world.get(p);
            if !is_hopper(id) || !self.world.loaded(p) { continue }
            let Some(mut own) = self.chests.get(&k).copied() else { continue };
            let d = HOPPER_DIRS[(id - HOPPER0) as usize];
            self.hopper_out(&mut own, add(p, d, 1), d[1] == -1);
            self.hopper_in(&mut own, BlockPos::new(p.x, p.y + 1, p.z));
            self.chests.insert(k, own);
        }
    }
    /// Empurra 1 item: baú/funil; fornalha por cima = entrada, pelo lado = combustível.
    fn hopper_out(&mut self, own: &mut [Stack], to: BlockPos, down: bool) {
        let Some(i) = own[..5].iter().position(|s| !s.is_empty()) else { return };
        let (id, t, key) = (own[i].id, self.world.get(to), (to.x, to.y, to.z));
        let ok = if t == CHEST { put(self.chests.entry(key).or_insert(EMPTY), id) }
        else if is_hopper(t) { put(&mut self.chests.entry(key).or_insert(EMPTY)[..5], id) }
        else if t == FURNACE || t == FURNACE_LIT {
            let fits = if down { crate::furnace::result(id).is_some() } else { crate::furnace::fuel(id) > 0 };
            let s = &mut self.furnaces.entry(key).or_default().s[if down { 0 } else { 1 }];
            let ok = fits && (s.is_empty() || s.id == id && s.n < MAX);
            if ok { *s = Stack { id, n: if s.is_empty() { 1 } else { s.n + 1 }, wear: 0 } }
            ok
        } else { false };
        if ok { own[i].n -= 1; if own[i].n == 0 { own[i] = Stack::default() } }
    }
    /// Puxa 1 item do baú/funil/saída da fornalha acima, ou recolhe o que caiu em cima.
    fn hopper_in(&mut self, own: &mut [Stack], from: BlockPos) {
        let (t, key) = (self.world.get(from), (from.x, from.y, from.z));
        let src = if t == CHEST || is_hopper(t) { self.chests.get_mut(&key).map(|c| &mut c[..]) }
        else if t == FURNACE || t == FURNACE_LIT { self.furnaces.get_mut(&key).map(|f| &mut f.s[2..3]) } else { None };
        if let Some(src) = src {
            for s in src.iter_mut().filter(|s| !s.is_empty()) {
                if crate::chest::put_worn(&mut own[..5], s.id, s.wear) { s.n -= 1; if s.n == 0 { *s = Stack::default() } return }
            }
        }
        // item no chão: dentro da boca ou logo acima
        let over = |d: &[f32; 3]| d[0].floor() as i32 == from.x && d[2].floor() as i32 == from.z && d[1] > from.y as f32 - 0.5 && d[1] < from.y as f32 + 0.6;
        let Some(i) = self.drops.iter().position(|d| over(&d.pos) && d.item != XP_ORB) else { return };
        let item = self.drops[i].item;
        if !crate::chest::put_worn(&mut own[..5], item, self.drops[i].wear) { return }
        if self.drops[i].n > 1 { self.drops[i].n -= 1 } else { self.remove_drop(i) }
    }
    /// Estende (empurrando até 12 blocos) ou recolhe. false = travado.
    pub fn toggle_piston(&mut self, p: BlockPos) -> bool {
        let id = self.world.get(p);
        if !is_piston(id) { return false }
        let f = piston_dir(id);
        let d = DIRS[f];
        if is_extended(id) {
            let h = add(p, d, 1);
            if self.world.get(h) == HEAD0 + f as u16 { self.world.set(h, AIR) }
            self.world.set(p, id - 6);
            return true
        }
        let mut line = vec![];
        loop {
            let q = add(p, d, line.len() as i32 + 1);
            if !(1..255).contains(&q.y) || !self.world.loaded(q) { return false }
            let t = self.world.get(q);
            if t == AIR || t == WATER || is_plant(t) || is_torch(t) { break }
            if immovable(t) || line.len() == 12 { return false }
            line.push(t);
        }
        let end = add(p, d, line.len() as i32 + 1);
        let broke = self.world.get(end);
        if is_plant(broke) || is_torch(broke) {
            let n = if broke == CANE { 1 + crate::machine::canes_above(&self.world, end) } else { 1 };
            let drop = if is_crop(broke) { Some(crop_drop(broke)) } else if broke == TALL_GRASS { None } else { crate::inv::drop_of(broke) };
            self.world.set(end, AIR);
            crate::player::unsupported(&mut self.world, end);
            if let Some(drop) = drop { self.spawn(drop, [end.x as f32 + 0.5, end.y as f32 + 0.3, end.z as f32 + 0.5], [0.0; 2], 10, n) }
        }
        for (i, &t) in line.iter().enumerate().rev() { self.world.set(add(p, d, i as i32 + 2), t) }
        self.world.set(add(p, d, 1), HEAD0 + f as u16);
        self.world.set(p, id + 6);
        // o que ficou no caminho sobe junto do bloco: o jogador é empurrado
        let me = self.player.pos;
        let hit = (1..=line.len() as i32 + 1).any(|k| { let c = add(p, d, k); me[0] + 0.3 > c.x as f32 && me[0] - 0.3 < c.x as f32 + 1.0 && me[2] + 0.3 > c.z as f32 && me[2] - 0.3 < c.z as f32 + 1.0 && me[1] + 1.8 > c.y as f32 && me[1] < c.y as f32 + 1.0 });
        if hit { for a in 0..3 { self.player.pos[a] += d[a] as f32; self.player.prev[a] += d[a] as f32; self.player.cam[a] += d[a] as f32 } }
        true
    }
}
