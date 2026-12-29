//! Pesca: lança a boia na água, espera o peixe puxar e clica de novo na hora certa.
use crate::{model::cuboid, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::block::{FISHING_ROD, RAW_FISH, SEAWEED, WATER};

/// Ticks em que o peixe fica preso ao anzol.
const BITE: u32 = 30;
/// Ticks do arremesso (a boia voa em arco até a água).
const CAST: u32 = 10;

#[derive(Clone, Copy)]
pub(crate) struct Bobber { pos: [f32; 3], wait: u32, age: u32 }

impl Game {
    fn water_ahead(&self) -> Option<[f32; 3]> {
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        for k in 1..=100 {
            let q: [f32; 3] = std::array::from_fn(|a| eye[a] + dir[a] * k as f32 * 0.1);
            let id = self.world.get(BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32));
            if id == WATER { return Some([q[0], q[1].floor() + 0.88, q[2]]) }
            if self.blocks.get(id).opaque { return None }
        }
        None
    }
    fn wait_time(&self) -> u32 { BITE + 80 + (self.ticks as u32).wrapping_mul(2654435761) % 240 }
    /// Botão direito com a vara. `true` = usado.
    pub(crate) fn use_rod(&mut self) -> bool {
        if self.player.hotbar.held() != FISHING_ROD { return false }
        match self.bobber.take() {
            Some(b) => if b.wait <= BITE {   // fisgou: vem peixe, às vezes alga
                let item = if self.ticks % 6 == 0 { SEAWEED } else { RAW_FISH };
                if self.player.hotbar.inv.give(item) { self.player.hotbar.sync() }
                else { self.spawn(item, self.player.pos, [0.0; 2], 10, 1) }
                self.splash(b.pos);
                self.player.wear_slot(self.player.hotbar.sel, 1);   // só gasta quando pesca algo
            }
            None => {
                let Some(pos) = self.water_ahead() else { return false };
                self.bobber = Some(Bobber { pos, wait: self.wait_time(), age: 0 });
            }
        }
        true
    }
    pub(crate) fn tick_fishing(&mut self) {
        let Some(mut b) = self.bobber else { return };
        let p = self.player.pos;
        // guardou a vara, andou para longe ou a água sumiu: recolhe
        let wet = self.world.get(BlockPos::new(b.pos[0].floor() as i32, b.pos[1].floor() as i32, b.pos[2].floor() as i32)) == WATER;
        if self.player.hotbar.held() != FISHING_ROD || (p[0] - b.pos[0]).hypot(p[2] - b.pos[2]) > 14.0 || !wet { self.bobber = None; return }
        b.wait -= 1;
        b.age += 1;
        if b.age == CAST { if let Some(s) = &self.sounds { s.swim() } }
        if b.wait == BITE {
            self.splash(b.pos);
            if let Some(s) = &self.sounds { s.splash() }
        }
        if b.wait == 0 { b.wait = self.wait_time() }   // escapou: outro virá
        self.bobber = Some(b);
    }
    /// Boia (afunda quando o peixe puxa) e a linha até o jogador.
    pub(crate) fn fishing_batch(&self) -> Batch {
        let mut out = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
        let Some(b) = self.bobber else { return out };
        let t = self.ticks as f32 + self.alpha;
        let dip = if b.wait <= BITE { 0.14 + (t * 1.4).sin() * 0.05 } else { (t * 0.12).sin() * 0.02 };
                        let p = &self.player;
        let d = p.dir();
        // ponta da vara: à frente e à direita da câmera
        let right = [-p.yaw.cos(), 0.0, -p.yaw.sin()];
        let hand: [f32; 3] = std::array::from_fn(|i| p.cam[i] + d[i] * 0.9 + right[i] * 0.35 + if i == 1 { p.eye_h() - 0.1 } else { 0.0 });
        let k = ((b.age as f32 + self.alpha) / CAST as f32).min(1.0);
        let mut at: [f32; 3] = std::array::from_fn(|i| hand[i] + (b.pos[i] - hand[i]) * k);
        at[1] += (k * std::f32::consts::PI).sin() * 1.2 - if k < 1.0 { 0.0 } else { dip };
        let mut cube = |c: [f32; 3], r: f32, h: [f32; 2], col: u32| cuboid(&mut out, [-r, h[0], -r], [r, h[1], r], &|p| std::array::from_fn(|i| c[i] + p[i]), &|_, _| Some((col, 0)));
        cube(at, 0.09, [-0.05, 0.05], 0xF4F4F4FF);
        cube(at, 0.09, [0.05, 0.13], 0xD8303AFF);
        // linha: pontinhos da ponta até a boia, com barriga
        for k in 1..40 {
            let f = k as f32 / 40.0;
            let mut q: [f32; 3] = std::array::from_fn(|i| hand[i] + (at[i] - hand[i]) * f);
            q[1] -= (f * std::f32::consts::PI).sin() * 0.35;
            cube(q, 0.008, [-0.008, 0.008], 0xD8D8D8FF);
        }
        out
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn pesca_um_peixe_na_hora_certa() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        for z in 2..8 { g.world.set(BlockPos::new(0, 3, z), WATER) }
        (g.player.pos, g.player.prev, g.player.yaw, g.player.pitch) = ([0.5, 4.0, 0.5], [0.5, 4.0, 0.5], 0.0, 0.6);
        g.player.hotbar.inv.s[0] = crate::inv::Stack { id: FISHING_ROD, n: 1, wear: 0 };
        g.player.hotbar.sync();
        g.player.hotbar.select(0);
        assert!(g.use_rod() && g.bobber.is_some());
        while g.bobber.unwrap().wait > BITE { g.tick_fishing() }
        g.ticks = 1;
        assert!(g.use_rod() && g.bobber.is_none());
        assert!(g.player.hotbar.inv.s.iter().any(|s| s.id == RAW_FISH && s.n == 1));
        // a pesca gasta 1 uso; bater/cavar com a vara não gasta; no 65º uso ela quebra
        assert_eq!(g.player.hotbar.inv.s[0].wear, 1);
        g.player.wear_held(2);
        assert_eq!(g.player.hotbar.inv.s[0].wear, 1);
        g.player.wear_slot(0, 64);
        assert!(g.player.hotbar.inv.s[0].is_empty());
        g.player.hotbar.inv.s[0] = crate::inv::Stack { id: rc_world::block::FLINT_STEEL, n: 1, wear: 0 };
        g.player.hotbar.sync();
        g.ignite();
        assert_eq!(g.player.hotbar.inv.s[0].wear, 1);
    }
}
