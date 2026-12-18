use crate::{block::*, Chunk};
use rc_core::{BlockPos, ChunkPos};
use std::collections::HashMap;

/// Resultado de um raycast: bloco atingido e o bloco vazio imediatamente antes (onde se coloca).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit { pub pos: BlockPos, pub prev: BlockPos }

#[derive(Default)]
pub struct World { chunks: HashMap<ChunkPos, Chunk> }

impl World {
    pub fn get(&self, p: BlockPos) -> u16 { self.chunks.get(&p.chunk()).map_or(AIR, |c| c.get(p)) }
    pub fn set(&mut self, p: BlockPos, id: u16) { self.chunks.entry(p.chunk()).or_default().set(p, id) }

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
