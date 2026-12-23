//! Galinha: perambula, cisca, olha em volta, apanha (foge e morre), pula degraus, bate as asas ao cair e boia. Só nasce pelo ovo (sem spawn natural).
use crate::{mesh::shade, model::{cuboid, V3}};
use rc_gfx::{Batch, Pipeline};

pub struct Chicken { pub pos: [f32; 3], prev: [f32; 3], vy: f32, yaw: f32, prev_yaw: f32, turn: f32, ground: bool, moving: bool, timer: u32, rng: u32, step: f32, prev_step: f32, age: u32,
    speed: f32, peck: u32, look: f32, head_yaw: f32, prev_head: f32, hp: i32, hurt: u32, panic: u32, pub dead: u32, push: [f32; 2], pub voice: Option<bool> }

impl Chicken {
    pub fn new(pos: [f32; 3], seed: u32) -> Self {
        let yaw = (seed % 628) as f32 / 100.0;
        Self { pos, prev: pos, vy: 0.0, yaw, prev_yaw: yaw, turn: yaw, ground: false, moving: false, timer: 20, rng: seed | 1, step: 0.0, prev_step: 0.0, age: 0, speed: 0.0, peck: 0, look: 0.0, head_yaw: 0.0, prev_head: 0.0, hp: 4, hurt: 0, panic: 0, dead: 0, push: [0.0; 2], voice: None }
    }
    fn rand(&mut self) -> u32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng }
    /// Distância ao longo do raio (`dir` unitário) até a galinha viva, se ele a atravessa.
    pub fn ray(&self, eye: [f32; 3], dir: [f32; 3]) -> Option<f32> {
        if self.dead > 0 { return None }
        ray_box(eye, dir, [self.pos[0] - 0.3, self.pos[1], self.pos[2] - 0.3], [self.pos[0] + 0.3, self.pos[1] + 0.95, self.pos[2] + 0.3])
    }
    /// Golpe vindo na direção horizontal `dir`: empurra, assusta e tira vida. false = ainda invulnerável.
    pub fn hit(&mut self, dir: [f32; 2], damage: i32) -> bool {
        if self.hurt > 0 || self.dead > 0 { return false }
        let n = dir[0].hypot(dir[1]).max(0.001);
        (self.hp, self.hurt, self.panic, self.peck, self.timer) = (self.hp - damage, 10, 80, 0, 0);
        (self.push, self.vy, self.ground, self.voice) = ([dir[0] / n * 0.22, dir[1] / n * 0.22], 0.3, false, Some(true));
        if self.hp <= 0 { self.dead = 1 }
        true
    }
    /// 1 tick. `at(ponto)` = (sólido, água).
    pub fn tick(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        (self.prev, self.prev_yaw, self.prev_step) = (self.pos, self.yaw, self.step);
        self.age += 1;
        self.prev_head = self.head_yaw;
        (self.hurt, self.peck, self.panic) = (self.hurt.saturating_sub(1), self.peck.saturating_sub(1), self.panic.saturating_sub(1));
        if self.dead > 0 { self.dead += 1; self.moving = false; self.peck = 0 }
        else if self.panic > 0 {   // fuga: corre e muda de rumo toda hora
            if self.timer == 0 { self.timer = 8 + self.rand() % 10; self.turn = (self.rand() % 628) as f32 / 100.0 }
            (self.moving, self.look) = (true, 0.0);
        } else if self.timer == 0 {
            let r = self.rand() % 10;
            self.moving = r < 5;
            self.timer = 20 + self.rand() % 70;
            self.look = 0.0;
            if self.moving { self.turn = (self.rand() % 628) as f32 / 100.0 }
            else if r < 7 { self.peck = 36; self.timer = self.timer.max(40) }
            else { self.look = (self.rand() % 200) as f32 / 100.0 - 1.0 }
            if self.rand() % 6 == 0 { self.voice = Some(false) }
        }
        self.timer = self.timer.saturating_sub(1);
        self.head_yaw += (self.look - self.head_yaw).clamp(-0.3, 0.3);   // vira a cabeça em estalos curtos
        let d = (self.turn - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if self.dead == 0 { self.yaw += d.clamp(-0.25, 0.25) }
        let goal = if !self.moving { 0.0 } else if self.panic > 0 { 0.13 } else { 0.045 };
        self.speed += (goal - self.speed) * 0.3;
        let water = at([self.pos[0], self.pos[1] + 0.1, self.pos[2]]).1;
        // cai devagar (asas); na água sobe até boiar
        self.vy = if water { (self.vy + 0.02).min(0.06) } else { (self.vy - 0.08) * if self.vy < 0.0 { 0.6 } else { 0.98 } };
        let y = self.pos[1] + self.vy;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true }
        else if self.vy > 0.0 && at([self.pos[0], y + 0.8, self.pos[2]]).0 { self.vy = 0.0 }
        else { self.pos[1] = y }
        // empurrão do golpe, parando na parede
        let p = [self.pos[0] + self.push[0], self.pos[1] + 0.1, self.pos[2] + self.push[1]];
        if !at(p).0 { (self.pos[0], self.pos[2]) = (p[0], p[2]) }
        self.push = self.push.map(|v| v * 0.6);
        let mut walked = 0.0;
        if self.speed > 0.005 && self.dead == 0 {
            let v = self.speed;
            let (dx, dz) = (-self.yaw.sin(), self.yaw.cos());
            let ahead = [self.pos[0] + dx * (v + 0.25), self.pos[1] + 0.1, self.pos[2] + dz * (v + 0.25)];   // inclui o bico
            if !at(ahead).0 { self.pos[0] += dx * v; self.pos[2] += dz * v; walked = v }
            else if !at([ahead[0], ahead[1] + 1.0, ahead[2]]).0 { if self.ground || water { self.vy = 0.42 } }
            else { self.timer = 0 }
        }
        self.step += walked * 12.0;
    }
    /// Malha interpolada (px do modelo: x lado, y cima, z frente).
    pub fn mesh(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let yaw = self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t;
        let (s, c) = yaw.sin_cos();
        let age = self.age as f32 + t;
        let go = ((self.step - self.prev_step) * 2.0).min(1.0);   // 0 parada .. 1 andando
        let step = l(self.prev_step, self.step);
        let flap = if self.dead > 0 { 0.3 } else if !self.ground { (age * 2.2).sin().abs() * 1.4 } else if self.panic > 0 { (age * 2.6).sin().abs() * 0.7 }
            else if self.age % 230 < 12 { (age * 2.0).sin().abs() * 0.9 } else { 0.0 };   // de vez em quando se sacode
        // ciscada: desce rápido e dá 3 bicadas no chão
        let pk = if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 6.0).min(1.0).min((36.0 - u).max(0.0) / 6.0) } else { 0.0 };
        let neck = pk * (1.75 + 0.3 * (age * 1.4).sin());
        // cabeça "parada no ar" enquanto o corpo passa por baixo, depois um bote para a frente
        let u = (step / std::f32::consts::PI).rem_euclid(1.0);
        let thrust = if u < 0.72 { 1.0 - 2.0 * u / 0.72 } else { let k = (u - 0.72) / 0.28; k * k * (6.0 - 4.0 * k) - 1.0 };
        let fall = ((self.dead as f32 + t - 1.0).max(0.0) / 9.0).min(1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.57 + step.sin() * 0.07 * go).sin_cos();   // ginga e tombo ao morrer
        let tip = pk * 0.45;
        let (ts, tc) = tip.sin_cos();
        let breath = (age * 0.2).sin() * 0.12;
        let up = step.sin().abs() * 0.5 * go;
        let world = |p: V3| -> V3 {
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 3.0 * fall);
            let p = [x / 16.0, y / 16.0, p[2] / 16.0];
            [feet[0] + p[0] * c - p[2] * s, feet[1] + p[1], feet[2] + p[0] * s + p[2] * c]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.hurt > 0 || self.dead > 0;
        let mut part = |min: V3, max: V3, tf: &dyn Fn(V3) -> V3, col: u32| {
            let col = if red { col & 0xFF00_00FF | (col >> 1) & 0x007F_7F00 } else { col };
            cuboid(b, min, max, &|p| world(tf(p)), &|_, n| Some((shade(col, light * lit(n)), 0)))
        };
        // tronco: inclina para a frente em torno do quadril (ciscar)
        let body = |p: V3| { let (y, z) = (p[1] - 6.0, p[2]); [p[0], 6.0 + y * tc - z * ts + up, y * ts + z * tc] };
        part([-3.0, 5.0, -4.0], [3.0, 11.0 + breath, 3.5], &body, 0xF2F2F2FF);
        part([-2.0, 8.0, -5.5], [2.0, 12.0, -4.0], &body, 0xE8E8E8FF);   // rabo
        part([-1.0, 11.0, -6.0], [1.0, 13.5, -4.5], &body, 0xDCDCDCFF);
        // pescoço e cabeça
        let (ns, nc) = neck.sin_cos();
        let (hs, hc) = l(self.prev_head, self.head_yaw).sin_cos();
        let base = body([0.0, 9.5, 3.0]);
        let head = |p: V3| {
            let (x, z) = (p[0] * hc - (p[2] - 4.0) * hs, p[0] * hs + (p[2] - 4.0) * hc + 4.0);
            let (y, z) = (p[1] - 9.5, z - 3.0);
            [x, base[1] + y * nc - z * ns, base[2] + y * ns + z * nc + thrust * 1.6 * go]
        };
        part([-1.5, 8.5, 2.5], [1.5, 12.0, 4.5], &head, 0xEEEEEEFF);
        part([-2.0, 11.0, 3.0], [2.0, 15.0, 6.0], &head, 0xFFFFFFFF);
        part([-1.5, 12.0, 6.0], [1.5, 13.5, 8.0], &head, 0xE8A33DFF);
        part([-1.0, 10.0, 5.8], [1.0, 12.0, 6.8], &head, 0xC8302AFF);   // barbela
        part([-0.5, 15.0, 3.5], [0.5, 16.2, 5.5], &head, 0xC8302AFF);   // crista
        let eye = if self.dead > 0 || self.age % 70 < 3 { 0xB8B8B8FF } else { 0x151515FF };   // pisca
        for side in [-1.0f32, 1.0] {
            part([side * 2.0 - 0.1, 13.0, 4.0], [side * 2.0 + 0.1, 14.0, 5.0], &head, eye);
            let (fs, fc) = (flap * side).sin_cos();
            let wing = |p: V3| { let (x, y) = (p[0] - side * 3.0, p[1] - 10.0); body([side * 3.0 + x * fc - y * fs, 10.0 + x * fs + y * fc, p[2]]) };
            part([side * 3.5 - 0.5, 6.5, -3.0], [side * 3.5 + 0.5, 10.0, 2.5], &wing, 0xD8D8D8FF);
            part([side * 3.5 - 0.4, 7.0, -4.8], [side * 3.5 + 0.4, 9.0, -3.0], &wing, 0xC4C4C4FF);
            // perna em 2 partes: a coxa balança e, no ar, a canela dobra para trás e o pé sai do chão
            let ph = step + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            let (a, lift) = if self.ground { (ph.sin() * 0.45 * go, ph.cos().max(0.0) * go) } else { (-0.4, 0.6) };
            let turn = |p: V3, y0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, z) = (p[1] - y0, p[2]); [p[0], y0 + y * c + z * s, z * c - y * s] };
            let drop = 5.5 * (1.0 - a.cos());   // o pé de apoio não sai do chão
            let thigh = |p: V3| { let q = turn(p, 5.5, a); [q[0], q[1] - drop, q[2]] };
            let knee = thigh([side * 1.5, 3.0, 0.0]);
            let shin = |p: V3| { let q = turn(p, 3.0, a - lift * 0.9); [q[0], q[1] - 3.0 + knee[1], q[2] + knee[2]] };
            part([side * 1.5 - 0.8, 3.0, -0.8], [side * 1.5 + 0.8, 6.0, 0.8], &thigh, 0xE4E4E4FF);
            part([side * 1.5 - 0.4, 0.0, -0.4], [side * 1.5 + 0.4, 3.2, 0.4], &shin, 0xE8A33DFF);
            // pé sempre deitado, preso na ponta da canela
            let tip = shin([side * 1.5, 0.0, 0.0]);
            let foot = |p: V3| [p[0], p[1] + tip[1].max(0.0), p[2] + tip[2]];
            part([side * 1.5 - 1.1, 0.0, -0.4], [side * 1.5 + 1.1, 0.5, 0.6], &foot, 0xD8922FFF);
            for toe in [-0.8f32, 0.0, 0.8] { part([side * 1.5 + toe - 0.3, 0.0, 0.6], [side * 1.5 + toe + 0.3, 0.5, 2.0], &foot, 0xD8922FFF) }
        }
    }
}

/// Entrada do raio na caixa (método das fatias).
pub fn ray_box(o: [f32; 3], d: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let (mut a, mut b) = (0f32, f32::MAX);
    for i in 0..3 {
        let inv = 1.0 / if d[i].abs() < 1e-6 { 1e-6 } else { d[i] };
        let (x, y) = ((lo[i] - o[i]) * inv, (hi[i] - o[i]) * inv);
        (a, b) = (a.max(x.min(y)), b.min(x.max(y)));
    }
    (a <= b).then_some(a)
}

pub fn batch(list: &[Chicken], t: f32, light: &dyn Fn([f32; 3]) -> f32) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    for c in list { c.mesh(&mut b, t, light(c.pos)) }
    b
}

#[cfg(test)]
mod tests {
    #[test]
    fn galinha_cai_e_fica_no_chao() {
        let mut c = super::Chicken::new([0.5, 6.0, 0.5], 7);
        for _ in 0..400 { c.tick(&|p| (p[1] < 4.0, false)) }
        assert_eq!(c.pos[1], 4.0);
        assert!(c.pos[0] != 0.5 || c.pos[2] != 0.5, "não andou");
    }
    #[test]
    fn galinha_apanha_e_morre() {
        let mut c = super::Chicken::new([0.5, 4.0, 0.5], 7);
        assert!(c.ray([0.5, 5.6, -1.5], [0.0, -0.6, 0.8]).is_some());
        let mut e = super::Chicken::new([0.5, 4.0, 0.5], 7);
        e.hit([0.0, 1.0], 1); e.tick(&|p| (p[1] < 4.0, false));
        assert!(e.pos[2] > 0.6, "sem empurrão");
        for _ in 0..4 { assert!(c.hit([0.0, 1.0], 1)); assert!(!c.hit([0.0, 1.0], 1)); for _ in 0..12 { c.tick(&|p| (p[1] < 4.0, false)) } }
        assert!(c.dead > 0, "não morreu");
    }
}
