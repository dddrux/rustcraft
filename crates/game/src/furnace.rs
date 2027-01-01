//! Fornalha: receitas, combustível, queima por tick e `furnaces.txt`. O conteúdo é local (não vai pela rede).
use crate::{inv::{Stack, FIN, MAX}, Game};
use rc_core::BlockPos;
use rc_world::block::*;

pub const COOK: u32 = 200;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Furnace { pub s: [Stack; 3], pub burn: u32, pub max: u32, pub cook: u32 }   // entrada, combustível, saída

pub fn result(id: u16) -> Option<u16> {
    Some(match id { rc_world::block::HORSE_MEAT => rc_world::block::COOKED_HORSE, rc_world::block::CLAY_BALL => rc_world::block::BRICK_ITEM, COBBLE => STONE, rc_world::block::SAND => rc_world::block::GLASS0, rc_world::block::BRICK => rc_world::block::CLAY0, IRON_ORE => IRON_INGOT, GOLD_ORE => GOLD_INGOT, RAW_CHICKEN => COOKED_CHICKEN, rc_world::block::RAW_FISH => rc_world::block::COOKED_FISH, rc_world::block::DUCK_MEAT => rc_world::block::COOKED_DUCK, rc_world::block::MUTTON => rc_world::block::COOKED_MUTTON, rc_world::block::CAVY_MEAT => rc_world::block::COOKED_CAVY, i if (rc_world::block::MEAT0..rc_world::block::MEAT0 + rc_world::block::CUTS_N).contains(&i) => i + rc_world::block::CUTS_N, i if is_log(i) => CHARCOAL, _ => return None })
}
/// Ticks de queima (0 = não é combustível).
pub fn fuel(id: u16) -> u32 {
    match id { COAL_ORE | CHARCOAL | rc_world::block::COAL => 1600, CRAFT_TABLE => 300, rc_world::block::STICK => 100, i if is_log(i) || is_planks(i) => 300, i if (SLAB0..SLAB0 + 12).contains(&i) || rc_world::block::is_slab(i) && is_planks(rc_world::block::full_of(i)) => 150, _ => 0 }
}
impl Furnace {
    /// 1 tick; true = há fogo aceso.
    pub fn tick(&mut self) -> bool {
        let out = self.s[2];
        let r = (!self.s[0].is_empty()).then(|| result(self.s[0].id)).flatten().filter(|&r| out.is_empty() || (out.id == r && out.n < MAX));
        self.burn = self.burn.saturating_sub(1);
        if self.burn == 0 && r.is_some() && !self.s[1].is_empty() && fuel(self.s[1].id) > 0 { self.burn = fuel(self.s[1].id); self.max = self.burn; self.s[1].n -= 1 }
        match r {
            Some(r) if self.burn > 0 => { self.cook += 1; if self.cook >= COOK { self.cook = 0; self.s[0].n -= 1; self.s[2] = Stack { id: r, n: self.s[2].n + 1, wear: 0 } } }
            Some(_) => self.cook = self.cook.saturating_sub(2),
            None => self.cook = 0,
        }
        for s in &mut self.s { if s.is_empty() { *s = Stack::default() } }
        self.burn > 0
    }
}

impl Game {
    pub(crate) fn open_furnace(&mut self, p: BlockPos) {
        let f = *self.furnaces.entry((p.x, p.y, p.z)).or_default();
        self.set_inv(true);
        self.table = 2; self.furnace = Some(p);
        let inv = &mut self.player.hotbar.inv;
        inv.furnace = true; inv.s[FIN..FIN + 3].copy_from_slice(&f.s);
    }
    /// Devolve os slots da tela aberta para a fornalha.
    pub(crate) fn store_furnace(&mut self) {
        let Some(p) = self.furnace else { return };
        if let Some(f) = self.furnaces.get_mut(&(p.x, p.y, p.z)) { f.s.copy_from_slice(&self.player.hotbar.inv.s[FIN..FIN + 3]) }
    }
    pub(crate) fn close_furnace(&mut self) {
        self.store_furnace();
        self.furnace = None;
        let inv = &mut self.player.hotbar.inv;
        inv.furnace = false; inv.s[FIN..FIN + 3].fill(Stack::default());
    }
    pub(crate) fn tick_furnaces(&mut self) {
        self.store_furnace();
        let mut broken = vec![];
        for (&(x, y, z), f) in &mut self.furnaces {
            let p = BlockPos::new(x, y, z);
            if !self.world.loaded(p) { continue }
            let id = self.world.get(p);
            if id != FURNACE && id != FURNACE_LIT { broken.push((x, y, z)); continue }
            let want = if f.tick() { FURNACE_LIT } else { FURNACE };
            if want != id { self.world.set(p, want) }
        }
        for k in broken {
            if self.furnace.is_some_and(|p| (p.x, p.y, p.z) == k) { self.set_inv(false) }
            let Some(f) = self.furnaces.remove(&k) else { continue };
            for s in f.s { if !s.is_empty() { self.spawn_worn(s.id, [k.0 as f32 + 0.5, k.1 as f32 + 0.3, k.2 as f32 + 0.5], [0.05, 0.05], 10, s.n, s.wear) } }
        }
        if let Some(f) = self.furnace.and_then(|p| self.furnaces.get(&(p.x, p.y, p.z))) { self.player.hotbar.inv.s[FIN..FIN + 3].copy_from_slice(&f.s) }
    }
    pub(crate) fn furnaces_text(&self) -> String {
        self.furnaces.iter().map(|(k, f)| format!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", k.0, k.1, k.2, f.burn, f.max, f.cook, f.s[0].id, f.s[0].n, f.s[1].id, f.s[1].n, f.s[2].id, f.s[2].n, f.s[0].wear, f.s[1].wear, f.s[2].wear)).collect()
    }
    pub(crate) fn load_furnaces(&mut self, t: &str) {
        self.furnaces.clear();
        for l in t.lines() {
            let v: Vec<i64> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
            if v.len() != 12 && v.len() != 15 { continue }
            let s = std::array::from_fn(|i| { let s = Stack { id: v[6 + i * 2] as u16, n: (v[7 + i * 2] as u8).min(MAX), wear: v.get(12 + i).map_or(0, |&w| w as u16) }; if s.is_empty() || !self.valid(s.id, [0.0; 3]) { Stack::default() } else { s } });
            self.furnaces.insert((v[0] as i32, v[1] as i32, v[2] as i32), Furnace { s, burn: v[3] as u32, max: v[4] as u32, cook: v[5] as u32 });
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn save_guarda_o_desgaste_e_le_o_formato_antigo() {
        let mut g = Game::new(&[]);
        let id = rc_world::block::ITEM0 + 5;   // ferramenta com desgaste
        let mut f = Furnace::default();
        f.s[0] = Stack { id, n: 1, wear: 37 };
        g.furnaces.insert((1, 2, 3), f);
        let t = g.furnaces_text();
        g.load_furnaces(&t);
        assert_eq!(g.furnaces[&(1, 2, 3)], f);
        g.load_furnaces("1 2 3 0 0 0 0 0 0 0 0 0\n");
        assert_eq!(g.furnaces.len(), 1);
    }
}
