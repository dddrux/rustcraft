//! Baús e funis: 27 slots (o funil usa 5), tela, conteúdo derrubado ao quebrar e `chests.txt`. O conteúdo é local (não vai pela rede).
use super::*;
use crate::inv::{max_of, Stack, CH, CHN};
use rc_core::BlockPos;
use rc_world::block::{is_hopper, CHEST};

pub type Slots = [Stack; CHN];
pub const EMPTY: Slots = [Stack { id: 0, n: 0, wear: 0 }; CHN];
/// Guarda 1 item (completa pilha igual, depois vazio). false = não coube.
pub(crate) fn put(s: &mut [Stack], id: u16) -> bool { put_worn(s, id, 0) }
pub(crate) fn put_worn(s: &mut [Stack], id: u16, wear: u16) -> bool {
    let k = s.iter().position(|t| !t.is_empty() && t.id == id && t.n < max_of(id)).or_else(|| s.iter().position(|t| t.is_empty()));
    let Some(k) = k else { return false };
    s[k] = Stack { id, n: if s[k].is_empty() { 1 } else { s[k].n + 1 }, wear };
    true
}

impl Game {
    pub(crate) fn open_chest(&mut self, p: BlockPos) {
        let c = *self.chests.entry((p.x, p.y, p.z)).or_insert(EMPTY);
        let hopper = is_hopper(self.world.get(p));
        self.set_inv(true);
        self.table = if hopper { 4 } else { 3 };
        self.chest = Some(p);
        let inv = &mut self.player.hotbar.inv;
        inv.open = if hopper { 5 } else { CHN };
        inv.s[CH..CH + CHN].copy_from_slice(&c);
    }
    /// Devolve os slots da tela aberta para o baú.
    fn store_chest(&mut self) {
        let Some(p) = self.chest else { return };
        if let Some(c) = self.chests.get_mut(&(p.x, p.y, p.z)) { c.copy_from_slice(&self.player.hotbar.inv.s[CH..CH + CHN]) }
    }
    pub(crate) fn close_chest(&mut self) {
        self.store_chest();
        self.chest = None;
        let inv = &mut self.player.hotbar.inv;
        inv.open = 0; inv.s[CH..CH + CHN].fill(Stack::default());
    }
    /// Recebe o que os mineradores entregaram, roda os funis e derruba o conteúdo de baús quebrados.
    pub(crate) fn tick_chests(&mut self) {
        self.store_chest();
        self.store_furnace();
        for p in &mut self.people {
            if p.deposit.is_empty() { continue }
            let Some(c) = p.site else { continue };
            let q = crate::people::Person::chest(c);
            let chest = self.chests.entry((q.x, q.y, q.z)).or_insert(EMPTY);
            for d in &mut p.deposit { while d.1 > 0 && put(chest, d.0) { d.1 -= 1 } }
            p.deposit.retain(|d| d.1 > 0);
        }
        for p in std::mem::take(&mut self.player.placed_hoppers) { self.chests.entry((p.x, p.y, p.z)).or_insert(EMPTY); }
        if self.ticks % 8 == 0 && !self.guest() { self.tick_hoppers() }
        let broken: Vec<_> = self.chests.keys().copied().filter(|&(x, y, z)| { let p = BlockPos::new(x, y, z); let id = self.world.get(p); self.world.loaded(p) && id != CHEST && !is_hopper(id) }).collect();
        for k in broken {
            if self.chest.is_some_and(|p| (p.x, p.y, p.z) == k) { self.set_inv(false) }
            for s in self.chests.remove(&k).unwrap_or(EMPTY) {
                if !s.is_empty() { self.spawn_worn(s.id, [k.0 as f32 + 0.5, k.1 as f32 + 0.3, k.2 as f32 + 0.5], [0.05, 0.05], 10, s.n, s.wear) }
            }
        }
        if let Some(c) = self.chest.and_then(|p| self.chests.get(&(p.x, p.y, p.z))) { self.player.hotbar.inv.s[CH..CH + CHN].copy_from_slice(c) }
        if let Some(f) = self.furnace.and_then(|p| self.furnaces.get(&(p.x, p.y, p.z))) { self.player.hotbar.inv.s[crate::inv::FIN..crate::inv::FIN + 3].copy_from_slice(&f.s) }
    }
    /// Tira do baú tudo o que couber no inventário.
    pub fn take_chest(&mut self, p: BlockPos) -> bool {
        let Some(chest) = self.chests.get_mut(&(p.x, p.y, p.z)) else { return false };
        let mut any = false;
        for s in chest.iter_mut() {
            while !s.is_empty() && self.player.hotbar.inv.give_stack(*s) { s.n -= 1; any = true }
            if s.is_empty() { *s = Stack::default() }
        }
        self.player.hotbar.sync();
        any
    }
    /// Linhas "x y z id n slot"; baú/funil vazio grava "x y z 0 0 0" para continuar existindo.
    pub(crate) fn chests_text(&self) -> String {
        self.chests.iter().flat_map(|(k, v)| {
            let mut l: Vec<String> = v.iter().enumerate().filter(|(_, s)| !s.is_empty()).map(|(i, s)| format!("{} {} {} {} {} {i} {}\n", k.0, k.1, k.2, s.id, s.n, s.wear)).collect();
            if l.is_empty() { l.push(format!("{} {} {} 0 0 0\n", k.0, k.1, k.2)) }
            l
        }).collect()
    }
    pub(crate) fn load_chests(&mut self, t: &str) {
        self.chests.clear();
        for l in t.lines() {
            let v: Vec<i64> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
            if !(5..=7).contains(&v.len()) { continue }
            let k = (v[0] as i32, v[1] as i32, v[2] as i32);
            if v[3] == 0 { self.chests.entry(k).or_insert(EMPTY); continue }
            if v[4] <= 0 || !self.valid(v[3] as u16, [0.0; 3]) { continue }
            let id = v[3] as u16;
            let c = self.chests.entry(k).or_insert(EMPTY);
            match v.get(5) {
                Some(&i) => if let Some(s) = c.get_mut(i as usize) { *s = Stack { id, n: v[4].min(max_of(id) as i64) as u8, wear: v.get(6).map_or(0, |&w| w as u16) } },
                None => for _ in 0..v[4].min((CHN * 64) as i64) { if !put(c, id) { break } },   // save antigo: sem slot
            }
        }
    }
}
