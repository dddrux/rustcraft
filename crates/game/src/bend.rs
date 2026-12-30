//! Plantas que se dobram quando alguém passa: saem da malha do chunk, são desenhadas tortas e voltam devagar.
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Vertex};
use rc_world::block::{is_crop, is_flower, TALL_GRASS};

const REACH: f32 = 0.85;
const MAX: usize = 64;
const COVER: u8 = 4;   // ticks desenhando em pé até a malha nova chegar

pub(crate) struct Stalk { pub(crate) p: BlockPos, id: u16, tint: u8, light: u32, dir: [f32; 2], k: f32, prev: f32, pub(crate) done: u8 }

impl Game {
    fn remesh_at(&mut self, p: BlockPos) { let cp = p.chunk(); if !self.pending.contains(&cp) { self.pending.push(cp) } }
    pub(crate) fn tick_bend(&mut self) {
        // quem empurra: o jogador e os zumbis
        let movers: Vec<[f32; 3]> = std::iter::once(self.player.pos).chain(self.zombies.iter().map(|z| z.body.pos)).collect();
        let mut push: Vec<(BlockPos, u16, f32, [f32; 2])> = vec![];
        for m in movers {
            let (mx, y, mz) = (m[0].floor() as i32, (m[1] + 0.2).floor() as i32, m[2].floor() as i32);
            for x in mx - 1..=mx + 1 { for z in mz - 1..=mz + 1 {
                let p = BlockPos::new(x, y, z);
                let id = self.world.get(p);
                if !(is_crop(id) || is_flower(id) || id == TALL_GRASS) { continue }
                let (dx, dz) = (x as f32 + 0.5 - m[0], z as f32 + 0.5 - m[2]);
                let d = dx.hypot(dz);
                if d >= REACH { continue }
                let dir = if d > 0.05 { [dx / d, dz / d] } else { [0.7, 0.7] };
                push.push((p, id, ((1.0 - d / REACH) * 2.0).min(1.0), dir));
            } }
        }
        let mut redo = vec![];
        for &(p, id, _, dir) in &push {
            if self.fx.stalks.iter().any(|s| s.p == p) || self.fx.stalks.len() >= MAX { continue }
            let tint = crate::mesh::tints(&self.world, p.chunk())[(p.z.rem_euclid(16) * 16 + p.x.rem_euclid(16)) as usize];
            let light = crate::mesh::face_light(&self.world, &self.blocks, p).into_iter().max().unwrap_or(0);
            self.fx.stalks.push(Stalk { p, id, tint, light, dir, k: 0.0, prev: 0.0, done: 0 });
            redo.push(p);
        }
        let w = &self.world;
        self.fx.stalks.retain_mut(|s| {
            if w.get(s.p) != s.id { redo.push(s.p); return false }
            s.prev = s.k;
            let to = push.iter().filter(|q| q.0 == s.p).max_by(|a, b| a.2.total_cmp(&b.2));
            let target = to.map_or(0.0, |q| q.2);
            if let Some(q) = to { s.dir = q.3; if s.done > 0 { s.done = 0; redo.push(s.p) } }
            // dobra rápido, levanta devagar
            s.k = if target > s.k { s.k + (target - s.k) * 0.5 } else { (s.k - 0.07).max(target) };
            if s.k <= 0.0 && s.prev <= 0.0 && to.is_none() { s.done += 1; if s.done == 1 { redo.push(s.p) } }
            s.done < COVER
        });
        for p in redo { self.remesh_at(p) }
    }
    pub(crate) fn stalk_mesh(&self, b: &mut Batch) {
        for s in &self.fx.stalks {
            let tile = atlas::tile(atlas::tinted(self.blocks.get(s.id).tex, s.tint as usize), 0);
            let k = s.prev + (s.k - s.prev) * self.alpha;
            let (dx, dz, tall, planes) = crate::mesh::plant_shape(s.id, s.p.x, s.p.z);
            let o = [s.p.x as f32 + dx, s.p.y as f32, s.p.z as f32 + dz];
            let (lean, top) = ([s.dir[0] * 0.65 * k * tall, s.dir[1] * 0.65 * k * tall], tall * (1.0 - 0.55 * k));
            for &[x0, z0, x1, z1] in planes {
                let q = b.vertices.len() as u32;
                for (x, z, up, u, v) in [(x0, z0, false, 4, 252), (x1, z1, false, 252, 252), (x1, z1, true, 252, 4), (x0, z0, true, 4, 4)] {
                    let (lx, y, lz) = if up { (lean[0], top, lean[1]) } else { (0.0, 0.0, 0.0) };
                    b.vertices.push(Vertex { pos: [o[0] + x + lx, o[1] + y, o[2] + z + lz], uv: [u, v], rgba: s.light, tile });
                }
                b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
            }
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn trigo_dobra_e_levanta() {
        let mut g = Game::new(&[]);
        let p = BlockPos::new(1, 70, 1);
        g.world.insert_chunk(p.chunk(), Default::default());
        g.world.set(p, rc_world::block::CROP_RIPE);
        g.zombies.clear();
        g.player.pos = [1.4, 70.0, 1.5];
        for _ in 0..5 { g.tick_bend() }
        assert!(g.fx.stalks.len() == 1 && g.fx.stalks[0].k > 0.8);
        g.player.pos = [9.0, 70.0, 9.0];
        for _ in 0..40 { g.tick_bend() }
        assert!(g.fx.stalks.is_empty());
    }
}
