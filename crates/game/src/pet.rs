//! Cachorro (8) e gato (9): caixas em px (16 = 1 bloco), frente +z. Sexo = bit 0 da pelagem sorteada
//! (0 macho: maior, coleira azul; 1 fêmea: menor, coleira vermelha).
use super::*;

/// Bits livres da pelagem (vão para o save e para a rede).
pub const TAMED_BIT: u32 = 1 << 21; pub const SIT_BIT: u32 = 1 << 22;

impl Chicken {
    pub fn tamed(&self) -> bool { matches!(self.kind, 8 | 9) && self.coat & TAMED_BIT != 0 }
    pub fn told_to_sit(&self) -> bool { self.tamed() && self.coat & SIT_BIT != 0 }
    /// Domesticado: fica sentado ou vai atrás do jogador mais próximo; longe demais, reaparece ao lado dele.
    pub(super) fn follow_owner(&mut self, players: &[([f32; 3], u16)]) {
        if self.told_to_sit() { (self.moving, self.sit, self.peck, self.panic, self.timer, self.night) = (false, 40, 0, 0, 10, false); return }
        let d = |p: [f32; 3]| (p[0] - self.pos[0]).hypot(p[2] - self.pos[2]);
        let Some(to) = players.iter().map(|p| p.0).min_by(|a, b| d(*a).total_cmp(&d(*b))) else { return };
        self.night = false;
        let far = d(to);
        if far > 24.0 { self.pos = [to[0] + 1.0, to[1] + 0.2, to[2] + 1.0]; self.prev = self.pos; return }
        if self.panic > 0 { return }
        self.turn = heading(self.pos, to);
        (self.moving, self.sit, self.peck, self.look, self.timer) = (far > 3.0, 0, 0, 0.0, 10);
    }
    pub(super) fn pet(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let (dog, female) = (self.kind == 8, self.female());
        let size = self.size();
        let age = self.age as f32 + t + (self.coat % 97) as f32;
        let go = l(self.prev_gait, self.gait);
        let phase = l(self.prev_step, self.step) / 5.0 * std::f32::consts::TAU;
        let rest = l(self.prev_sat, self.sat).clamp(0.0, 1.0);
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        let (leg, half) = if dog { (6.0f32, 2.8f32) } else { (4.5, 2.2) };
        let down = rest * (leg - 1.0);
        let tf = |p: V3| {
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + half * fall);
            let (x, y, z) = (x * size, y * size, p[2] * size);
            [feet[0] + (x * c - z * s) / 16.0, feet[1] + y / 16.0, feet[2] + (x * s + z * c) / 16.0]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); light * if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        // (pelo, detalhe claro)
        let (fur, pale) = if dog { [(0xC8893CFF, 0xF2DFC0FF), (0x3A2C26FF, 0xC89058FF), (0xF0ECE4FF, 0x8A5A38FF), (0x7A4A2AFF, 0xD8B48CFF)][(self.coat / 2 % 4) as usize] }
            else { [(0xE0893AFF, 0xF6D8A8FF), (0x2C2A2EFF, 0xE8E4E0FF), (0x8C8C94FF, 0xD8D8DCFF), (0xF2EEE6FF, 0xD89850FF)][(self.coat / 2 % 4) as usize] };
        let grain = |col: u32, p: V3| { let h = ((p[0].floor() as i32).wrapping_mul(73856093) ^ (p[1].floor() as i32).wrapping_mul(19349663) ^ (p[2].floor() as i32).wrapping_mul(83492791)) as u32 >> 8; shade(col, 1.0 - (h % 3) as f32 * 0.05) };
        let mut grow = 0.0f32;
        let mut part = |min: V3, max: V3, joint: &dyn Fn(V3) -> V3, col: u32| {
            grow += 0.006;   // evita faces no mesmo plano
            crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| if red { 0xE05050FF } else { grain(col, p) });
        };
        let body = |p: V3| [p[0], p[1] - down + if p[1] > leg { (age * 0.12).sin() * 0.12 } else { 0.0 }, p[2]];
        let (hs, hc) = l(self.prev_head, self.head_yaw).sin_cos();
        let nz = if dog { 5.0 } else { 4.0 };
        let head = |p: V3| { let w = p[2] - nz; body([p[0] * hc - w * hs, p[1], nz + p[0] * hs + w * hc]) };
        let blink = self.dead > 0 || self.asleep() || (age as u32) % 90 < 3;
        let collar = if female { 0xD83848FF } else { 0x2F6FD0FF };
        // tronco, peito e coleira
        part([-half, leg, -6.0], [half, leg + 2.0 * half - 0.4, 5.0], &body, fur);
        part([-half + 0.6, leg - 0.2, 0.0], [half - 0.6, leg + 2.0, 5.2], &body, pale);
        let top = leg + if dog { 8.0 } else { 6.6 };   // alto da cabeça
        let (hw, hh) = if dog { (2.8f32, 5.0f32) } else { (2.6, 4.4) };
        part([-hw + 0.4, top - hh - 0.6, 3.8], [hw - 0.4, top - hh + 0.4, 6.4], &head, collar);
        part([-hw, top - hh, 4.0], [hw, top, 8.5], &head, fur);
        let front = 8.5;
        if dog {
            part([-1.6, top - hh, front], [1.6, top - hh + 2.4, front + 2.6], &head, pale);   // focinho
            part([-0.8, top - hh + 1.6, front + 2.5], [0.8, top - hh + 2.6, front + 3.0], &head, 0x201814FF);
            if self.panic == 0 && !blink && (age as u32) % 160 < 50 { part([-0.6, top - hh - 0.8, front + 1.6], [0.6, top - hh, front + 2.2], &head, 0xE87888FF) }   // língua
        } else {
            part([-1.2, top - hh, front], [1.2, top - hh + 1.6, front + 0.8], &head, pale);
            part([-0.4, top - hh + 1.2, front + 0.7], [0.4, top - hh + 1.7, front + 1.0], &head, 0xE88898FF);
            for x in [-1.0f32, 1.0] { for dy in [0.3f32, 1.0] { part([x * 1.2, top - hh + dy, front + 0.3], [x * 3.6, top - hh + dy + 0.15, front + 0.45], &head, 0xF4F4F4FF) } }   // bigodes
        }
        for x in [-1.0f32, 1.0] {
            let (ex, ey) = (x * (hw - 1.1), top - 2.0);
            part([ex - 0.55, ey, front], [ex + 0.55, ey + if blink { 0.25 } else { 1.1 }, front + 0.2], &head, if dog { 0x1A1210FF } else { 0x3A8A3AFF });
            if female && !blink { part([ex - 0.7, ey + 1.1, front], [ex + 0.7, ey + 1.35, front + 0.3], &head, 0x14100EFF) }   // cílios
            if dog { part([x * hw - 0.7, top - 3.4, 4.6], [x * hw + 0.7, top + 0.2, 6.6], &head, shade(fur, 0.75)) }   // orelhas caídas
            else {   // orelhas em ponta
                part([x * 1.7 - 0.9, top, 5.0], [x * 1.7 + 0.9, top + 1.0, 6.2], &head, fur);
                part([x * 1.9 - 0.45, top + 1.0, 5.2], [x * 1.9 + 0.45, top + 1.9, 6.0], &head, fur);
            }
        }
        // rabo: o do cachorro abana, o do gato sobe e ondula
        let wag = (age * if dog { 0.8 } else { 0.1 }).sin() * if rest > 0.5 || self.dead > 0 { 0.0 } else { 1.0 };
        let (ty, len) = (leg + 2.0 * half - 1.4, if dog { 4 } else { 6 });
        for i in 0..len {
            let k = i as f32;
            let (x, y, z) = (wag * k * 0.35, ty + k * if dog { 0.55 } else { 1.0 }, -6.0 - if dog { k * 1.1 } else { 0.8 + k * 0.25 });
            part([x - 0.7, y, z - 0.8], [x + 0.7, y + 1.2, z + 0.6], &body, if i == len - 1 { pale } else { fur });
        }
        // patas: em diagonal; deitado, esticadas para a frente
        for (x, z, o) in [(-1.0f32, -4.5f32, 0.0f32), (1.0, -4.5, 3.1416), (-1.0, 3.5, 3.1416), (1.0, 3.5, 0.0)] {
            let a = (phase + o).sin() * 0.6 * go * (1.0 - rest) - rest * 1.45;
            let (s_, c_) = a.sin_cos();
            let joint = |p: V3| { let (y, w) = (p[1] - leg, p[2] - z); [p[0], (leg - down + y * c_ - w * s_).max(0.0), z + y * s_ + w * c_] };
            let cx = x * (half - 0.9);
            part([cx - 0.85, 1.0, z - 0.85], [cx + 0.85, leg + 0.6, z + 0.85], &joint, fur);
            part([cx - 0.95, 0.0, z - 0.95], [cx + 0.95, 1.0, z + 1.2], &joint, pale);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{chicken::{self, Chicken, SIT_BIT, TAMED_BIT}, inv::Stack, Game};

    #[test]
    fn tamed_pet_follows_and_sits() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        g.chickens.clear();
        (g.player.pos, g.player.yaw, g.player.pitch) = ([0.5, 4.0, 0.5], 0.0, 0.6);
        g.chickens.push(Chicken::of(8, [0.5, 4.0, 2.5], 2));
        g.player.hotbar.inv.s[0] = Stack { id: rc_world::block::RAW_CHICKEN, n: 1 };
        g.player.hotbar.sync();
        assert!(g.use_pet() && g.chickens[0].tamed() && g.player.hotbar.held() == 0);
        let far = [([0.5f32, 4.0, 12.5], 0u16)];
        chicken::think(&mut g.chickens, &far);
        let before = g.chickens[0].pos[2];
        for _ in 0..30 { chicken::think(&mut g.chickens, &far); let w = &g.world; g.chickens[0].tick(&|p| (w.get(rc_core::BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) != 0, false)) }
        assert!(g.chickens[0].pos[2] > before + 0.5, "{:?}", g.chickens[0].pos);
        g.chickens[0].coat |= SIT_BIT | TAMED_BIT;
        let at = g.chickens[0].pos;
        for _ in 0..30 { chicken::think(&mut g.chickens, &far); let w = &g.world; g.chickens[0].tick(&|p| (w.get(rc_core::BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) != 0, false)) }
        assert!((g.chickens[0].pos[2] - at[2]).abs() < 0.3);
    }
}
