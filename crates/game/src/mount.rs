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
        if i == 0 { self.rider = [self.rider[1], 0]; self.input = None; self.leap = false }
    }
    /// (corrida 0..1, fase da passada, sobe e desce em px).
    pub fn ride_anim(&self, step: f32, go: f32) -> (f32, f32, f32) {
        let phase = step * std::f32::consts::PI / 2.0;
        let run = ((self.speed - 0.28) / 0.12).clamp(0.0, 1.0) * go;
        (run, phase, (phase * 2.0).cos() * 0.5 * go * (1.0 - run) + phase.sin().abs() * 1.4 * run - self.squash * 2.5)
    }
    pub(crate) fn going(&self) -> f32 { self.gait }
    pub(crate) fn stride(&self) -> (f32, f32, f32) { self.ride_anim(self.step, self.gait) }
    /// Pés de quem está no lugar `seat`.
    pub fn seat(&self, seat: usize) -> [f32; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (up, k) = if self.kind == 10 { (1.12 * self.size(), if seat == 0 { 0.05 } else { -0.5 }) } else { (0.1, if seat == 0 { 0.3 } else { -0.55 }) };
        let bob = if self.kind == 10 { self.ride_anim(self.step, self.gait).2 * self.size() / 16.0 } else { 0.0 };
        [self.pos[0] - s * k, self.pos[1] + up + bob, self.pos[2] + c * k]
    }
    /// 1 tick de bote ou de cavalo montado. `input` = (frente -1..1, rumo desejado).
    pub(super) fn drive(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        (self.prev, self.prev_yaw, self.prev_step, self.prev_gait) = (self.pos, self.yaw, self.step, self.gait);
        (self.prev_head, self.prev_sat, self.prev_air, self.prev_tilt) = (self.head_yaw, self.sat, self.air, self.tilt);
        self.age += 1;
        self.hurt = self.hurt.saturating_sub(1);
        self.push = [0.0; 2];   // montado não é empurrado (nem guarda o empurrão para depois)
        if self.dead > 0 { self.dead += 1; self.rider = [0, 0]; return }
        let boat = self.kind == 11;
        let (go, want) = self.input.unwrap_or((0.0, self.yaw));
        let d = (want - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if self.input.is_some() { let turn = if boat { 0.04 + self.speed.abs() * 0.2 } else { 0.16 }; self.yaw += d.clamp(-turn, turn) }
        let line = if boat { 0.12 } else { 0.9 };   // quanto fica submerso
        let water = at([self.pos[0], self.pos[1] + 0.05, self.pos[2]]).1;
        let top_speed = match (boat, water) { (true, true) => 0.32, (true, false) => 0.02, (false, true) => 0.08, (false, false) => 0.28 };
        self.speed += (go * top_speed * if go < 0.0 { 0.3 } else { 1.0 } - self.speed) * if !boat { 0.2 } else if go == 0.0 { 0.1 } else { 0.06 };
        if std::mem::take(&mut self.leap) && !boat && self.ground { self.vy = 0.73 }   // pulo (Espaço)
        self.vy = if water {
            let mut top = 0.05;
            while top < line + 0.6 && at([self.pos[0], self.pos[1] + top + 0.05, self.pos[2]]).1 { top += 0.05 }
            ((top - line) * 0.3).clamp(-0.05, 0.1)
        } else { (self.vy - 0.08) * 0.98 };
        let y = self.pos[1] + self.vy;
        let fall = self.vy;
        self.squash *= 0.65;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true; if fall < -0.3 { self.squash = 1.0 } }
        else if self.vy > 0.0 && at([self.pos[0], y + 1.2, self.pos[2]]).0 { self.vy = 0.0 }
        else { self.pos[1] = y }
        let mut walked = 0.0;
        if self.speed.abs() > 0.004 {
            let v = self.speed;
            let (dx, dz) = (-self.yaw.sin() * v.signum(), self.yaw.cos() * v.signum());
            let (half, reach) = self.radius();
            let free = |h: f32| [-half, 0.0, half].iter().all(|&o| !at([self.pos[0] + dx * (v.abs() + reach) + dz * o, self.pos[1] + h, self.pos[2] + dz * (v.abs() + reach) - dx * o]).0);
            if free(0.1) && free(1.1) && (boat || !self.ridden() || free(2.4)) { self.pos[0] += dx * v.abs(); self.pos[2] += dz * v.abs(); walked = v.abs() }
            else if !boat && (self.ground || water) && free(1.2) && free(2.2) { self.vy = 0.5; self.ground = false }   // salta 1 bloco
            else { self.speed *= 0.3 }
        }
        self.moving = walked > 0.0;
        self.step += walked * if boat { 2.4 } else { 1.6 };
        self.gait += ((walked / 0.05).min(1.0) - self.gait) * 0.3;
        (self.sat, self.tilt, self.air, self.head_yaw, self.look) = (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    pub(super) fn horse_or_boat(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let size = self.size();
        let go = l(self.prev_gait, self.gait);
        let (run, phase, bounce) = self.ride_anim(l(self.prev_step, self.step), go);
        let turning = (self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416;
        let (ls, lc) = if self.kind == 10 { (turning * self.speed.abs() * 3.5).clamp(-0.22, 0.22) } else { 0.0 }.sin_cos();
        let age = self.age as f32 + t + (self.coat % 97) as f32;
        let rest = l(self.prev_sat, self.sat).clamp(0.0, 1.0);
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        let tf = |p: V3| {
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 5.0 * fall);
            let (x, y, z) = ((x * lc - y * ls) * size, (x * ls + y * lc) * size, p[2] * size);
            [feet[0] + (x * c - z * s) / 16.0, feet[1] + y / 16.0, feet[2] + (x * s + z * c) / 16.0]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); light * if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        let mut grow = 0.0f32;
        let mut part = |min: V3, max: V3, joint: &dyn Fn(V3) -> V3, col: u32| {
            grow += 0.0015;
            crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| {
                if red { return 0xE05050FF }
                let h = ((p[0].floor() as i32).wrapping_mul(73856093) ^ (p[1].floor() as i32).wrapping_mul(19349663) ^ (p[2].floor() as i32).wrapping_mul(83492791)) as u32 >> 8;
                shade(col, 1.0 - (h % 3) as f32 * 0.05)
            });
        };
        let still = |p: V3| p;
        if self.kind == 11 {
            let (wood, dark, seat) = (0xA87B48FF, 0x6E4C2CFF, 0xC89A60FF);
            part([-7.0, 0.0, -13.0], [7.0, 2.5, 11.0], &still, dark);
            for x in [-1.0f32, 1.0] {
                part([x * 8.0 - 1.0, 1.0, -13.0], [x * 8.0 + 1.0, 7.0, 11.0], &still, wood);
                part([x * 8.0 - 1.3, 7.0, -13.3], [x * 8.0 + 1.3, 8.0, 11.3], &still, dark);
                // remo: vai e volta enquanto anda
                let a = phase.sin() * 0.6 * go;
                let (as_, ac) = a.sin_cos();
                let oar = |p: V3| { let (dx, dz) = (p[0] - x * 9.0, p[2] - 9.0); [x * 9.0 + dx * ac - dz * as_ * x, p[1] - (p[0].abs() - 9.0).max(0.0) * (0.45 - phase.cos() * 0.25 * go), 9.0 + dx * as_ * x + dz * ac] };
                part([x * 10.5 - 7.5, 7.6, 8.4], [x * 10.5 + 7.5, 8.6, 9.6], &oar, seat);
                part([x * 19.0 - 2.0, 7.2, 7.4], [x * 19.0 + 2.0, 8.4, 10.6], &oar, dark);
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
        let alive = (self.dead == 0) as u8 as f32;
        let ease = |v: f32| v * v * (3.0 - 2.0 * v);
        let turn = |p: V3, y0: f32, z0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, w) = (p[1] - y0, p[2] - z0); [p[0], y0 + y * c - w * s, z0 + y * s + w * c] };
        let jump = if self.ground || self.kind != 10 || !self.ridden() { 0.0 } else { (self.vy * 2.5).clamp(-0.6, 1.0) };
        let free = alive * (!self.ridden()) as u8 as f32 * (1.0 - rest);
        let graze = free * ease(if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 9.0).min((36.0 - u) / 9.0).clamp(0.0, 1.0) } else { 0.0 });
        let idle = free * (1.0 - go * 3.0).clamp(0.0, 1.0);
        // de vez em quando escava o chão com a pata
        let paw = if age % 430.0 < 36.0 { (age % 430.0 / 36.0 * std::f32::consts::PI).sin() * idle } else { 0.0 };
        let down = rest * (leg - 3.0);
        let bob = bounce - down;
        let tilt = phase.cos() * 0.13 * run - jump * 0.3;
        let body = |p: V3| { let q = turn(p, leg + 4.0, -1.0, tilt); [q[0], q[1] + bob, q[2]] };
        round!(part, 1.2, [-4.0, leg, -10.0], [4.0, leg + 8.0, 8.0], &body, fur);
        round!(part, 1.0, [-4.3, leg + 0.5, -10.3], [4.3, leg + 8.3, -4.5], &body, fur);   // ancas
        round!(part, 1.0, [-4.15, leg + 0.2, 3.0], [4.15, leg + 7.6, 8.3], &body, fur);   // peito
        // pescoço inclinado e cabeça: pasta, acena no passo, estica no galope
        let nod = (phase * 2.0).sin() * 0.14 * go * (1.0 - run) + phase.sin() * 0.16 * run + rest * 0.5 + run * 0.3 + graze * 1.9 + (age * 0.04).sin() * 0.04 * idle;
        let neck = |p: V3| { let q = turn([p[0], p[1], p[2]], leg + 6.0, 6.0, 0.0); let (y, z) = (q[1] - (leg + 6.0), q[2] - 6.0); let (s, c) = (0.5 + nod).sin_cos(); body([p[0], leg + 6.0 - graze * 2.0 + y * c - z * s, 6.0 + y * s + z * c]) };
        part([-2.2, leg + 4.0, 4.0], [2.2, leg + 15.0, 8.5], &neck, fur);
        for k in 0..5 {   // crina em mechas, voa no galope
            let y = leg + 6.0 + k as f32 * 2.1;
            let fly = (age * 0.5 + k as f32).sin() * (0.15 + run * 0.7) * alive;
            let lock = |p: V3| neck([p[0] + fly, p[1], p[2] - run * 0.6]);
            part([-0.9, y, 2.6 + (k % 2) as f32 * 0.35], [0.9, y + 2.2, 4.2], &lock, mane);
        }
        if !female { part([-1.2, leg + 9.0, 1.9], [1.2, leg + 14.0, 3.0], &neck, mane) }
        let look = if age % 260.0 < 40.0 { (age % 260.0 / 40.0 * std::f32::consts::PI).sin() * 0.35 * idle * (1.0 - graze) } else { 0.0 };
        let top = |p: V3| {
            let q = neck([0.0, leg + 14.0, 6.0]);
            let h = turn(p, leg + 14.0, 6.0, graze * 0.9 + run * 0.15 + nod * 0.1);
            let (ls, lc) = look.sin_cos(); let w = h[2] - 6.0;
            [h[0] * lc - w * ls, q[1] + h[1] - (leg + 14.0), q[2] + h[0] * ls + w * lc]
        };
        round!(part, 0.8, [-2.8, leg + 12.5, 4.0], [2.8, leg + 17.5, 10.0], &top, fur);
        let chew = if graze > 0.9 { (age * 0.7).sin().abs() * 0.6 } else { 0.0 };
        part([-2.1, leg + 13.0, 10.0], [2.1, leg + 15.2, 14.0], &top, sock);   // focinho
        part([-1.9, leg + 11.8 - chew, 9.8], [1.9, leg + 13.0 - chew, 13.5], &top, sock);   // queixo
        part([-0.6, leg + 15.2, 9.9], [0.6, leg + 17.6, 10.3], &top, sock);   // mancha na testa
        part([-0.9, leg + 17.2, 8.0], [0.9, leg + 18.1, 10.15], &top, mane);   // topete
        let blink = self.dead > 0 || self.asleep() || (self.age % 90) < 3;
        for x in [-1.0f32, 1.0] {
            let tw = if (age as u32 + if x > 0.0 { 0 } else { 53 }) % 150 < 10 { (age * 2.0).sin() * 0.4 } else { -run * 0.5 };
            let ear = |p: V3| top(turn(p, leg + 17.4, 5.2, -tw));
            part([x * 1.8 - 0.7, leg + 17.4, 4.4], [x * 1.8 + 0.7, leg + 19.8, 6.0], &ear, fur);
            part([x * 1.8 - 0.3, leg + 19.8, 4.7], [x * 1.8 + 0.3, leg + 20.6, 5.7], &ear, mane);
            part([x * 2.8 - 0.25, leg + 15.0, 7.4], [x * 2.8 + 0.25, leg + if blink { 15.3 } else { 16.4 }, 8.8], &top, 0x14100EFF);
            if !blink { part([x * 3.05 - 0.1, leg + 15.8, 8.1], [x * 3.05 + 0.1, leg + 16.2, 8.5], &top, 0xFFFFFFFF) }
            if female && !blink { part([x * 2.9 - 0.25, leg + 16.4, 7.2], [x * 2.9 + 0.25, leg + 16.8, 9.2], &top, 0x14100EFF) }
            part([x * 1.1 - 0.4, leg + 13.6, 14.0], [x * 1.1 + 0.4, leg + 14.6, 14.3], &top, 0x3A2A24FF);
        }
        let swish = if age % 170.0 < 40.0 { (age * 0.45).sin() * 2.0 } else { (age * 0.09).sin() * 0.8 } * alive + phase.sin() * go;
        for i in 0..6 {
            let k = i as f32;
            let y = leg + 6.0 - k * 1.9 * (1.0 - 0.6 * run);
            let z = -11.0 - k * 0.45 - k * run * 1.3;
            let x = swish * k * 0.25;
            let w = 0.9 + (i.min(5 - i)) as f32 * 0.3;
            part([x - w, y, z - 1.1], [x + w, y + 2.4, z + 0.9], &body, mane);
        }
        if self.saddled() {
            part([-2.35, leg + 14.6, 10.6], [2.35, leg + 15.4, 11.4], &top, 0x3A2414FF);   // cabresto
            for x in [-1.0f32, 1.0] { part([x * 3.0 - 0.2, leg + 14.6, 4.0], [x * 3.0 + 0.2, leg + 15.1, 11.2], &top, 0x3A2414FF) }   // rédeas
            part([-4.6, leg + 3.0, -4.5], [4.6, leg + 8.7, 3.0], &body, 0xB8303AFF);   // manta
            part([-3.6, leg + 8.6, -4.0], [3.6, leg + 9.8, 2.5], &body, 0x6A3C1CFF);   // assento
            part([-3.0, leg + 9.6, 1.5], [3.0, leg + 11.4, 2.8], &body, 0x54301AFF);
            part([-3.0, leg + 9.6, -4.3], [3.0, leg + 10.8, -3.0], &body, 0x54301AFF);
            for x in [-1.0f32, 1.0] {
                part([x * 4.9 - 0.3, leg - 1.0, -1.4], [x * 4.9 + 0.3, leg + 6.0, -0.4], &body, 0x3A2414FF);
                part([x * 4.9 - 0.6, leg - 2.2, -1.9], [x * 4.9 + 0.6, leg - 1.0, 0.1], &body, 0xC8CCD4FF);   // estribo
            }
        }
        // passo de 4 tempos; no galope as patas trabalham aos pares
        for (x, z, o, gal) in [(-1.0f32, -7.5f32, 0.0f32, 0.0f32), (1.0, -7.5, 3.1416, 0.7), (-1.0, 5.5, 4.71, 3.1416), (1.0, 5.5, 1.57, 3.84)] {
            let fr = z > 0.0;
            let ph = phase + o + (gal - o) * run;
            let dig = if fr && x > 0.0 { paw } else { 0.0 };
            let j_ = jump.max(0.0);
            // ângulo negativo = pata para a frente
            let a = -ph.sin() * (0.45 + 0.35 * run) * go * (1.0 - rest) - 1.45 * rest - dig * 0.5 + j_ * if fr { -0.8 } else { 0.7 };
            let lift = ph.cos().max(0.0) * go * (0.8 + 0.6 * run) * (1.0 - rest) + j_ * 1.3;
            let knee = 2.6 * rest + if fr { lift + dig * (0.7 + (age * 0.9).sin().abs() * 0.5) } else { -0.6 * lift };
            let hip = body([0.0, leg, z]);
            let hy = hip[1];
            let upper = |p: V3| { let q = turn(p, leg, z, a); [q[0], (q[1] - leg + hy).max(0.0), q[2] + hip[2] - z] };
            let kn = turn([0.0, 6.0, z], leg, z, a);
            let lower = |p: V3| { let q = turn(p, 6.0, z, a + knee); [q[0], (q[1] - 6.0 + kn[1] - leg + hy).max(0.0), q[2] + kn[2] - z + hip[2] - z] };
            let cx = x * 2.7;
            part([cx - 1.4, 5.6, z - 1.5], [cx + 1.4, leg + 1.5, z + 1.5], &upper, fur);
            part([cx - 1.0, 1.5, z - 1.0], [cx + 1.0, 6.2, z + 1.0], &lower, if self.coat & 4 == 0 { fur } else { sock });
            part([cx - 1.25, 0.0, z - 1.2], [cx + 1.25, 1.6, z + 1.5], &lower, 0x2A2018FF);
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
