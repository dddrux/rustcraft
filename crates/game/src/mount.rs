//! Montarias: cavalo (10) e bote (11): física de quem é conduzido e os modelos (px, 16 = 1 bloco, frente +z).
use super::*;

/// Bit da pelagem que marca o cavalo selado (vai junto no save e na rede).
pub const SADDLE_BIT: u32 = 1 << 20;

impl Chicken {
    pub fn saddled(&self) -> bool { self.kind == 10 && self.coat & SADDLE_BIT != 0 }
    pub fn mountable(&self) -> bool { self.dead == 0 && (self.kind == 11 || self.saddled()) }
    pub fn ridden(&self) -> bool { self.rider != [0, 0] }
    /// Lugar em que o jogador `id` está (0 conduz, 1 garupa).
    pub fn seat_of(&self, id: u32) -> Option<usize> { self.rider.iter().position(|&r| r == id + 1) }
    pub fn board(&mut self, id: u32) -> bool {
        if !self.mountable() || self.seat_of(id).is_some() { return false }
        match self.rider.iter().position(|&r| r == 0) { Some(i) => { self.rider[i] = id + 1; true } None => false }
    }
    /// Sai; se era quem conduzia, a garupa assume.
    pub fn leave(&mut self, id: u32) {
        let Some(i) = self.seat_of(id) else { return };
        self.rider[i] = 0;
        if i == 0 { self.rider = [self.rider[1], 0]; self.input = None }
    }
    /// Pés de quem está no lugar `seat`.
    pub fn seat(&self, seat: usize) -> [f32; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (up, k) = if self.kind == 10 { (1.12 * self.size(), if seat == 0 { 0.05 } else { -0.5 }) } else { (0.1, if seat == 0 { 0.3 } else { -0.55 }) };
        [self.pos[0] - s * k, self.pos[1] + up, self.pos[2] + c * k]
    }
    /// 1 tick de bote ou de cavalo montado. `input` = (frente -1..1, rumo desejado).
    pub(super) fn drive(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        (self.prev, self.prev_yaw, self.prev_step, self.prev_gait) = (self.pos, self.yaw, self.step, self.gait);
        (self.prev_head, self.prev_sat, self.prev_air, self.prev_tilt) = (self.head_yaw, self.sat, self.air, self.tilt);
        self.age += 1;
        self.hurt = self.hurt.saturating_sub(1);
        if self.dead > 0 { self.dead += 1; self.rider = [0, 0]; return }
        let boat = self.kind == 11;
        let (go, want) = self.input.unwrap_or((0.0, self.yaw));
        let d = (want - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if self.input.is_some() { self.yaw += d.clamp(-0.14, 0.14) }
        let line = if boat { 0.2 } else { 0.9 };   // quanto fica submerso
        let water = at([self.pos[0], self.pos[1] + 0.05, self.pos[2]]).1;
        let top_speed = match (boat, water) { (true, true) => 0.32, (true, false) => 0.02, (false, true) => 0.08, (false, false) => 0.28 };
        self.speed += (go * top_speed * if go < 0.0 { 0.3 } else { 1.0 } - self.speed) * if boat { 0.06 } else { 0.2 };
        self.vy = if water {
            let mut top = 0.05;
            while top < line + 0.6 && at([self.pos[0], self.pos[1] + top + 0.05, self.pos[2]]).1 { top += 0.05 }
            ((top - line) * 0.3).clamp(-0.05, 0.1)
        } else { (self.vy - 0.08) * 0.98 };
        let y = self.pos[1] + self.vy;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true }
        else if self.vy > 0.0 && at([self.pos[0], y + 1.2, self.pos[2]]).0 { self.vy = 0.0 }
        else { self.pos[1] = y }
        let mut walked = 0.0;
        if self.speed.abs() > 0.004 {
            let v = self.speed;
            let (dx, dz) = (-self.yaw.sin() * v.signum(), self.yaw.cos() * v.signum());
            let (half, reach) = self.radius();
            let free = |h: f32| [-half, 0.0, half].iter().all(|&o| !at([self.pos[0] + dx * (v.abs() + reach) + dz * o, self.pos[1] + h, self.pos[2] + dz * (v.abs() + reach) - dx * o]).0);
            if free(0.1) && free(1.1) { self.pos[0] += dx * v.abs(); self.pos[2] += dz * v.abs(); walked = v.abs() }
            else if !boat && (self.ground || water) && free(1.2) && free(2.2) { self.vy = 0.5; self.ground = false }   // salta 1 bloco
            else { self.speed *= 0.3 }
        }
        self.moving = walked > 0.0;
        self.step += walked * if boat { 3.0 } else { 6.0 };
        self.gait += ((walked / 0.05).min(1.0) - self.gait) * 0.3;
        (self.sat, self.tilt, self.air, self.head_yaw, self.look) = (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    pub(super) fn horse_or_boat(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let size = self.size();
        let go = l(self.prev_gait, self.gait);
        let phase = l(self.prev_step, self.step) / 2.0 * std::f32::consts::TAU / 2.0;
        let rest = l(self.prev_sat, self.sat).clamp(0.0, 1.0);
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        let tf = |p: V3| {
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 5.0 * fall);
            let (x, y, z) = (x * size, y * size, p[2] * size);
            [feet[0] + (x * c - z * s) / 16.0, feet[1] + y / 16.0, feet[2] + (x * s + z * c) / 16.0]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); light * if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        let mut grow = 0.0f32;
        let mut part = |min: V3, max: V3, joint: &dyn Fn(V3) -> V3, col: u32| {
            grow += 0.006;
            crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| {
                if red { return 0xE05050FF }
                let h = ((p[0].floor() as i32).wrapping_mul(73856093) ^ (p[1].floor() as i32).wrapping_mul(19349663) ^ (p[2].floor() as i32).wrapping_mul(83492791)) as u32 >> 8;
                shade(col, 1.0 - (h % 3) as f32 * 0.05)
            });
        };
        let still = |p: V3| p;
        if self.kind == 11 {
            let (wood, dark, seat) = (0xA87B48FF, 0x6E4C2CFF, 0xC89A60FF);
            part([-7.0, 0.0, -13.0], [7.0, 2.0, 11.0], &still, dark);
            for x in [-1.0f32, 1.0] {
                part([x * 8.0 - 1.0, 1.0, -13.0], [x * 8.0 + 1.0, 7.0, 11.0], &still, wood);
                part([x * 8.0 - 1.3, 7.0, -13.3], [x * 8.0 + 1.3, 8.0, 11.3], &still, dark);
                // remo: vai e volta enquanto anda
                let a = phase.sin() * 0.6 * go;
                let (as_, ac) = a.sin_cos();
                let oar = |p: V3| { let (dx, dz) = (p[0] - x * 9.0, p[2]); [x * 9.0 + dx * ac - dz * as_ * x, p[1] - (p[0].abs() - 9.0).max(0.0) * 0.45, dx * as_ * x + dz * ac] };
                part([x * 13.0 - 5.0, 7.6, -0.6], [x * 13.0 + 5.0, 8.6, 0.6], &oar, seat);
                part([x * 19.0 - 2.0, 7.2, -1.6], [x * 19.0 + 2.0, 8.4, 1.6], &oar, dark);
            }
            part([-7.0, 1.0, -14.0], [7.0, 7.0, -12.0], &still, wood);   // popa
            part([-7.0, 1.0, 10.0], [7.0, 7.0, 12.0], &still, wood);
            part([-4.5, 2.0, 12.0], [4.5, 7.5, 15.0], &still, wood);   // proa em ponta
            part([-2.0, 3.0, 15.0], [2.0, 9.0, 17.0], &still, dark);
            for z in [-7.0f32, 4.0] { part([-7.0, 3.5, z - 2.0], [7.0, 4.5, z + 2.0], &still, seat) }
            return;
        }
        let female = self.female();
        let (fur, mane, sock) = [(0x8A5230FF, 0x2A1C14FF, 0xE8E0D4FF), (0x2E2826FF, 0x14100EFF, 0x8C8480FF), (0xD8D4CCFF, 0x8C8880FF, 0x6A665EFF), (0xC8924CFF, 0xF2E4C0FF, 0xF4EEE0FF), (0x6E3A24FF, 0x3A1C10FF, 0x2A1C14FF)][(self.coat / 2 % 5) as usize];
        let leg = 12.0f32;
        let down = rest * (leg - 3.0);
        let bob = (phase * 2.0).cos() * 0.5 * go - down;
        let body = |p: V3| [p[0], p[1] + bob, p[2]];
        part([-4.0, leg, -10.0], [4.0, leg + 8.0, 8.0], &body, fur);
        part([-4.3, leg + 0.5, -10.3], [4.3, leg + 8.3, -5.0], &body, fur);   // ancas
        // pescoço inclinado e cabeça
        let nod = (phase * 2.0).sin() * 0.08 * go + rest * 0.5;
        let neck = |p: V3| { let (y, z) = (p[1] - (leg + 6.0), p[2] - 6.0); let (s, c) = (0.5 + nod).sin_cos(); body([p[0], leg + 6.0 + y * c - z * s, 6.0 + y * s + z * c]) };
        part([-2.2, leg + 4.0, 4.0], [2.2, leg + 15.0, 8.5], &neck, fur);
        part([-0.9, leg + 6.0, 2.8], [0.9, leg + 16.5, 4.2], &neck, mane);   // crina
        if !female { part([-1.2, leg + 8.0, 1.8], [1.2, leg + 15.0, 3.0], &neck, mane) }
        let top = |p: V3| { let q = neck([0.0, leg + 14.0, 6.0]); [p[0], q[1] + p[1] - (leg + 14.0), q[2] + p[2] - 6.0] };
        part([-2.8, leg + 12.5, 4.0], [2.8, leg + 17.5, 10.0], &top, fur);
        part([-2.1, leg + 12.0, 10.0], [2.1, leg + 15.2, 14.0], &top, sock);   // focinho
        part([-0.6, leg + 16.0, 9.9], [0.6, leg + 17.6, 10.3], &top, sock);   // estrela na testa
        let blink = self.dead > 0 || self.asleep() || (self.age % 90) < 3;
        for x in [-1.0f32, 1.0] {
            part([x * 1.8 - 0.7, leg + 17.4, 4.4], [x * 1.8 + 0.7, leg + 20.0, 6.0], &top, fur);
            part([x * 2.8 - 0.25, leg + 15.0, 7.4], [x * 2.8 + 0.25, leg + if blink { 15.3 } else { 16.4 }, 8.8], &top, 0x14100EFF);
            if female && !blink { part([x * 2.9 - 0.25, leg + 16.4, 7.2], [x * 2.9 + 0.25, leg + 16.8, 9.2], &top, 0x14100EFF) }
            part([x * 1.1 - 0.4, leg + 13.0, 14.0], [x * 1.1 + 0.4, leg + 14.0, 14.3], &top, 0x3A2A24FF);
        }
        let sway = (self.age as f32 * 0.09).sin() * 0.8 + phase.sin() * go;
        for i in 0..4 { let k = i as f32; part([-1.3 + sway * k * 0.3, leg + 5.5 - k * 2.6, -12.0 - k * 0.7], [1.3 + sway * k * 0.3, leg + 8.5 - k * 2.6, -10.0 - k * 0.5], &body, mane) }
        if self.saddled() {
            part([-4.6, leg + 3.0, -4.5], [4.6, leg + 8.7, 3.0], &body, 0xB8303AFF);   // manta
            part([-3.6, leg + 8.6, -4.0], [3.6, leg + 9.8, 2.5], &body, 0x6A3C1CFF);   // assento
            part([-3.0, leg + 9.6, 1.5], [3.0, leg + 11.4, 2.8], &body, 0x54301AFF);
            part([-3.0, leg + 9.6, -4.3], [3.0, leg + 10.8, -3.0], &body, 0x54301AFF);
            for x in [-1.0f32, 1.0] {
                part([x * 4.9 - 0.3, leg - 1.0, -1.4], [x * 4.9 + 0.3, leg + 6.0, -0.4], &body, 0x3A2414FF);
                part([x * 4.9 - 0.6, leg - 2.2, -1.9], [x * 4.9 + 0.6, leg - 1.0, 0.1], &body, 0xC8CCD4FF);   // estribo
            }
        }
        for (x, z, o) in [(-1.0f32, -7.5f32, 0.0f32), (1.0, -7.5, 3.1416), (-1.0, 5.5, 3.1416), (1.0, 5.5, 0.0)] {
            let a = (phase + o).sin() * 0.55 * go * (1.0 - rest) - rest * 1.45;
            let (s_, c_) = a.sin_cos();
            let joint = |p: V3| { let (y, w) = (p[1] - leg, p[2] - z); [p[0], (leg - down + y * c_ - w * s_).max(0.0), z + y * s_ + w * c_] };
            let cx = x * 2.7;
            part([cx - 1.4, 6.0, z - 1.5], [cx + 1.4, leg + 1.0, z + 1.5], &joint, fur);
            part([cx - 1.0, 1.5, z - 1.0], [cx + 1.0, 6.2, z + 1.0], &joint, if self.coat & 4 == 0 { fur } else { sock });
            part([cx - 1.25, 0.0, z - 1.2], [cx + 1.25, 1.6, z + 1.5], &joint, 0x2A2018FF);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn bote_boia_anda_e_leva_dois() {
        let lago = |p: [f32; 3]| (p[1] < 1.0, p[1] >= 1.0 && p[1] < 4.0);
        let mut b = Chicken::of(11, [0.5, 3.5, 0.5], 1);
        b.face(0.0);
        assert!(b.board(0) && b.board(1) && !b.board(2));
        for _ in 0..60 { b.input = Some((1.0, 0.0)); b.tick(&lago) }
        assert!(b.pos[2] > 8.0 && (b.pos[1] - 3.8).abs() < 0.3, "{:?}", b.pos);
        b.leave(0);
        assert_eq!((b.seat_of(1), b.input), (Some(0), None));
    }
    #[test] fn so_cavalo_selado_aceita_montaria() {
        let mut h = Chicken::of(10, [0.0; 3], 1);
        assert!(!h.board(0));
        h.coat |= SADDLE_BIT;
        assert!(h.board(0) && h.female());
    }
}
