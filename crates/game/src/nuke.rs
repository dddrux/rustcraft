//! Bomba nuclear: pavio, cratera em ondas (uma casca a cada 3 ticks) e cogumelo 3D procedural.
use crate::model::cuboid;
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::block::*;

const FUSE: u32 = 80;
const LIFE: u32 = 220;
const SHELLS: [f32; 6] = [0.0, 7.0, 12.0, 16.0, 19.0, 22.0];

#[derive(Default)]
pub struct State { bombs: Vec<(BlockPos, u32)>, blasts: Vec<(BlockPos, u32)>, pub(crate) booms: Vec<([f32; 3], f32, u32)> }

fn hash(x: i32, y: i32, z: i32) -> u32 {
    let h = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663) ^ (z as u32).wrapping_mul(83492791);
    (h ^ h >> 13).wrapping_mul(1274126177) >> 8
}
fn rnd(i: u32, k: i32) -> f32 { (hash(i as i32, k, 7) & 255) as f32 / 255.0 }
fn lerp(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    [24, 16, 8, 0].iter().fold(0, |o, &s| o | ((((a >> s & 255) as f32) * (1.0 - t) + ((b >> s & 255) as f32) * t) as u32) << s)
}
/// Branco → amarelo → laranja → vermelho → fumaça.
fn heat(t: f32) -> u32 {
    const C: [u32; 6] = [0xFFFFF0FF, 0xFFE860FF, 0xFF9A20FF, 0xD84010FF, 0x6A4038FF, 0x4A4648FF];
    let x = t.clamp(0.0, 0.999) * 5.0;
    lerp(C[x as usize], C[x as usize + 1], x.fract())
}
pub(crate) fn batch(pipeline: Pipeline) -> Batch { Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline, vertices: vec![], indices: vec![], id: 0 } }
/// Cubo com luz por face (topo claro, base escura) para ter volume.
pub(crate) fn cube(b: &mut Batch, c: [f32; 3], h: [f32; 3], col: u32) {
    cuboid(b, [c[0] - h[0], c[1] - h[1], c[2] - h[2]], [c[0] + h[0], c[1] + h[1], c[2] + h[2]], &|p| p, &|f, _| {
        let k = [0.82, 0.9, 0.62, 1.0, 0.72, 0.78][f];
        let s = |sh: u32| (((col >> sh & 255) as f32 * k) as u32) << sh;
        Some((s(24) | s(16) | s(8) | col & 255, 0))
    });
}

impl Game {
    /// Isqueiro: acende a bomba mirada; no resto só solta faíscas.
    pub(crate) fn ignite(&mut self) {
        let Some(h) = self.player.target(&self.world) else { return };
        self.anim.punch();
        self.player.wear_slot(self.player.hotbar.sel, 1);
        if let Some(s) = &self.sounds { s.click() }
        if self.world.get(h.pos) == NUKE && !self.guest() && self.nuke.bombs.len() < 16 {
            self.world.set(h.pos, AIR);
            self.nuke.bombs.push((h.pos, FUSE));
        }
        let id = self.world.get(h.pos);
        if is_bomb(id) && !self.guest() { self.arm(h.pos, id, 0) }
        else if id != AIR && !self.guest() && self.world.get(h.prev) == AIR { self.light_fire(h.prev) }
        self.sparks([h.prev.x as f32 + 0.5, h.prev.y as f32 + 0.2, h.prev.z as f32 + 0.5], true);
    }

    pub(crate) fn tick_nukes(&mut self) {
        self.tick_booms();
        let mut go = vec![];
        for i in 0..self.nuke.bombs.len() {
            let (p, t) = self.nuke.bombs[i];
            self.nuke.bombs[i].1 = t - 1;
            if t == 1 { go.push(p) }
            let at = [p.x as f32 + 0.5, p.y as f32 + 1.5, p.z as f32 + 0.5];
            let n = t * 31 + i as u32;
            self.particle(at, [(rnd(n, 1) - 0.5) * 0.08, 0.1, (rnd(n, 2) - 0.5) * 0.08], 12, if t % 2 == 0 { 0xFFE060FF } else { 0x909090FF }, 0.07, -0.001);
            // bipe que acelera
            if t % (2 + t / 8) == 0 { if let Some(s) = &self.sounds { s.click() } }
        }
        self.nuke.bombs.retain(|b| b.1 > 0);
        for p in go { self.detonate(p) }
        for i in 0..self.nuke.blasts.len() {
            let (c, age) = self.nuke.blasts[i];
            if age % 3 == 0 && age / 3 < 5 { self.wave(c, (age / 3) as usize) }
            self.nuke.blasts[i].1 += 1;
        }
        self.nuke.blasts.retain(|b| b.1 < LIFE);
    }

    fn detonate(&mut self, c: BlockPos) {
        if self.nuke.blasts.len() >= 3 { self.nuke.blasts.remove(0); }
        self.nuke.blasts.push((c, 0));
        let o = [c.x as f32 + 0.5, c.y as f32 + 0.5, c.z as f32 + 0.5];
        // destroços com a cor dos blocos vizinhos
        for (dx, dy, dz) in [(0, -1, 0), (3, -1, 2), (-3, -1, -2), (2, -1, -4), (-2, -1, 4)] {
            let p = BlockPos::new(c.x + dx, c.y + dy, c.z + dz);
            let id = self.world.get(p);
            if id != AIR { self.burst(id, p) }
        }
        for i in 0..180u32 {
            let (a, s) = (rnd(i, 3) * std::f32::consts::TAU, 0.3 + rnd(i, 4) * 0.9);
            let col = [0xFFD040FF, 0xFF7018FF, 0x3A302CFF, 0x6A5A48FF][i as usize % 4];
            self.particle(o, [a.cos() * s, 0.25 + rnd(i, 5) * 1.1, a.sin() * s], 40 + (rnd(i, 6) * 50.0) as u32, col, 0.15 + rnd(i, 8) * 0.25, 0.04);
        }
        let dist = |q: [f32; 3]| (0..3).map(|i| (q[i] - o[i]).powi(2)).sum::<f32>().sqrt();
        self.zombies.retain(|z| dist(z.body.pos) > 32.0);
        self.people.retain(|h| dist(h.body.pos) > 32.0);
        for a in &mut self.chickens { if dist(a.pos) < 36.0 { a.hit([a.pos[0] - o[0], a.pos[2] - o[2]], 1000); } }
        let d = dist(self.player.pos);
        let k = (1.0 - d / 45.0).max(0.0);
        if k > 0.0 {
            self.player.damage((k * 40.0) as i32);
            for i in [0, 2] { self.player.vel[i] += (self.player.pos[i] - o[i]) / d.max(1.0) * k * 1.8 }
            self.player.vel[1] += k * 0.9;
        }
        if let Some(s) = &self.sounds { s.boom((1.0 - d / 200.0).clamp(0.2, 1.0)) }
    }

    fn wave(&mut self, c: BlockPos, i: usize) {
        self.world.blast(c, SHELLS[i], SHELLS[i + 1], |p, id, d| {
            if id == BEDROCK { return None }
            let n = hash(p.x, p.y, p.z);
            // borda da cratera: irregular e queimada
            if i == 4 && p.y <= c.y && id != WATER && d > 19.5 + (n % 3) as f32 * 0.5 && self::solid(id) {
                return Some(match n % 11 { 0 => MAGMA, 1..=3 => COBBLE, 4..=6 => GRAVEL, _ => DIRT });
            }
            Some(AIR)
        });
        if i == 4 {   // onda de choque: arranca folhas, plantas e tochas e queima a grama
            self.world.blast(c, SHELLS[5], 34.0, |p, id, _| {
                if is_leaves(id) || is_plant(id) || is_torch(id) { Some(AIR) }
                else if id == GRASS && hash(p.x, p.y, p.z) % 3 != 0 { Some(DIRT) }
                else { None }
            });
            self.scatter_fire(c, 24.0, 60);
        }
    }

    fn near(&self, c: BlockPos, range: f32) -> f32 {
        let p = self.player.pos;
        (1.0 - (p[0] - c.x as f32).hypot(p[2] - c.z as f32) / range).max(0.0)
    }
    pub(crate) fn shake(&self) -> f32 {
        self.nuke.blasts.iter().map(|&(c, a)| (1.0 - a as f32 / 70.0).max(0.0) * self.near(c, 140.0)).sum::<f32>().min(1.0) * 0.45 + self.weather.shake() + self.kick + self.boom_shake()
    }
    pub(crate) fn nuke_flash(&self) -> Option<Batch> {
        let k = self.nuke.blasts.iter().map(|&(c, a)| (1.0 - (a as f32 + self.alpha) / 22.0).max(0.0) * self.near(c, 200.0)).fold(0.0f32, f32::max);
        if k <= 0.0 { return None }
        let mut b = batch(Pipeline::Ui);
        crate::hud::quad(&mut b, 0.0, 0.0, self.size.0 as f32, self.size.1 as f32, lerp(0xFF902000, 0xFFFFF0F0, k));
        Some(b)
    }

    pub(crate) fn nuke_batches(&self, out: &mut Vec<Batch>) {
        self.boom_batches(out);
        if self.nuke.bombs.is_empty() && self.nuke.blasts.is_empty() { return }
        let (mut solid, mut glow) = (batch(Pipeline::Cutout), batch(Pipeline::Translucent));
        // bomba armada em 3D: corpo, ogiva, faixas e aletas, piscando
        for &(p, t) in &self.nuke.bombs {
            let flash = if t / (1 + t / 16) % 2 == 0 { 0.6 } else { 0.0 };
            let (x, y, z) = (p.x as f32 + 0.5, p.y as f32, p.z as f32 + 0.5);
            let mut part = |dy: f32, h: [f32; 3], col: u32| cube(&mut solid, [x, y + dy, z], h, lerp(col, 0xFFFFFFFF, flash));
            part(0.62, [0.32, 0.36, 0.32], 0x56633CFF);
            part(0.62, [0.34, 0.08, 0.34], 0xF2C21CFF);
            part(1.08, [0.25, 0.10, 0.25], 0x6A784CFF);
            part(1.25, [0.15, 0.07, 0.15], 0xD02818FF);
            part(0.20, [0.20, 0.08, 0.20], 0x333B24FF);
            part(0.14, [0.46, 0.14, 0.05], 0x2A2F20FF);
            part(0.14, [0.05, 0.14, 0.46], 0x2A2F20FF);
        }
        for &(c, age) in &self.nuke.blasts {
            let t = age as f32 + self.alpha;
            let o = [c.x as f32 + 0.5, c.y as f32, c.z as f32 + 0.5];
            let fade = ((LIFE as f32 - t) / 70.0).clamp(0.0, 1.0);
            let alpha = |col: u32, a: f32| col & 0xFFFF_FF00 | (a * fade * 255.0).clamp(0.0, 255.0) as u32;
            let grow = |dur: f32| { let k = (t / dur).min(1.0); 1.0 - (1.0 - k) * (1.0 - k) };
            // bola de fogo
            if t < 40.0 {
                let r = 3.0 + grow(18.0) * 13.0;
                for i in 0..48u32 {
                    let y = 1.0 - (i as f32 + 0.5) / 48.0;
                    let (a, w) = (i as f32 * 2.4 + t * 0.03, (1.0 - y * y).sqrt());
                    let s = r * (0.2 + rnd(i, 1) * 0.12);
                    cube(&mut glow, [o[0] + a.cos() * w * r, o[1] + y * r, o[2] + a.sin() * w * r], [s; 3], alpha(heat(t / 55.0 + rnd(i, 2) * 0.15), 0.9 - t / 60.0));
                }
                cube(&mut glow, [o[0], o[1] + r * 0.4, o[2]], [r * 0.45; 3], alpha(0xFFFFF0FF, 1.0 - t / 40.0));
            }
            // anel de choque no chão
            if t < 45.0 {
                let r = 4.0 + t * 1.5;
                for i in 0..56u32 {
                    let a = i as f32 / 56.0 * std::f32::consts::TAU;
                    cube(&mut glow, [o[0] + a.cos() * r, o[1] + 0.8, o[2] + a.sin() * r], [1.0 + r * 0.025, 0.6 + rnd(i, 3) * 1.4, 1.0 + r * 0.025], alpha(0xF0E8D8FF, 0.7 * (1.0 - t / 45.0)));
                }
            }
            // cogumelo: coluna, chapéu em toro que revira e colarinho
            if t > 8.0 {
                let top = 6.0 + grow(90.0) * 34.0 + t * 0.03;
                for i in 0..36u32 {
                    let h = (i as f32 / 36.0 + t * 0.006).fract();
                    let a = i as f32 * 2.4 + t * 0.05;
                    let w = 1.5 + (h - 0.5).powi(2) * 9.0;
                    let s = 1.4 + rnd(i, 4) * 1.2;
                    cube(solid_or(&mut solid, &mut glow, fade), [o[0] + a.cos() * w, o[1] + h * top, o[2] + a.sin() * w], [s; 3], alpha(heat(t / 130.0 + 0.3 - h * 0.15 + rnd(i, 5) * 0.2), 1.0));
                }
                let (big, tube) = (4.0 + grow(100.0) * 12.0, 2.0 + grow(70.0) * 3.5);
                for i in 0..90u32 {
                    let a = (i / 5) as f32 / 18.0 * std::f32::consts::TAU + (i / 5) as f32 * 0.01;
                    let roll = (i % 5) as f32 * 1.2566 - t * 0.07;
                    let r = big + roll.cos() * tube;
                    let y = o[1] + top + roll.sin() * tube * 0.8;
                    let s = tube * (0.45 + rnd(i, 6) * 0.2);
                    let hot = t / 120.0 + 0.2 + roll.sin() * 0.18 + rnd(i, 7) * 0.12;
                    cube(solid_or(&mut solid, &mut glow, fade), [o[0] + a.cos() * r, y, o[2] + a.sin() * r], [s; 3], alpha(heat(hot), 1.0));
                }
                cube(solid_or(&mut solid, &mut glow, fade), [o[0], o[1] + top + 1.0, o[2]], [big * 0.75, tube, big * 0.75], alpha(heat(t / 110.0 + 0.1), 1.0));
                for i in 0..24u32 {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU - t * 0.02;
                    let r = 3.0 + grow(60.0) * 6.0;
                    cube(&mut glow, [o[0] + a.cos() * r, o[1] + top * 0.6, o[2] + a.sin() * r], [1.3, 0.5, 1.3], alpha(0xD8D0C8FF, 0.5));
                }
            }
        }
        out.extend([solid, glow].into_iter().filter(|b| !b.vertices.is_empty()));
    }
}
/// Fumaça opaca (com z-buffer) até começar a sumir; depois vira translúcida.
fn solid_or<'a>(solid: &'a mut Batch, glow: &'a mut Batch, fade: f32) -> &'a mut Batch { if fade >= 1.0 { solid } else { glow } }
fn solid(id: u16) -> bool { !is_leaves(id) && !is_log(id) && !is_plant(id) && !is_torch(id) && !is_shaped(id) }

#[cfg(test)] mod t { use super::*;
    #[test] fn blast_crater_keeps_bedrock() {
        let mut w = rc_world::World::flat(3);
        let top = (0..255).rev().find(|&y| w.get(BlockPos::new(0, y, 0)) != AIR).unwrap();
        let c = BlockPos::new(0, top, 0);
        assert!(w.blast(c, 0.0, 12.0, |_, id, _| (id != BEDROCK).then_some(AIR)) > 0);
        assert_eq!(w.get(c), AIR);
        assert!(!w.take_dirty().is_empty());
    }
}
