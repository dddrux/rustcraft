//! Partículas de quebra e respingo (só visuais, não vão para a rede nem para o save).
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::block::WATER;

#[derive(Clone, Copy)]
pub struct Particle { pos: [f32; 3], prev: [f32; 3], vel: [f32; 3], age: u32, life: u32, color: u32 }

fn noise(n: u32, k: u32) -> f32 { let h = (n.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(1_013_904_223)).wrapping_mul(1_664_525); (h >> 24) as f32 / 255.0 }

impl Game {
    fn particle(&mut self, pos: [f32; 3], vel: [f32; 3], life: u32, color: u32) {
        if self.parts.len() >= 256 { self.parts.remove(0); }
        self.parts.push(Particle { pos, prev: pos, vel, age: 0, life, color });
    }
    /// 3x3x3 pedacinhos com cores da textura do bloco.
    pub(crate) fn burst(&mut self, id: u16, p: BlockPos) {
        let tile = atlas::tile(self.blocks.get(id).tex, 0) as usize;
        if tile == 0 { return }
        for i in 0..27u32 {
            let n = i.wrapping_add(self.ticks as u32 * 31);
            let c = atlas::pixels()[(tile - 1) * atlas::STRIDE + (noise(n, 1) * 255.0) as usize];
            if c >> 24 == 0 { continue }
            let at = [p.x as f32 + (i % 3) as f32 * 0.3 + 0.2, p.y as f32 + (i / 3 % 3) as f32 * 0.3 + 0.2, p.z as f32 + (i / 9) as f32 * 0.3 + 0.2];
            let v = [(noise(n, 2) - 0.5) * 0.16, noise(n, 3) * 0.16, (noise(n, 4) - 0.5) * 0.16];
            self.particle(at, v, 8 + (noise(n, 5) * 16.0) as u32, c << 8 | 255);
        }
    }
    /// Gotas ao cair na água.
    pub(crate) fn splash(&mut self, p: [f32; 3]) {
        for i in 0..24u32 {
            let n = i.wrapping_add(self.ticks as u32 * 17);
            let at = [p[0] + (noise(n, 1) - 0.5) * 0.6, p[1].floor() + 1.0, p[2] + (noise(n, 2) - 0.5) * 0.6];
            let v = [(noise(n, 3) - 0.5) * 0.15, 0.1 + noise(n, 4) * 0.2, (noise(n, 5) - 0.5) * 0.15];
            self.particle(at, v, 12 + (noise(n, 6) * 10.0) as u32, if i % 3 == 0 { 0xC8E4FFFF } else { 0x5A8FE0FF });
        }
    }
    pub(crate) fn tick_particles(&mut self) {
        let (w, bl) = (&self.world, &self.blocks);
        for q in &mut self.parts {
            q.prev = q.pos; q.age += 1; q.vel[1] -= 0.04;
            let next: [f32; 3] = std::array::from_fn(|i| q.pos[i] + q.vel[i]);
            let id = w.get(BlockPos::new(next[0].floor() as i32, next[1].floor() as i32, next[2].floor() as i32));
            if id != WATER && bl.get(id).opaque { q.vel = [0.0; 3] } else { q.pos = next }
            for v in &mut q.vel { *v *= 0.98 }
        }
        self.parts.retain(|q| q.age < q.life);
    }
    /// Quadradinhos virados para a câmera.
    pub(crate) fn particle_batch(&self) -> Batch {
        let mut b = Batch { pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        let d = self.player.dir();
        let len = d[0].hypot(d[2]).max(0.001);
        let (rx, rz, h) = (-d[2] / len * 0.05, d[0] / len * 0.05, 0.05);
        for p in &self.parts {
            let c: [f32; 3] = std::array::from_fn(|i| p.prev[i] + (p.pos[i] - p.prev[i]) * self.alpha);
            let q = b.vertices.len() as u32;
            for (a, y) in [(-1.0, -h), (1.0, -h), (1.0, h), (-1.0, h)] { b.vertices.push(Vertex { pos: [c[0] + a * rx, c[1] + y, c[2] + a * rz], uv: [0, 0], rgba: p.color, tile: 0 }) }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
        }
        b
    }
}
