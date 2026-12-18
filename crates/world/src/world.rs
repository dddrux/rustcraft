use crate::{block::*, Chunk};
use rc_core::{BlockPos, ChunkPos};
use std::collections::{HashMap, HashSet};

/// Resultado de um raycast: bloco atingido e o bloco vazio imediatamente antes (onde se coloca).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit { pub pos: BlockPos, pub prev: BlockPos }

#[derive(Default)]
pub struct World { chunks: HashMap<ChunkPos, Chunk>, dirty: HashSet<ChunkPos> }

impl World {
    pub fn get(&self, p: BlockPos) -> u16 { self.chunks.get(&p.chunk()).map_or(AIR, |c| c.get(p)) }
    pub fn set(&mut self, p: BlockPos, id: u16) {
        let c = p.chunk();
        self.chunks.entry(c).or_default().set(p, id);
        self.dirty.insert(c);
        let (x, _, z) = p.local();
        if x == 0 { self.dirty.insert(ChunkPos { x: c.x - 1, z: c.z }); }
        if x == 15 { self.dirty.insert(ChunkPos { x: c.x + 1, z: c.z }); }
        if z == 0 { self.dirty.insert(ChunkPos { x: c.x, z: c.z - 1 }); }
        if z == 15 { self.dirty.insert(ChunkPos { x: c.x, z: c.z + 1 }); }
    }
    /// Cópia dos 3x3 chunks ao redor de `cp` (tudo que o mesher lê): permite malhar em outra thread sem travar o mundo.
    pub fn snapshot(&self, cp: ChunkPos) -> World {
        let mut s = World::default();
        for dx in -1..=1 { for dz in -1..=1 { let k = ChunkPos { x: cp.x + dx, z: cp.z + dz }; if let Some(c) = self.chunks.get(&k) { s.chunks.insert(k, c.clone()); } } }
        s
    }
    /// Chunks alterados desde a última chamada (e que existem): o mesher refaz só esses.
    pub fn take_dirty(&mut self) -> Vec<ChunkPos> {
        let d = std::mem::take(&mut self.dirty);
        d.into_iter().filter(|c| self.chunks.contains_key(c)).collect()
    }
    pub fn chunk_top(&self, c: ChunkPos) -> i32 { self.chunks.get(&c).map_or(0, |c| c.top()) }

    fn noise(seed: u32, x: i32, z: i32) -> f32 {
        let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    }
    fn vnoise(seed: u32, x: f32, z: f32) -> f32 {
        let (xi, zi) = (x.floor(), z.floor());
        let (fx, fz) = (x - xi, z - zi);
        let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
        let g = |dx, dz| Self::noise(seed, xi as i32 + dx, zi as i32 + dz);
        let (a, b) = (g(0, 0) + (g(1, 0) - g(0, 0)) * sx, g(0, 1) + (g(1, 1) - g(0, 1)) * sx);
        a + (b - a) * sz
    }
    /// Y do bloco mais alto da coluna (x, z).
    pub fn height(seed: u32, x: i32, z: i32) -> i32 {
        (24.0 + Self::vnoise(seed, x as f32 / 40.0, z as f32 / 40.0) * 16.0 + Self::vnoise(seed ^ 0x9e37, x as f32 / 12.0, z as f32 / 12.0) * 6.0) as i32
    }
    /// Terreno por value-noise: bedrock, pedra, 3 de terra, grama. `radius` em chunks.
    pub fn terrain(radius: i32, seed: u32) -> Self {
        let mut w = Self::default();
        for x in -radius * 16..(radius + 1) * 16 { for z in -radius * 16..(radius + 1) * 16 {
            let h = Self::height(seed, x, z);
            for y in 0..=h {
                let id = if y == 0 { BEDROCK } else if y == h { GRASS } else if y >= h - 3 { DIRT } else { STONE };
                w.set(BlockPos::new(x, y, z), id);
            }
        } }
        w
    }

    /// Mundo plano estilo superflat: bedrock, 2 dirt, grass (topo em y=3). `radius` em chunks.
    pub fn flat(radius: i32) -> Self {
        let mut w = Self::default();
        for (cx, cz) in (-radius..=radius).flat_map(|x| (-radius..=radius).map(move |z| (x, z))) {
            for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
                for (y, id) in [BEDROCK, DIRT, DIRT, GRASS].into_iter().enumerate() {
                    w.set(BlockPos::new(cx * 16 + x, y as i32, cz * 16 + z), id);
                }
            }
        }
        w
    }

    /// Raio voxel (Amanatides-Woo): visita cada célula atravessada, sem pular cantos.
    pub fn raycast(&self, o: [f32; 3], d: [f32; 3], max: f32) -> Option<Hit> {
        let mut p = o.map(|v| v.floor() as i32);
        let step = d.map(|v| if v > 0.0 { 1 } else { -1 });
        let delta = d.map(|v| if v == 0.0 { f32::INFINITY } else { (1.0 / v).abs() });
        let mut tmax = [0, 1, 2].map(|i| if d[i] == 0.0 { f32::INFINITY }
            else { (if d[i] > 0.0 { p[i] as f32 + 1.0 - o[i] } else { o[i] - p[i] as f32 }) * delta[i] });
        let mut prev = p;
        loop {
            if self.get(BlockPos::new(p[0], p[1], p[2])) != AIR {
                return Some(Hit { pos: BlockPos::new(p[0], p[1], p[2]), prev: BlockPos::new(prev[0], prev[1], prev[2]) });
            }
            let a = (0..3).min_by(|&i, &j| tmax[i].total_cmp(&tmax[j])).unwrap();
            if tmax[a] > max { return None }
            prev = p; p[a] += step[a]; tmax[a] += delta[a];
        }
    }
}
