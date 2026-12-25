//! Baús dos mineradores: conteúdo, retirada com o botão direito e `chests.txt`. O conteúdo é local (não vai pela rede).
use super::*;
use rc_core::BlockPos;
use rc_world::block::CHEST;

impl Game {
    /// Recebe o que os mineradores entregaram e derruba o conteúdo de baús quebrados.
    pub(crate) fn tick_chests(&mut self) {
        for p in &mut self.people {
            if p.deposit.is_empty() { continue }
            let Some(c) = p.site else { continue };
            let q = crate::people::Person::chest(c);
            let chest = self.chests.entry((q.x, q.y, q.z)).or_default();
            for (id, n) in p.deposit.drain(..) {
                match chest.iter_mut().find(|s| s.0 == id) { Some(s) => s.1 += n, None => chest.push((id, n)) }
            }
        }
        let broken: Vec<_> = self.chests.keys().copied().filter(|&(x, y, z)| { let p = BlockPos::new(x, y, z); self.world.loaded(p) && self.world.get(p) != CHEST }).collect();
        for k in broken {
            for (id, mut n) in self.chests.remove(&k).unwrap_or_default() {
                while n > 0 {
                    let part = n.min(64);
                    self.spawn(id, [k.0 as f32 + 0.5, k.1 as f32 + 0.3, k.2 as f32 + 0.5], [0.05, 0.05], 10, part as u8);
                    n -= part;
                }
            }
        }
    }
    /// Tira do baú tudo o que couber no inventário.
    pub fn take_chest(&mut self, p: BlockPos) -> bool {
        let Some(chest) = self.chests.get_mut(&(p.x, p.y, p.z)) else { return false };
        let mut any = false;
        for s in chest.iter_mut() {
            while s.1 > 0 && self.player.hotbar.inv.give(s.0) { s.1 -= 1; any = true }
        }
        chest.retain(|s| s.1 > 0);
        self.player.hotbar.sync();
        any
    }
    pub(crate) fn chests_text(&self) -> String {
        self.chests.iter().flat_map(|(k, v)| v.iter().map(move |s| format!("{} {} {} {} {}\n", k.0, k.1, k.2, s.0, s.1))).collect()
    }
    pub(crate) fn load_chests(&mut self, t: &str) {
        self.chests.clear();
        for l in t.lines() {
            let v: Vec<i64> = l.split(' ').filter_map(|x| x.parse().ok()).collect();
            if v.len() != 5 || v[4] <= 0 || !self.valid(v[3] as u16, [0.0; 3]) { continue }
            self.chests.entry((v[0] as i32, v[1] as i32, v[2] as i32)).or_default().push((v[3] as u16, v[4].min(100_000) as u32));
        }
    }
}
