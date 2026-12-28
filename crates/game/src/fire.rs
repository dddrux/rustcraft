//! Fogo: queima, alastra para o que é inflamável, acende bombas e apaga com água ou com o tempo.
use crate::Game;
use rc_core::BlockPos;
use rc_world::{block::*, World};

const MAX: usize = 256;
const STEP: u32 = 10;

#[derive(Default)]
pub(crate) struct State { fires: Vec<(BlockPos, u32)>, t: u32, rng: u32 }

impl State {
    fn rand(&mut self, n: u32) -> u32 {
        if self.rng == 0 { self.rng = 0x9E37_79B9 }
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
        self.rng % n
    }
}

fn add(p: BlockPos, d: [i32; 3]) -> BlockPos { BlockPos::new(p.x + d[0], p.y + d[1], p.z + d[2]) }
fn solid_below(w: &World, p: BlockPos) -> bool { let id = w.get(add(p, DIRS[0])); id != AIR && id != WATER && !is_plant(id) && !is_torch(id) }
fn fuel(w: &World, p: BlockPos) -> bool { DIRS.iter().any(|&d| flammable(w.get(add(p, d)))) }

impl Game {
    /// Põe fogo na célula `p` (ar ou algo inflamável).
    pub(crate) fn light_fire(&mut self, p: BlockPos) {
        let id = self.world.get(p);
        if self.fire.fires.len() >= MAX || !(id == AIR || flammable(id)) || !self.world.loaded(p) { return }
        self.world.set(p, FIRE);
        self.fire.fires.push((p, 0));
    }

    /// Focos soltos no chão em volta de uma explosão.
    pub(crate) fn scatter_fire(&mut self, c: BlockPos, r: f32, n: usize) {
        let r = r as i32 + 1;
        for _ in 0..n {
            let span = 2 * r as u32 + 1;
            let (x, z) = (c.x + self.fire.rand(span) as i32 - r, c.z + self.fire.rand(span) as i32 - r);
            let spot = (c.y - r..=c.y + r).rev().map(|y| BlockPos::new(x, y, z)).find(|&q| self.world.get(q) == AIR && solid_below(&self.world, q));
            if let Some(q) = spot { self.light_fire(q) }
        }
    }

    /// Bicho ou zumbi dentro de uma célula com fogo perde 1 de vida; pessoa corre para longe.
    fn burn_mobs(&mut self) {
        let w = &self.world;
        let burning = |p: [f32; 3]| w.get(BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) == FIRE;
        for h in &mut self.people { if burning(h.body.pos) { h.scorch() } }
        for c in &mut self.chickens { if burning(c.pos) { c.hit([0.0, 0.0], 1); } }
        let mut dead = Vec::new();
        for (i, z) in self.zombies.iter_mut().enumerate() { if burning(z.body.pos) && z.hit(z.body.pos) { dead.push(i) } }
        for i in dead.into_iter().rev() { self.kill_zombie(i) }
    }

    pub(crate) fn tick_fire(&mut self) {
        if self.guest() { return }
        // focos que vieram do save voltam a queimar
        for p in std::mem::take(&mut self.world.ignited) {
            if self.fire.fires.len() < MAX && self.world.get(p) == FIRE { self.fire.fires.push((p, 0)) }
        }
        if self.fire.fires.is_empty() { return }
        self.fire.t += 1;
        let phase = self.fire.t % STEP;
        if phase == 0 { self.burn_mobs() }
        let rain = self.weather.wet > 0.5;
        let mut new = vec![];
        let mut bombs = vec![];
        let mut i = 0;
        while i < self.fire.fires.len() {
            if i as u32 % STEP != phase { i += 1; continue }   // trabalho dividido entre os ticks
            let (p, age) = self.fire.fires[i];
            if self.world.get(p) != FIRE { self.fire.fires.swap_remove(i); continue }
            self.fire.fires[i].1 = age + 1;
            let wet = DIRS.iter().any(|&d| self.world.get(add(p, d)) == WATER);
            let fed = fuel(&self.world, p);
            // chuva apaga o que está a céu aberto (~2 s em média)
            let rained = rain && self.fire.rand(4) == 0 && (p.y + 1..256).all(|y| { let id = self.world.get(BlockPos::new(p.x, y, p.z)); id == AIR || id == FIRE });
            if wet || rained || !fed && (!solid_below(&self.world, p) || age > 6 + self.fire.rand(8)) || age > 30 {
                self.world.set(p, AIR);
                self.fire.fires.swap_remove(i);
                continue;
            }
            for d in DIRS {
                let q = add(p, d);
                let id = self.world.get(q);
                if is_bomb(id) { bombs.push((q, id)) }
                else if flammable(id) { if self.fire.rand(8) == 0 { new.push(q) } }
                else if id == AIR && self.fire.rand(10) == 0 && fuel(&self.world, q) { new.push(q) }
            }
            if self.fire.rand(3) == 0 { self.particle([p.x as f32 + 0.5, p.y as f32 + 0.9, p.z as f32 + 0.5], [0.0, 0.04, 0.0], 20, 0x505050FF, 0.09, -0.001); }
            i += 1;
        }
        for q in new { self.light_fire(q) }
        for (q, id) in bombs { if self.world.get(q) == id { self.arm(q, id, 0) } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn game() -> (Game, BlockPos) {
        let mut g = Game::new(&[]);
        let p = BlockPos::new(0, 200, 0);
        for _ in 0..600 { if g.world.loaded(p) { break } g.stream(); std::thread::sleep(std::time::Duration::from_millis(5)); }
        g.world.set(BlockPos::new(0, 199, 0), STONE);
        g.light_fire(p);
        assert_eq!(g.world.get(p), FIRE);
        (g, p)
    }
    #[test] fn chuva_apaga_fogo_a_ceu_aberto() {
        let (mut g, p) = game();
        g.weather.wet = 1.0;
        for _ in 0..600 { g.tick_fire() }
        assert_eq!(g.world.get(p), AIR);
    }
    #[test] fn fogo_fere_zumbi() {
        let (mut g, _) = game();
        g.zombies.push(crate::zombie::Zombie::new([0.5, 200.0, 0.5]));
        for _ in 0..STEP { g.tick_fire() }
        assert_eq!(g.zombies[0].hp, 4);
    }
}
