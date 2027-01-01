//! Pesca como no Minecraft: a boia é arremessada com gravidade, para no chão ou boia na água; puxe na fisgada.
use crate::{model::cuboid, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::block::{FISHING_ROD, RAW_FISH, SEAWEED, WATER};

/// Ticks em que o peixe fica preso ao anzol.
const BITE: u32 = 30;
/// Distância em que a linha arrebenta.
const REACH: f32 = 32.0;
/// Ticks em que o peixe (ou a boia vazia) voa de volta.
const REEL: u32 = 14;

/// Recolhida: de onde saiu, o que veio (0 = nada) e há quantos ticks.
#[derive(Clone, Copy)]
pub(crate) struct Reel { from: [f32; 3], item: u16, t: u32 }

#[derive(Clone, Copy)]
pub(crate) struct Bobber { pos: [f32; 3], prev: [f32; 3], vel: [f32; 3], wait: u32, age: u32, /// ticks desde que caiu na água (0 = fora)
    wet: u32 }

/// Ponto `f` (0..1) na borda de um quadrado de meio-lado 1.
pub(crate) fn square(f: f32) -> (f32, f32) {
    let (side, k) = ((f * 4.0) as u32 % 4, (f * 4.0).fract() * 2.0 - 1.0);
    match side { 0 => (k, -1.0), 1 => (1.0, k), 2 => (-k, 1.0), _ => (-1.0, -k) }
}

impl Game {
    fn block_at(&self, q: [f32; 3]) -> u16 { self.world.get(BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32)) }
    /// 5 a 30 segundos, como no Minecraft.
    fn wait_time(&self) -> u32 { BITE + 100 + (self.ticks as u32).wrapping_mul(2654435761) % 500 }
    /// Botão direito com a vara. `true` = usado.
    pub(crate) fn use_rod(&mut self) -> bool {
        if self.player.hotbar.held() != FISHING_ROD { return false }
        match self.bobber.take() {
            Some(b) => {
                let mut item = 0;
                if b.wet > 0 && b.wait <= BITE {   // fisgou: vem peixe, às vezes alga
                    item = if self.ticks % 6 == 0 { SEAWEED } else { RAW_FISH };
                    if self.player.hotbar.inv.give(item) { self.player.hotbar.sync() }
                    else { self.spawn(item, self.player.pos, [0.0; 2], 10, 1) }
                    if !self.player.creative { self.player.vit.xp += 1 + (self.ticks % 6) as u32 }
                    self.water_splash(b.pos, 1.5);
                    self.player.wear_slot(self.player.hotbar.sel, 1);
                }
                if b.wet > 0 && item == 0 { self.water_splash(b.pos, 0.4) }
                self.reel = Some(Reel { from: b.pos, item, t: 0 });
            }
            None => {
                let p = &self.player;
                let (dir, pos) = (p.dir(), [p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]]);
                let vel = [dir[0] * 0.9, dir[1] * 0.9 + 0.1, dir[2] * 0.9];
                self.reel = None;
                self.bobber = Some(Bobber { pos, prev: pos, vel, wait: self.wait_time(), age: 0, wet: 0 });
            }
        }
        true
    }
    pub(crate) fn tick_fishing(&mut self) {
        if let Some(r) = &mut self.reel { r.t += 1; if r.t >= REEL { self.reel = None } }
        let Some(mut b) = self.bobber else { return };
        let p = self.player.pos;
        // guardou a vara ou a linha arrebentou
        if self.player.hotbar.held() != FISHING_ROD || (p[0] - b.pos[0]).hypot(p[2] - b.pos[2]) > REACH || (p[1] - b.pos[1]).abs() > REACH { self.bobber = None; return }
        b.prev = b.pos;
        b.age += 1;
        if b.wet > 0 && self.block_at([b.pos[0], b.pos[1] - 0.1, b.pos[2]]) != WATER { b.wet = 0 }
        if b.wet == 0 {
            b.vel[1] -= 0.03;
            // em passos curtos, para não atravessar blocos
            let steps = (b.vel.iter().map(|v| v.abs()).fold(0.0, f32::max) / 0.2).ceil().max(1.0) as u32;
            for _ in 0..steps {
                let next: [f32; 3] = std::array::from_fn(|i| b.pos[i] + b.vel[i] / steps as f32);
                let id = self.block_at(next);
                if id == WATER {
                    let mut top = next[1].floor();
                    while self.block_at([next[0], top + 1.0, next[2]]) == WATER { top += 1.0 }
                    (b.pos, b.vel, b.wet, b.wait) = ([next[0], top + 0.88, next[2]], [0.0; 3], 1, self.wait_time());
                    self.water_splash(b.pos, 1.0);
                    if let Some(s) = &self.sounds { s.swim() }
                    break
                }
                if self.blocks.get(id).opaque { b.vel = [0.0; 3]; break }   // caiu no chão
                b.pos = next;
            }
            b.vel = b.vel.map(|v| v * 0.92);
        } else {
            b.wet += 1;
            b.wait -= 1;
            if b.wait == BITE {
                self.water_splash(b.pos, 0.8);
                if let Some(s) = &self.sounds { s.splash() }
            }
            if b.wet == 5 { self.water_jet(b.pos, 1.0) }
            if b.wait == BITE - 4 { self.water_jet(b.pos, 0.8) }
            if b.wait == 0 { b.wait = self.wait_time() }   // escapou: outro virá
        }
        self.bobber = Some(b);
    }
    /// Boia, linha, ondas, peixe rondando e a recolhida em arco.
    pub(crate) fn fishing_batch(&self, tip: Option<[f32; 3]>) -> Batch {
        let mut out = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
        if self.bobber.is_none() && self.reel.is_none() { return out }
        let p = &self.player;
        let (t, d) = (self.ticks as f32 + self.alpha, p.dir());
        // ponta da vara desenhada; sem ela (item fora da mão), um ponto à frente e à direita da câmera
        let right = [-p.yaw.cos(), 0.0, -p.yaw.sin()];
        let hand: [f32; 3] = tip.unwrap_or_else(|| std::array::from_fn(|i| p.cam[i] + d[i] * 0.9 + right[i] * 0.35 + if i == 1 { p.eye_h() - 0.1 } else { 0.0 }));
        // caixa de meia-largura `r` entre as alturas `h`, centrada em `c`
        macro_rules! cube { ($c:expr, $r:expr, $h:expr, $col:expr) => {{ let (c, r, h, col): ([f32; 3], f32, [f32; 2], u32) = ($c, $r, $h, $col); cuboid(&mut out, [-r, h[0], -r], [r, h[1], r], &|p| std::array::from_fn(|i| c[i] + p[i]), &|_, _| Some((col, 0))) }} }
        let dot = |c: [f32; 3], x: f32, y: f32, z: f32| [c[0] + x, c[1] + y, c[2] + z];
        // linha como no Minecraft: preta, fina e contínua, 16 trechos da boia à ponta, altura em (f²+f)/2
        macro_rules! line { ($to:expr) => {{
            let from = [$to[0], $to[1] + 0.22, $to[2]];
            let at = |f: f32| -> [f32; 3] { std::array::from_fn(|i| from[i] + (hand[i] - from[i]) * if i == 1 { (f * f + f) * 0.5 } else { f }) };
            for k in 0..16 {
                let (a, b) = (at(k as f32 / 16.0), at((k + 1) as f32 / 16.0));
                let v: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
                let flat = v[0].hypot(v[2]);
                let side = if flat > 1e-5 { [-v[2] / flat, 0.0, v[0] / flat] } else { [1.0, 0.0, 0.0] };
                let up = [side[1] * v[2] - side[2] * v[1], side[2] * v[0] - side[0] * v[2], side[0] * v[1] - side[1] * v[0]];
                let n = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt().max(1e-6);
                cuboid(&mut out, [-0.003, -0.003, 0.0], [0.003, 0.003, 1.0], &|q| std::array::from_fn(|i| a[i] + side[i] * q[0] + up[i] / n * q[1] + v[i] * q[2]), &|_, _| Some((0x101010FF, 0)));
            }
        }} }
        macro_rules! float { ($at:expr) => {
            cube!($at, 0.085, [-0.07, 0.04], 0xF4F4F4FF);
            cube!($at, 0.095, [0.04, 0.065], 0x202028FF);
            cube!($at, 0.08, [0.065, 0.15], 0xE0303AFF);
            cube!($at, 0.018, [0.15, 0.26], 0xFFD23BFF);
        } }
        // anel de ondas na superfície
        macro_rules! ring { ($c:expr, $r:expr, $s:expr, $col:expr) => {
            for k in 0..28 {
                let (x, z) = square(k as f32 / 28.0);
                cube!(dot($c, x * $r, 0.0, z * $r), $s, [0.0, 0.012], $col);
            }
        } }
        if let Some(b) = self.bobber {
            let bite = b.wet > 0 && b.wait <= BITE;
            let mut at: [f32; 3] = std::array::from_fn(|i| b.prev[i] + (b.pos[i] - b.prev[i]) * self.alpha);
            if b.wet > 0 {
                // balanço: assenta depois de cair; afunda aos trancos na fisgada
                let age = b.wet as f32 + self.alpha;
                let settle = (-age * 0.18).exp() * (age * 1.3).sin() * 0.12;
                at[1] += if bite { -0.16 + (t * 1.7).sin() * 0.06 } else { (t * 0.12).sin() * 0.02 + settle };
            }
            float!(at);
            line!(at);
            if b.wet > 0 {
                for n in 0..2 {
                    let f = (t / if bite { 10.0 } else { 34.0 } + n as f32 * 0.5).fract();
                    ring!(b.pos, 0.14 + f * if bite { 0.8 } else { 0.55 }, 0.022 * (1.0 - f) + 0.004, 0xCFE8FFFF);
                }
                // sombra do peixe: chega girando cada vez mais perto
                let near = b.wait.saturating_sub(BITE) as f32 - self.alpha;
                if !bite && near < 50.0 {
                    let (r, a) = (0.25 + near * 0.025, t * 0.16);
                    for n in 0..5 {
                        let (a, w) = (a - n as f32 * 0.16 / r, [0.07, 0.09, 0.07, 0.045, 0.02][n]);
                        cube!(dot(b.pos, a.cos() * r, 0.0, a.sin() * r), w, [0.004, 0.02], 0x1E3A5AFF);
                    }
                    ring!(dot(b.pos, a.cos() * r, 0.0, a.sin() * r), 0.14, 0.008, 0x9CC8F0FF);
                }
                if bite {
                    // bolhas e o aviso "!"
                    for n in 0..8 {
                        let f = (t / 9.0 + n as f32 * 0.37).fract();
                        let a = n as f32 * 2.4;
                        cube!(dot(b.pos, a.cos() * 0.2, f * 0.3, a.sin() * 0.2), 0.024 * (1.0 - f) + 0.006, [0.0, 0.035], 0xE8F6FFFF);
                    }
                    let hop = (t * 0.5).sin().abs() * 0.08;
                    cube!(dot(b.pos, 0.0, hop, 0.0), 0.045, [0.55, 0.85], 0xFFD23BFF);
                    cube!(dot(b.pos, 0.0, hop, 0.0), 0.045, [0.42, 0.5], 0xFFD23BFF);
                }
            }
        }
        if let Some(r) = self.reel {
            let k = ((r.t as f32 + self.alpha) / REEL as f32).min(1.0);
            let arc = |k: f32| -> [f32; 3] {
                let mut q: [f32; 3] = std::array::from_fn(|i| r.from[i] + (hand[i] - r.from[i]) * k);
                q[1] += (k * std::f32::consts::PI).sin() * if r.item == 0 { 0.7 } else { 1.8 };
                q
            };
            let at = arc(k);
            line!(at);
            if r.item == 0 { float!(at); }
            else if r.item == SEAWEED {
                for n in 0..5 {
                    let sway = (t * 0.9 + n as f32).sin() * 0.05;
                    cube!(dot(at, sway, -(n as f32) * 0.09, 0.0), 0.045, [-0.09, 0.0], if n % 2 == 0 { 0x2E7A3CFF } else { 0x46A050FF });
                }
            } else {
                // peixe se debatendo: fatias ao longo de uma direção que gira
                let a = t * 0.55;
                let fish = [(0.17, 0.035, 0x8FB8D0FF), (0.09, 0.07, 0x8FB8D0FF), (0.0, 0.085, 0x7AA6C4FF), (-0.09, 0.06, 0x8FB8D0FF), (-0.16, 0.025, 0x4A6E8AFF), (-0.22, 0.055, 0x4A6E8AFF)];
                for (n, (x, h, col)) in fish.into_iter().enumerate() {
                    let flap = if n >= 4 { (t * 2.2).sin() * 0.05 } else { 0.0 };
                    let c = dot(at, a.cos() * x - a.sin() * flap, 0.0, a.sin() * x + a.cos() * flap);
                    cube!(c, 0.045, [-h, h], col);
                    if n == 1 { cube!(dot(c, 0.0, 0.02, 0.0), 0.05, [0.0, 0.03], 0x101018FF) }
                }
            }
            // gotas que ficam para trás no rastro
            for n in 1..10 {
                let back = k - n as f32 * 0.05;
                if back <= 0.0 { break }
                let mut q = arc(back);
                q[1] -= n as f32 * n as f32 * 0.008;
                let a = n as f32 * 2.4;
                cube!(dot(q, a.cos() * 0.08, 0.0, a.sin() * 0.08), 0.018, [-0.02, 0.02], 0xA8D4FFFF);
            }
            // onda que sobra onde saiu da água
            ring!(r.from, 0.2 + k * 1.1, 0.03 * (1.0 - k) + 0.004, 0xCFE8FFFF);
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
        while g.bobber.unwrap().wet == 0 || g.bobber.unwrap().wait > BITE { g.tick_fishing() }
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
