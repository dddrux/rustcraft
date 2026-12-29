//! Paisagem sonora e corpo: pássaros, grilos, coruja, pingos de caverna e o coração quando a vida acaba.
//! Os bichos se calam quando há zumbi por perto. Sons sintetizados; só neste jogador.
use crate::{hud::quad, zombie, Game};
use rc_audio::synth::RATE;
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use std::sync::{Arc, OnceLock};

/// Nota que desliza de `f0` a `f1` (Hz), com ataque e queda suaves; `trem` = tremor de volume (Hz).
fn note(out: &mut Vec<i16>, f0: f32, f1: f32, secs: f32, amp: f32, trem: f32) {
    let n = (RATE as f32 * secs) as usize;
    let mut phase = 0.0f32;
    out.extend((0..n).map(|i| {
        let k = i as f32 / n as f32;
        phase += (f0 + (f1 - f0) * k) / RATE as f32 * std::f32::consts::TAU;
        let env = (k * std::f32::consts::PI).sin().powf(1.5);
        let shake = if trem > 0.0 { 0.5 + 0.5 * (i as f32 / RATE as f32 * trem * std::f32::consts::TAU).sin() } else { 1.0 };
        ((phase.sin() + (phase * 2.0).sin() * 0.12) * env * shake * amp * 32767.0) as i16
    }));
}
fn gap(out: &mut Vec<i16>, secs: f32) { out.resize(out.len() + (RATE as f32 * secs) as usize, 0) }

/// 0..3 pássaros, 3 grilo, 4 coruja, 5 coração.
fn clips() -> &'static [Arc<Vec<i16>>] {
    static C: OnceLock<Vec<Arc<Vec<i16>>>> = OnceLock::new();
    C.get_or_init(|| {
        let make = |f: &dyn Fn(&mut Vec<i16>)| { let mut v = Vec::new(); f(&mut v); Arc::new(v) };
        vec![
            make(&|v| for _ in 0..3 { note(v, 3200.0, 4100.0, 0.07, 0.5, 0.0); gap(v, 0.05) }),
            make(&|v| { note(v, 2500.0, 3400.0, 0.16, 0.5, 0.0); gap(v, 0.09); note(v, 3400.0, 2300.0, 0.22, 0.45, 0.0) }),
            make(&|v| { note(v, 4200.0, 3900.0, 0.5, 0.35, 22.0); gap(v, 0.12); note(v, 3000.0, 3600.0, 0.09, 0.4, 0.0) }),
            make(&|v| for _ in 0..4 { note(v, 4600.0, 4600.0, 0.11, 0.3, 45.0); gap(v, 0.07) }),
            make(&|v| { note(v, 390.0, 360.0, 0.32, 0.6, 0.0); gap(v, 0.22); note(v, 370.0, 330.0, 0.7, 0.6, 7.0) }),
            make(&|v| { note(v, 70.0, 45.0, 0.13, 0.95, 0.0); gap(v, 0.12); note(v, 60.0, 40.0, 0.12, 0.7, 0.0) }),
        ]
    })
}

impl Game {
    /// Sob um teto de rocha (caverna ou casa): olha até 40 blocos para cima.
    fn roofed(&self, p: [f32; 3]) -> bool {
        let (x, y, z) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
        (y + 2..y + 40).any(|h| { let id = self.world.get(BlockPos::new(x, h, z)); id != 0 && self.blocks.get(id).opaque && !rc_world::block::is_leaves(id) })
    }
    pub(crate) fn tick_soundscape(&mut self) {
        let v = &self.player.vit;
        let (health, creative) = (v.health, self.player.creative);
        let Some(s) = &self.sounds else { return };
        // coração: acelera conforme a vida acaba
        if !creative && health > 0 && health <= 6 && self.ticks % (14 + health as u64 * 2) == 0 { s.clip(&clips()[5], 0.9, 0.9) }
        if self.ticks % 20 != 0 { return }
        let k = (self.ticks as u32 / 20).wrapping_add(self.seed).wrapping_mul(2654435761);
        let me = self.player.pos;
        let danger = self.zombies.iter().any(|z| (z.body.pos[0] - me[0]).hypot(z.body.pos[2] - me[2]) < 20.0);
        let pan = (k >> 8 & 255) as f32 / 255.0;
        let far = 0.12 + (k >> 16 & 63) as f32 / 400.0;   // cada canto vem de uma distância
        let (l, r) = (far * (1.0 - pan * 0.8), far * (0.2 + pan * 0.8));
        if self.roofed(me) {
            if me[1] < 60.0 && k % 4 == 0 { s.drip(0.35, k) }
            return;
        }
        if danger || self.weather.wet > 0.2 { return }   // silêncio: algo está errado
        let time = self.world.time % 24000;
        if zombie::night(time) {
            if k % 2 == 0 { s.clip(&clips()[3], l * 0.6, r * 0.6) }
            if k % 47 == 5 { s.clip(&clips()[4], l, r) }
        } else {
            // coro do amanhecer: bem mais cantos nas primeiras horas
            if k % if !(3000..23000).contains(&time) { 2 } else { 6 } == 0 { s.clip(&clips()[(k >> 24) as usize % 3], l, r) }
        }
    }
    /// Bordas escurecendo e pulsando quando a vida está no fim.
    pub(crate) fn hurt_veil(&self) -> Option<Batch> {
        let health = self.player.vit.health;
        if self.player.creative || health <= 0 || health > 6 { return None }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        let beat = (self.ticks % (14 + health as u64 * 2)) as f32 / 8.0;
        let a = ((7 - health) as f32 * 5.0 + (1.0 - beat).max(0.0) * 18.0).min(60.0) as u32;
        let step = (w.min(h) * 0.035).max(2.0);
        for i in 0..5 {   // camadas sobrepostas: degradê de fora para dentro
            let d = step * (i + 1) as f32;
            for [x0, y0, x1, y1] in [[0.0, 0.0, w, d], [0.0, h - d, w, h], [0.0, d, d, h - d], [w - d, d, w, h - d]] { quad(&mut b, x0, y0, x1, y1, 0x5000_0000 | a / 2) }
        }
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sons_e_veu() {
        assert!(clips().len() == 6 && clips().iter().all(|c| c.iter().any(|&x| x.unsigned_abs() > 2000)));
        let mut g = Game::new(&[]);
        g.player.creative = false;
        g.player.vit.health = 20;
        assert!(g.hurt_veil().is_none());
        g.player.vit.health = 3;
        assert!(g.hurt_veil().is_some());
        for _ in 0..200 { g.ticks += 1; g.tick_soundscape() }
    }
}
