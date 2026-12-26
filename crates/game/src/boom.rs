//! Explosões voxel: bola de fogo em cubos que vira fumaça, onda de choque, brasas e cratera chamuscada.
use crate::{nuke::{batch, cube}, Game};
use rc_gfx::{Batch, Pipeline};
use rc_core::BlockPos;
use rc_world::block::*;

const LIFE: u32 = 36;
const MAX: usize = 6;

fn noise(x: i32, y: i32, z: i32) -> u32 {
    let h = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ (z as u32).wrapping_mul(83_492_791);
    h.wrapping_mul(2_654_435_761) >> 16
}

impl Game {
    /// Efeito e marcas de uma explosão de raio `r` em `o` (a destruição principal é de quem chama).
    pub(crate) fn kaboom(&mut self, o: [f32; 3], r: f32) {
        if self.nuke.booms.len() >= MAX { self.nuke.booms.remove(0); }
        self.nuke.booms.push((o, r, 0));
        // cratera: borda irregular, terra queimada, pedra rachada e brasas
        let c = BlockPos::new(o[0].floor() as i32, o[1].floor() as i32, o[2].floor() as i32);
        self.world.blast(c, r * 0.8, r + 1.7, |p, id, d| {
            let n = noise(p.x, p.y, p.z);
            if !matches!(id, GRASS | DIRT | STONE | COBBLE | SAND) { return None }
            if d < r + 0.6 && n % 4 == 0 { return Some(AIR) }
            match id {
                _ if n % 17 == 1 => Some(MAGMA),
                GRASS => Some(DIRT),
                STONE if n % 2 == 0 => Some(COBBLE),
                DIRT if n % 5 == 0 => Some(GRAVEL),
                _ => None,
            }
        });
        // brasas que voam longe e poeira que sobe devagar
        for i in 0..48i32 {
            let n = noise(i, c.x, c.z + self.ticks as i32);
            let (s, co) = (i as f32 * 2.4).sin_cos();
            let v = (0.12 + (n % 100) as f32 / 320.0) * (r / 4.0).clamp(0.8, 1.6);
            if i % 3 == 0 { self.particle(o, [co * v * 0.4, 0.04 + v * 0.15, s * v * 0.4], 34 + n % 20, 0x6A625AFF, 0.16, -0.001) }
            else { self.particle(o, [co * v, 0.15 + (n % 7) as f32 * 0.07, s * v], 18 + n % 18, if i % 2 == 0 { 0xFFD040FF } else { 0xFF6010FF }, 0.07, 0.035) }
        }
    }

    pub(crate) fn tick_booms(&mut self) {
        for b in &mut self.nuke.booms { b.2 += 1 }
        self.nuke.booms.retain(|b| b.2 < LIFE);
    }

    /// Tranco da câmera, mais forte perto e no começo.
    pub(crate) fn boom_shake(&self) -> f32 {
        let p = self.player.pos;
        self.nuke.booms.iter().map(|&(o, r, age)| {
            let d = (0..3).map(|i| (o[i] - p[i]).powi(2)).sum::<f32>().sqrt();
            (1.0 - age as f32 / 12.0).max(0.0) * (1.0 - d / (r * 8.0)).max(0.0) * 0.2
        }).fold(0.0, f32::max)
    }

    pub(crate) fn boom_batches(&self, out: &mut Vec<Batch>) {
        if self.nuke.booms.is_empty() { return }
        let mut b = batch(Pipeline::Translucent);
        for &(o, r, age) in &self.nuke.booms {
            let t = age as f32 + self.alpha;
            if t < 3.0 { cube(&mut b, o, [r * 0.35; 3], 0xFFFFE8E0) }   // clarão
            // bola de fogo: casca de cubos numa grade, que abre rápido, sobe e se desfaz
            let cell = r / 5.0;
            let grow = 1.0 - (1.0 - (t / 9.0).min(1.0)).powi(3);
            let radius = 1.5 + 3.8 * grow;   // em células
            let rise = (t - 8.0).max(0.0) * 0.012 * r;
            let gone = ((t - 12.0) / (LIFE as f32 - 12.0)).max(0.0);
            for x in -6i32..=6 { for y in -6i32..=6 { for z in -6i32..=6 {
                let d = ((x * x + y * y + z * z) as f32).sqrt();
                let n = noise(x, y, z);
                let edge = radius + (n % 100) as f32 / 110.0 - 0.45;
                if d > edge || d <= edge - 1.0 || ((n >> 7) % 100) as f32 / 100.0 < gone { continue }
                let heat = t + (n % 7) as f32 - if y < 0 { 2.0 } else { 0.0 };
                let col: u32 = if heat < 6.0 { 0xFFF6C0F0 } else if heat < 10.0 { 0xFFC830F0 } else if heat < 15.0 { 0xFF6A10E8 }
                    else if heat < 19.0 { 0xB02808E0 } else if n & 1 == 0 { 0x3A3434C8 } else { 0x6A625CB8 };
                let at = [o[0] + x as f32 * cell, o[1] + y as f32 * cell + rise, o[2] + z as f32 * cell];
                cube(&mut b, at, [cell * 0.5 * (1.0 - gone * 0.55); 3], col);
            } } }
            // onda de choque rente ao chão
            if t < 12.0 {
                let reach = r * (0.5 + t * 0.17);
                let a = (220.0 * (1.0 - t / 12.0)) as u32;
                for i in 0..48 {
                    let (s, c) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos();
                    cube(&mut b, [o[0] + c * reach, o[1] - 0.2, o[2] + s * reach], [r * 0.05, r * 0.035, r * 0.05], 0xE8E0D000 | a);
                }
            }
        }
        out.push(b);
    }
}
