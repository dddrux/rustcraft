//! Plantas que se dobram quando alguém passa: saem da malha do chunk, são desenhadas tortas e voltam devagar.
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Vertex};
use rc_world::block::{is_crop, is_flower, CROP_RIPE, TALL_GRASS, WHEAT_TOP};

const REACH: f32 = 1.0;
const MAX: usize = 256;
const COVER: u8 = 4;   // ticks desenhando em pé até a malha nova chegar

pub(crate) struct Stalk { pub(crate) p: BlockPos, id: u16, tint: u8, light: u32, dir: [f32; 2], pub(crate) k: f32, prev: f32, v: f32, pub(crate) done: u8 }

impl Game {
    fn remesh_at(&mut self, p: BlockPos) { let cp = p.chunk(); if !self.pending.contains(&cp) { self.pending.push(cp) } }
    pub(crate) fn tick_bend(&mut self) {
        // quem empurra: o jogador e os zumbis
        let movers: Vec<[f32; 3]> = std::iter::once(self.player.pos).chain(self.zombies.iter().map(|z| z.body.pos)).chain(self.peers.values().map(|p| p.0.pos)).collect();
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
        // os vizinhos balançam um pouco junto, e a metade de cima acompanha a base
        let (w, mut near) = (&self.world, vec![]);
        for &(p, id, f, dir) in &push {
            if !is_crop(id) { continue }
            for (ax, az) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                let q = BlockPos::new(p.x + ax, p.y, p.z + az);
                let n = w.get(q);
                if is_crop(n) { near.push((q, n, f * 0.35, dir)) }
            }
        }
        push.append(&mut near);
        let tops: Vec<_> = push.iter().filter_map(|&(p, _, f, dir)| { let q = BlockPos::new(p.x, p.y + 1, p.z); (w.get(q) == WHEAT_TOP).then_some((q, WHEAT_TOP, f, dir)) }).collect();
        push.extend(tops);
        let mut redo = vec![];
        for &(p, id, _, dir) in &push {
            if self.fx.stalks.iter().any(|s| s.p == p) || self.fx.stalks.len() >= MAX { continue }
            let tint = crate::mesh::tints(&self.world, p.chunk())[(p.z.rem_euclid(16) * 16 + p.x.rem_euclid(16)) as usize];
            let light = crate::mesh::face_light(&self.world, &self.blocks, p).into_iter().max().unwrap_or(0);
            self.fx.stalks.push(Stalk { p, id, tint, light, dir, k: 0.0, prev: 0.0, v: 0.0, done: 0 });
            redo.push(p);
        }
        let w = &self.world;
        self.fx.stalks.retain_mut(|s| {
            if w.get(s.p) != s.id { redo.push(s.p); return false }
            s.prev = s.k;
            let to = push.iter().filter(|q| q.0 == s.p).max_by(|a, b| a.2.total_cmp(&b.2));
            let target = to.map_or(0.0, |q| q.2);
            if let Some(q) = to { s.dir = q.3; if s.done > 0 { s.done = 0; redo.push(s.p) } }
            // mola: dobra rápido e, ao soltar, vai e volta até parar em pé
            if target > s.k { s.v = 0.0; s.k += (target - s.k) * 0.6 } else { s.v = (s.v + (target - s.k) * 0.22) * 0.8; s.k += s.v }
            if to.is_none() && s.k.abs() < 0.03 && s.v.abs() < 0.03 { (s.k, s.v) = (0.0, 0.0) }
            if s.k == 0.0 && s.prev == 0.0 && to.is_none() { s.done += 1; if s.done == 1 { redo.push(s.p) } }
            s.done < COVER
        });
        for p in redo { self.remesh_at(p) }
        self.wade(self.player.pos, self.player.prev, 1.0);
        // os outros jogadores também farfalham, mais baixo com a distância
        let others: Vec<_> = self.peers.values().map(|(p, _)| (p.pos, p.prev)).collect();
        for (pos, prev) in others {
            let d = (pos[0] - self.player.pos[0]).hypot(pos[2] - self.player.pos[2]);
            if d < 24.0 { self.wade(pos, prev, 1.0 - d / 24.0) }
        }
    }
    /// Cada novo bloco de plantação atravessado pelo jogador: farfalhar e palha voando.
    fn wade(&mut self, pos: [f32; 3], prev: [f32; 3], near: f32) {
        let cell = |p: [f32; 3]| BlockPos::new(p[0].floor() as i32, (p[1] + 0.2).floor() as i32, p[2].floor() as i32);
        let (p, q) = (cell(pos), cell(prev));
        let id = self.world.get(p);
        if p == q || !is_crop(id) { return }
        let (dx, dz) = (pos[0] - prev[0], pos[2] - prev[2]);
        let gain = (dx.hypot(dz) * 4.0).clamp(0.5, 1.3) * near;
        if let Some(s) = &self.sounds { s.rustle(gain, (p.x + p.z) & 1 == 0) }
        let tall = if self.world.get(BlockPos::new(p.x, p.y + 1, p.z)) == WHEAT_TOP { 1.7 } else { 0.8 };
        for i in 0..7u32 {
            let h = (self.ticks as u32).wrapping_mul(31).wrapping_add(i).wrapping_mul(2_654_435_761);
            let r = |k: u32| (h >> k & 255) as f32 / 255.0 - 0.5;
            let color = if i & 1 == 0 { 0xE0C050FF } else { 0xB89A38FF };
            let at = [self.player.pos[0] + r(0) * 0.8, p.y as f32 + tall + r(8) * 0.4, self.player.pos[2] + r(16) * 0.8];
            self.particle(at, [dx * 0.4 + r(4) * 0.08, 0.05 + r(12) * 0.06, dz * 0.4 + r(20) * 0.08], 14 + i, color, 0.035, 0.012);
        }
    }
    pub(crate) fn stalk_mesh(&self, b: &mut Batch) {
        for s in &self.fx.stalks {
            let upper = s.id == WHEAT_TOP;
            let double = upper || s.id == CROP_RIPE && self.world.get(BlockPos::new(s.p.x, s.p.y + 1, s.p.z)) == WHEAT_TOP;
            let tex = if double && !upper { "wheat_stalk" } else { self.blocks.get(s.id).tex };
            let tile = atlas::tile(atlas::tinted(tex, s.tint as usize), 0);
            let k = s.prev + (s.k - s.prev) * self.alpha;
            let (dx, dz, tall, planes) = crate::mesh::plant_shape(s.id, s.p.x, s.p.z);
            let o = [s.p.x as f32 + dx, s.p.y as f32, s.p.z as f32 + dz];
            // talo curvado em 3 gomos; no trigo alto as duas metades formam um arco só
            let (n, t0) = if double { (2.0, if upper { 0.5 } else { 0.0 }) } else { (1.0, 0.0) };
            let (reach, drop) = if double { (0.95 * k, 0.55 * k.abs()) } else { (0.65 * k * tall, 0.5 * k.abs() * tall) };
            // ponto do arco a `i`/3 desta metade: (desvio x, altura, desvio z)
            let bend = |i: u16| { let f = i as f32 / 3.0; let t = t0 + f / n; [s.dir[0] * reach * t * t, f * tall - drop * t * t, s.dir[1] * reach * t * t] };
            for &[x0, z0, x1, z1] in planes {
                for i in 0..3u16 {
                    let q = b.vertices.len() as u32;
                    let (lo, hi, vl, vh) = (bend(i), bend(i + 1), 252 - i * 248 / 3, 252 - (i + 1) * 248 / 3);
                    for (x, z, c, u, v) in [(x0, z0, lo, 4, vl), (x1, z1, lo, 252, vl), (x1, z1, hi, 252, vh), (x0, z0, hi, 4, vh)] {
                        b.vertices.push(Vertex { pos: [o[0] + x + c[0], o[1] + c[1], o[2] + z + c[2]], uv: [u, v], rgba: s.light, tile });
                    }
                    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
                }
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
