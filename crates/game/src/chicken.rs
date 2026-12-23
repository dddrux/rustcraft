//! Galinha: perambula, pula degraus, bate as asas ao cair e boia. Só nasce pelo ovo (sem spawn natural).
use crate::{mesh::shade, model::{paint, V3}};
use rc_gfx::{Batch, Pipeline};

pub struct Chicken { pub pos: [f32; 3], prev: [f32; 3], vy: f32, yaw: f32, prev_yaw: f32, turn: f32, ground: bool, moving: bool, timer: u32, rng: u32, step: f32, prev_step: f32, age: u32 }

impl Chicken {
    pub fn new(pos: [f32; 3], seed: u32) -> Self {
        let yaw = (seed % 628) as f32 / 100.0;
        Self { pos, prev: pos, vy: 0.0, yaw, prev_yaw: yaw, turn: yaw, ground: false, moving: false, timer: 20, rng: seed | 1, step: 0.0, prev_step: 0.0, age: 0 }
    }
    fn rand(&mut self) -> u32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng }
    /// 1 tick. `at(ponto)` = (sólido, água).
    pub fn tick(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        (self.prev, self.prev_yaw, self.prev_step) = (self.pos, self.yaw, self.step);
        self.age += 1;
        if self.timer == 0 {
            self.moving = self.rand() % 3 != 0;
            self.timer = 20 + self.rand() % 80;
            if self.moving { self.turn = (self.rand() % 628) as f32 / 100.0 }
        }
        self.timer -= 1;
        let d = (self.turn - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.yaw += d.clamp(-0.25, 0.25);
        let water = at([self.pos[0], self.pos[1] + 0.1, self.pos[2]]).1;
        // cai devagar (asas); na água sobe até boiar
        self.vy = if water { (self.vy + 0.02).min(0.06) } else { (self.vy - 0.08) * if self.vy < 0.0 { 0.6 } else { 0.98 } };
        let y = self.pos[1] + self.vy;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true }
        else if self.vy > 0.0 && at([self.pos[0], y + 0.8, self.pos[2]]).0 { self.vy = 0.0 }
        else { self.pos[1] = y }
        let mut walked = 0.0;
        if self.moving {
            const V: f32 = 0.05;
            let (dx, dz) = (-self.yaw.sin() * V, self.yaw.cos() * V);
            let ahead = [self.pos[0] + dx + 4.0 * dx, self.pos[1] + 0.1, self.pos[2] + dz + 4.0 * dz];   // inclui o bico
            if !at(ahead).0 { self.pos[0] += dx; self.pos[2] += dz; walked = V }
            else if !at([ahead[0], ahead[1] + 1.0, ahead[2]]).0 { if self.ground || water { self.vy = 0.42 } }
            else { self.timer = 0 }
        }
        self.step += walked * 12.0;
    }
    /// Malha interpolada (px do modelo: x lado, y cima, z frente).
    pub fn mesh(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let yaw = self.prev_yaw + (self.yaw - self.prev_yaw) * t;
        let (s, c) = yaw.sin_cos();
        let walking = (self.step - self.prev_step) > 0.0;
        let step = l(self.prev_step, self.step);
        let flap = if self.ground { 0.0 } else { ((self.age as f32 + t) * 2.2).sin().abs() * 1.4 };
        let world = |p: V3| -> V3 { let p = p.map(|v| v / 16.0); [feet[0] + p[0] * c - p[2] * s, feet[1] + p[1], feet[2] + p[0] * s + p[2] * c] };
        let lit = |n: V3| if n[1] > 0.5 { 1.0 } else if n[1] < -0.5 { 0.5 } else { 0.75 };
        let mut part = |min: V3, max: V3, tf: &dyn Fn(V3) -> V3, col: u32| paint(b, min, max, &|p| world(tf(p)), &lit, &|_, _| shade(col, light));
        let id = |p: V3| p;
        // a cabeça vai e volta enquanto anda
        let bob = if walking { (step * 2.0).sin() * 0.8 } else { 0.0 };
        let head = |p: V3| [p[0], p[1], p[2] + bob];
        part([-3.0, 5.0, -4.0], [3.0, 11.0, 4.0], &id, 0xF2F2F2FF);
        part([-2.0, 9.0, 3.0], [2.0, 15.0, 6.0], &head, 0xFFFFFFFF);
        part([-2.0, 11.0, 6.0], [2.0, 13.0, 8.0], &head, 0xE8A33DFF);
        part([-1.0, 9.0, 6.0], [1.0, 11.0, 7.0], &head, 0xC8302AFF);
        for side in [-1.0f32, 1.0] {
            part([side * 2.0 - 0.1, 13.0, 4.0], [side * 2.0 + 0.1, 14.0, 5.0], &head, 0x151515FF);
            // asa presa no ombro (x = ±3, y = 10)
            let (fs, fc) = (flap * side).sin_cos();
            let wing = |p: V3| { let (x, y) = (p[0] - side * 3.0, p[1] - 10.0); [side * 3.0 + x * fc - y * fs, 10.0 + x * fs + y * fc, p[2]] };
            part([side * 3.5 - 0.5, 6.0, -3.0], [side * 3.5 + 0.5, 10.0, 3.0], &wing, 0xE4E4E4FF);
            let a = if walking { step.sin() * 0.7 * side } else { 0.0 };
            let (ls, lc) = a.sin_cos();
            let leg = |p: V3| { let (y, z) = (p[1] - 5.0, p[2]); [p[0], 5.0 + y * lc + z * ls, z * lc - y * ls] };
            part([side * 1.5 - 0.5, 0.0, -0.5], [side * 1.5 + 0.5, 5.0, 0.5], &leg, 0xE8A33DFF);
            part([side * 1.5 - 1.0, 0.0, -0.5], [side * 1.5 + 1.0, 0.6, 2.0], &leg, 0xD8922FFF);
        }
    }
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
}
