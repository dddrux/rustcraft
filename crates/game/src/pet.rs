//! Cachorro (8) e gato (9): caixas em px (16 = 1 bloco), frente +z. Sexo = bit 0 da pelagem sorteada
//! (0 macho: maior, coleira azul; 1 fêmea: menor, coleira vermelha).
use super::*;

/// Bits livres da pelagem (vão para o save e para a rede).
pub const TAMED_BIT: u32 = 1 << 21; pub const SIT_BIT: u32 = 1 << 22;

/// Diz a cada bicho com dono onde ele está. `players` = (apelido, posição); apelidos repetidos: o mais perto.
pub fn aim(list: &mut [Chicken], players: &[(&str, [f32; 3])]) {
    for c in list.iter_mut().filter(|c| !c.owner.is_empty()) {
        let d = |p: &[f32; 3]| (p[0] - c.pos[0]).hypot(p[2] - c.pos[2]);
        c.owner_at = players.iter().filter(|p| p.0 == c.owner).map(|p| p.1).min_by(|a, b| d(a).total_cmp(&d(b)));
    }
}

impl Chicken {
    /// Primeira comida domestica (vira de `who`); depois, sem comida, o dono manda sentar ou seguir.
    /// `None` = nada a fazer; `Some(false)` = é de outra pessoa.
    pub fn pet_act(&mut self, who: &str, food: bool) -> Option<bool> {
        if !matches!(self.kind, 8 | 9) || self.dead > 0 { return None }
        if !self.tamed() {
            if !food { return None }
            self.coat |= TAMED_BIT;
            self.owner = who.into();
        } else {
            if food { return None }   // comida: segue para a reprodução
            if !self.owner.is_empty() && self.owner != who { return Some(false) }
            self.coat ^= SIT_BIT;
        }
        Some(true)
    }
    pub fn tamed(&self) -> bool { matches!(self.kind, 8 | 9) && self.coat & TAMED_BIT != 0 }
    pub fn told_to_sit(&self) -> bool { self.tamed() && self.coat & SIT_BIT != 0 }
    /// Domesticado: fica sentado ou vai atrás do jogador mais próximo; longe demais, reaparece ao lado dele.
    pub(super) fn follow_owner(&mut self, players: &[([f32; 3], u16)]) {
        if self.told_to_sit() { (self.moving, self.sit, self.peck, self.panic, self.timer, self.night) = (false, 40, 0, 0, 10, false); return }
        let d = |p: [f32; 3]| (p[0] - self.pos[0]).hypot(p[2] - self.pos[2]);
        // com dono, só vai atrás dele (fora do jogo: fica por conta própria)
        let to = if self.owner.is_empty() { players.iter().map(|p| p.0).min_by(|a, b| d(*a).total_cmp(&d(*b))) } else { self.owner_at };
        let Some(to) = to else { return };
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
        // domado mandado sentar: senta (traseira no chão); os demais deitam
        let sit = if self.told_to_sit() && self.dead == 0 { rest } else { 0.0 };
        let lie = rest - sit;
        let down = lie * (leg - 1.0);
        let run = ((self.speed - 0.055) / 0.06).clamp(0.0, 1.0) * go;
        let ease = |v: f32| v * v * (3.0 - 2.0 * v);
        let idle = self.dead == 0 && rest < 0.5 && go < 0.2;
        // cão fareja o chão; gato senta a pata no rosto e se lambe
        let nose = ease(if self.peck > 0 && self.dead == 0 { let u = 36.0 - self.peck as f32 + t; (u / 9.0).min((36.0 - u) / 9.0).clamp(0.0, 1.0) } else { 0.0 });
        // rotação no plano y-z: ângulo positivo baixa o que está à frente
        let turn = |p: V3, y0: f32, z0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, w) = (p[1] - y0, p[2] - z0); [p[0], y0 + y * c - w * s, z0 + y * s + w * c] };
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
            grow += 0.0015;   // evita faces no mesmo plano
            crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| if red { 0xE05050FF } else { grain(col, p) });
        };
        let bob = (phase * 2.0).sin().abs() * 0.3 * go + (phase.sin() + 1.0) * 0.6 * run - down;
        let pitch_b = -0.55 * sit + phase.cos() * 0.09 * run;
        let body = |p: V3| { let q = turn(p, leg, 3.5, pitch_b); [q[0], q[1] + bob + if p[1] > leg { (age * 0.12).sin() * 0.12 } else { 0.0 }, q[2]] };
        let (hs, hc) = l(self.prev_head, self.head_yaw).sin_cos();
        let nz = if dog { 5.0 } else { 4.0 };
        // cão inclina a cabeça de curioso quando parado
        let roll = if dog && idle && (age as u32) % 310 < 45 { ((age % 310.0) / 45.0 * std::f32::consts::PI).sin() * 0.3 } else { 0.0 };
        let (ns, nc) = roll.sin_cos();
        let top = leg + if dog { 8.0 } else { 6.6 };   // alto da cabeça
        let neck = body([0.0, top - 3.0, nz]);
        let head = |p: V3| {
            let (ax, ay) = (p[0] * nc - (p[1] - top + 2.0) * ns, top - 2.0 + p[0] * ns + (p[1] - top + 2.0) * nc);
            let q = turn([ax, ay, p[2]], top - 3.0, nz, nose * if dog { 0.75 } else { 0.55 });
            let w = q[2] - nz;
            [q[0] * hc - w * hs, q[1] + neck[1] - (top - 3.0) - nose * if dog { 3.0 } else { 1.6 }, neck[2] + q[0] * hs + w * hc]
        };
        let blink = self.dead > 0 || self.asleep() || (age as u32) % 90 < 3;
        let collar = if female { 0xD83848FF } else { 0x2F6FD0FF };
        // tronco, peito e coleira
        round!(part, 0.8, [-half, leg, -6.0], [half, leg + 2.0 * half - 0.4, 5.0], &body, fur);
        part([-half - 0.25, leg + 0.6, 1.0], [half + 0.25, leg + 2.0 * half - 0.2, 4.6], &body, fur);   // ombros
        if !dog && self.coat / 2 % 2 == 0 { for z in [-4.6f32, -2.4, -0.2] { part([-half - 0.12, leg + 2.0, z], [half + 0.12, leg + 2.0 * half - 0.25, z + 0.8], &body, shade(fur, 0.68)) } }   // tigrado
        part([-half + 0.6, leg - 0.2, 0.0], [half - 0.6, leg + 2.0, 5.2], &body, pale);
        let (hw, hh) = if dog { (2.8f32, 5.0f32) } else { (2.6, 4.4) };
        part([-hw + 0.4, top - hh - 0.6, 3.8], [hw - 0.4, top - hh + 0.4, 6.4], &head, collar);
        part([-hw, top - hh, 4.0], [hw, top, 8.5], &head, fur);
        let front = 8.5;
        if dog {
            part([-1.6, top - hh, front], [1.6, top - hh + 2.4, front + 2.6], &head, pale);   // focinho
            part([-0.8, top - hh + 1.6, front + 2.5], [0.8, top - hh + 2.6, front + 3.0], &head, 0x201814FF);
            if self.panic == 0 && !blink && (self.moving || (age as u32) % 160 < 50) { let h = (age * 1.1).sin().abs() * 0.5; part([-0.6, top - hh - 0.8 - h, front + 1.6], [0.6, top - hh, front + 2.2], &head, 0xE87888FF) }   // língua
        } else {
            part([-1.2, top - hh, front], [1.2, top - hh + 1.6, front + 0.8], &head, pale);
            part([-0.4, top - hh + 1.2, front + 0.7], [0.4, top - hh + 1.7, front + 1.0], &head, 0xE88898FF);
            for x in [-1.0f32, 1.0] { for dy in [0.3f32, 1.0] { part([x * 2.4 - 1.2, top - hh + dy, front + 0.3], [x * 2.4 + 1.2, top - hh + dy + 0.15, front + 0.45], &head, 0xF4F4F4FF) } }   // bigodes
        }
        for x in [-1.0f32, 1.0] {
            let (ex, ey) = (x * (hw - 1.1), top - 2.0);
            part([ex - 0.55, ey, front], [ex + 0.55, ey + if blink { 0.25 } else { 1.1 }, front + 0.2], &head, if dog { 0x1A1210FF } else { 0x3A8A3AFF });
            if !blink { part([ex - 0.45, ey + 0.65, front + 0.15], [ex - 0.05, ey + 1.0, front + 0.27], &head, 0xFFFFFFFF) }   // brilho
            if female && !blink { part([ex - 0.7, ey + 1.1, front], [ex + 0.7, ey + 1.35, front + 0.3], &head, 0x14100EFF) }   // cílios
            if dog {   // orelhas caídas: balançam no passo e voam na corrida
                let a = x * ((phase * 2.0).sin().abs() * 0.25 * go + 0.55 * run);
                let ear = |p: V3| { let (es, ec) = a.sin_cos(); let (u, v) = (p[0] - x * hw, p[1] - top); head([x * hw + u * ec - v * es, top + u * es + v * ec, p[2]]) };
                part([x * hw - 0.7, top - 3.4, 4.6], [x * hw + 0.7, top + 0.2, 6.6], &ear, shade(fur, 0.75));
            }
            else {   // orelhas em ponta: tremem de vez em quando
                let tw = if (age as u32 + if x > 0.0 { 0 } else { 61 }) % 140 < 8 { (age * 2.0).sin() * 0.35 } else { 0.0 };
                let ear = |p: V3| head(turn(p, top, 5.6, tw));
                part([x * 1.7 - 0.9, top, 5.0], [x * 1.7 + 0.9, top + 1.0, 6.2], &ear, fur);
                part([x * 1.9 - 0.45, top + 1.0, 5.2], [x * 1.9 + 0.45, top + 1.9, 6.0], &ear, fur);
                part([x * 1.7 - 0.45, top + 0.1, 6.15], [x * 1.7 + 0.45, top + 0.8, 6.35], &ear, 0xE8A0A0FF);
            }
        }
        // rabo: o do cachorro abana (mais se domado), o do gato ondula e enrola ao deitar
        let still = if self.dead > 0 { 0.0 } else { 1.0 };
        let wag = if dog { (age * if self.tamed() { 1.3 } else { 0.8 }).sin() * (1.0 - lie) } else { 0.0 } * still;
        let (ty, len) = (leg + 2.0 * half - 1.4, if dog { 5 } else { 7 });
        let low = sit.max(if dog { lie } else { 0.0 });
        for i in 0..len {
            let k = i as f32;
            let wave = if dog { wag * k * 0.4 } else { (age * 0.1 - k * 0.6).sin() * k * 0.12 * still * (1.0 - rest) + rest * k * k * 0.17 };
            let up = if dog { k * 0.55 } else { k * 0.85 * (1.0 - rest) } - low * (k * 0.9 + if dog { 0.0 } else { 0.6 }) - if dog { 0.0 } else { lie * 2.0 };
            let z = if dog { -6.0 - k } else { -5.6 - k * 0.45 - rest * k * 0.3 };
            let tail = |p: V3| { let q = body(p); [q[0], q[1].max(p[1] - ty - up), q[2]] };
            part([wave - 0.7, ty + up, z - 0.8], [wave + 0.7, ty + up + 1.2, z + 0.6], &tail, if i == len - 1 { pale } else { fur });
        }
        // patas com joelho: diagonal andando, pares (galope) correndo
        for (x, z, o, gal) in [(-1.0f32, -4.5f32, 0.0f32, 0.0f32), (1.0, -4.5, 3.1416, 0.6), (-1.0, 3.5, 3.1416, 3.1416), (1.0, 3.5, 0.0, 3.7)] {
            let front_leg = z > 0.0;
            let ph = phase + o + (gal - o) * run;
            let lick = if !dog && front_leg && x > 0.0 { nose } else { 0.0 };
            let fold = if front_leg { lie } else { rest };
            let a = ph.sin() * (0.55 + 0.3 * run) * go * (1.0 - rest) - fold * 1.45 - lick * 1.7;
            let knee = ph.cos().max(0.0) * go * 1.1 * (1.0 - rest) * if front_leg { 1.0 } else { -0.6 } - lick * 0.9;
            let hip = body([0.0, leg, z]);
            let hy = hip[1].max(0.9);
            let upper = |p: V3| { let q = turn(p, leg, z, a); [q[0], (q[1] - leg + hy).max(0.0), q[2] + hip[2] - z] };
            let h = leg * 0.5;
            let kn = turn([0.0, h, z], leg, z, a);
            let lower = |p: V3| { let q = turn(p, h, z, a + knee); [q[0], (q[1] - h + kn[1] - leg + hy).max(0.0), q[2] + kn[2] - z + hip[2] - z] };
            let cx = x * (half - 0.9);
            part([cx - 0.95, h - 0.3, z - 0.95], [cx + 0.95, leg + 0.8, z + 0.95], &upper, fur);
            part([cx - 0.75, 0.8, z - 0.75], [cx + 0.75, h + 0.3, z + 0.75], &lower, fur);
            part([cx - 0.95, 0.0, z - 0.95], [cx + 0.95, 1.0, z + 1.2], &lower, pale);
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
        g.player.hotbar.inv.s[0] = Stack { id: rc_world::block::RAW_CHICKEN, n: 1, wear: 0 };
        g.player.hotbar.sync();
        assert!(g.use_pet() && g.chickens[0].tamed() && g.player.hotbar.held() == 0);
        let far = [([0.5f32, 4.0, 12.5], 0u16)];
        assert_eq!(g.chickens[0].owner, crate::social::my_nick());
        let me = crate::social::my_nick();
        // outro jogador bem perto não rouba o bicho: ele vai para o dono
        chicken::aim(&mut g.chickens, &[("Outro", [0.5, 4.0, -1.0]), (&me, far[0].0)]);
        chicken::think(&mut g.chickens, &far, &[]);
        let before = g.chickens[0].pos[2];
        for _ in 0..30 { chicken::think(&mut g.chickens, &far, &[]); let w = &g.world; g.chickens[0].tick(&|p| (w.get(rc_core::BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) != 0, false)) }
        assert!(g.chickens[0].pos[2] > before + 0.5, "{:?}", g.chickens[0].pos);
        g.chickens[0].coat |= SIT_BIT | TAMED_BIT;
        let at = g.chickens[0].pos;
        for _ in 0..30 { chicken::think(&mut g.chickens, &far, &[]); let w = &g.world; g.chickens[0].tick(&|p| (w.get(rc_core::BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) != 0, false)) }
        assert!((g.chickens[0].pos[2] - at[2]).abs() < 0.3);
    }

    #[test]
    fn so_o_dono_manda_e_o_dono_vai_para_o_save() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        g.chickens.clear();
        g.chickens.push(Chicken::of(9, [0.5, 4.0, 2.5], 2));
        assert_eq!(g.chickens[0].pet_act("Ana", true), Some(true));
        assert_eq!(g.chickens[0].pet_act("Beto", false), Some(false));
        assert!(!g.chickens[0].told_to_sit());
        assert_eq!(g.chickens[0].pet_act("Ana", false), Some(true));
        assert!(g.chickens[0].told_to_sit());
        let t = g.animals_text();
        g.load_animals(&t);
        assert_eq!((g.chickens[0].owner.as_str(), g.chickens[0].tamed()), ("Ana", true));
        g.load_animals("9 0.5 4 2.5 7\n");   // save antigo: sem dono
        assert!(g.chickens[0].owner.is_empty());
        // convidado domestica pelo pedido `PT` (só perto e com a comida na mão)
        g.chickens = vec![Chicken::of(8, [0.5, 4.0, 2.5], 2)];
        g.set_tag(5, "-", "0", "Caio");
        g.others.insert(5, ([0.5, 4.0, 30.5], 0.0, rc_world::block::RAW_CHICKEN, 0.0, false));
        g.pet_msg(5, 0);
        assert!(!g.chickens[0].tamed());
        g.others.insert(5, ([0.5, 4.0, 0.5], 0.0, rc_world::block::RAW_CHICKEN, 0.0, false));
        g.pet_msg(5, 0);
        assert!(g.chickens[0].tamed() && g.chickens[0].owner == "Caio");
        g.rename_owner("Caio", "Davi");   // Caio ainda conectado: nada muda
        assert_eq!(g.chickens[0].owner, "Caio");
        g.set_tag(5, "-", "0", "Davi");
        assert_eq!(g.chickens[0].owner, "Davi");
    }
}
