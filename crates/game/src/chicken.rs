//! Galinha com textura 16x: perambula, cisca, senta, olha em volta, apanha (foge e morre), pula degraus de 1 bloco, dá voos curtos (sai de buracos de até 3) e boia. Só nasce pelo ovo (sem spawn natural).
use crate::{mesh::shade, model::{quad, V3}};
use rc_gfx::{Batch, Pipeline};

pub struct Chicken { pub kind: u8, pub corpse: u8, pub pos: [f32; 3], prev: [f32; 3], vy: f32, yaw: f32, prev_yaw: f32, turn: f32, ground: bool, moving: bool, timer: u32, rng: u32, step: f32, prev_step: f32, age: u32,
    speed: f32, peck: u32, look: f32, head_yaw: f32, prev_head: f32, hp: i32, hurt: u32, panic: u32, pub dead: u32, push: [f32; 2], pub voice: Option<bool>,
    fly: u32, sit: u32, land: u32, air: f32, prev_air: f32, sat: f32, prev_sat: f32 }

impl Chicken {
    pub fn new(pos: [f32; 3], seed: u32) -> Self {
        let yaw = (seed % 628) as f32 / 100.0;
        Self { kind: 0, corpse: 0, pos, prev: pos, vy: 0.0, yaw, prev_yaw: yaw, turn: yaw, ground: false, moving: false, timer: 20, rng: seed | 1, step: 0.0, prev_step: 0.0, age: 0, speed: 0.0, peck: 0, look: 0.0, head_yaw: 0.0, prev_head: 0.0, hp: 4, hurt: 0, panic: 0, dead: 0, push: [0.0; 2], voice: None, fly: 0, sit: 0, land: 0, air: 0.0, prev_air: 0.0, sat: 0.0, prev_sat: 0.0 }
    }
    /// 0 galinha, 1 galo, 2 pintinho.
    pub fn of(kind: u8, pos: [f32; 3], seed: u32) -> Self { let mut c = Self::new(pos, seed); c.kind = kind; c.hp = [4, 6, 2, 10, 8][kind as usize % 5]; c }
    pub fn size(&self) -> f32 { [1.0, 1.15, 0.5, 1.5, 1.1][self.kind as usize % 5] }
    /// Boi (3) e porco (4): caixas; pernas giram no quadril, cabeça olha/pasta, tomba ao morrer.
    fn cattle(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let cow = self.kind == 3;
        let (hide, spot, nose, hoof) = if cow { (0x5A3A24FF, 0xE8E4DCFF, 0xD8A8A0FF, 0x2A201AFF) } else { (0xF0A0A8FF, 0xE08890FF, 0xC86878FF, 0x8A4A50FF) };
        let (leg, wide, long): (f32, f32, f32) = if cow { (0.65, 0.34, 0.6) } else { (0.3, 0.3, 0.45) };
        let top = leg + if cow { 0.65 } else { 0.5 };
        let go = ((self.step - self.prev_step) * 2.0).clamp(0.0, 1.0);
        let swing = (l(self.prev_step, self.step) * if cow { 0.8 } else { 1.0 }).sin() * 0.55 * go;
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        // frente = +z, igual ao andar: (-sen, cos)
        let tf = |p: V3| { let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + wide * fall); [feet[0] + x * c - p[2] * s, feet[1] + y, feet[2] + x * s + p[2] * c] };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        let state = self.corpse;
        let mut part = |min: V3, max: V3, col: u32, joint: &dyn Fn(V3) -> V3| crate::model::cuboid(b, min, max, &|p| tf(joint(p)), &|i, _| {
            let k = light * [0.8, 0.8, 0.6, 1.0, 0.7, 0.9][i];
            let col = match state { 2 => 0xC9786AFF, 3 => (col >> 1 & 0x6F7F_5F00) + 0x0A1E_0800 | 0xFF, _ => col };
            Some((shade(if red { 0xE05050FF } else { col }, k), 0))
        });
        let still = |p: V3| p;
        part([-wide, leg, -long], [wide, top, long], hide, &still);
        part([-wide - 0.01, leg + 0.15, -long * 0.5], [wide + 0.01, top + 0.01, long * 0.15], spot, &still);
        // cabeça: gira no pescoço (olhar em volta) e desce para pastar
        let graze = if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 8.0).min((36.0 - u) / 8.0).clamp(0.0, 1.0) } else { 0.0 };
        let (ps, pc) = (graze * 0.9).sin_cos();
        let (hs, hc) = (l(self.prev_head, self.head_yaw) * 0.6).sin_cos();
        let neck = top - 0.15;
        let head = |p: V3| { let (y, z) = (p[1] - neck, p[2] - long); let (y, z) = (y * pc - z * ps, y * ps + z * pc); [p[0] * hc - z * hs, neck + y, long + p[0] * hs + z * hc] };
        part([-0.22, top - 0.3, long - 0.05], [0.22, top + 0.1, long + 0.35], hide, &head);
        part([-0.14, top - 0.3, long + 0.35], [0.14, top - 0.1, long + 0.4], nose, &head);
        for x in [-1.0f32, 1.0] {
            part([x * 0.15 - 0.035, top - 0.08, long + 0.35], [x * 0.15 + 0.035, top - 0.01, long + 0.36], 0x151515FF, &head);   // olho
            part([x * 0.06 - 0.02, top - 0.22, long + 0.4], [x * 0.06 + 0.02, top - 0.17, long + 0.41], hoof, &head);   // narina
            part([x * 0.27 - 0.06, top - 0.02, long + 0.08], [x * 0.27 + 0.06, top + 0.06, long + 0.18], hide, &head);   // orelha
            if cow { part([x * 0.17 - 0.03, top + 0.1, long + 0.1], [x * 0.17 + 0.03, top + 0.24, long + 0.16], spot, &head) }
        }
        part([-0.035, if cow { leg + 0.05 } else { top - 0.2 }, -long - 0.06], [0.035, top - 0.05, -long], hide, &still);   // rabo
        // pernas em diagonal, girando no quadril; o casco acompanha
        for (x, z, d) in [(-1.0f32, -1.0f32, 1.0f32), (1.0, -1.0, -1.0), (-1.0, 1.0, -1.0), (1.0, 1.0, 1.0)] {
            let (x, z) = (x * (wide - 0.1), z * (long - 0.12));
            let (ls, lc) = (swing * d).sin_cos();
            let hip = |p: V3| { let (y, w) = (p[1] - leg, p[2] - z); [p[0], (leg + y * lc - w * ls).max(0.0), z + y * ls + w * lc] };
            part([x - 0.09, 0.1, z - 0.09], [x + 0.09, leg, z + 0.09], hide, &hip);
            part([x - 0.095, 0.0, z - 0.095], [x + 0.095, 0.1, z + 0.095], hoof, &hip);
        }
    }
    /// Meia largura e alcance à frente (focinho), para não atravessar parede.
    pub fn radius(&self) -> (f32, f32) { match self.kind { 3 => (0.36, 0.95), 4 => (0.32, 0.8), _ => (0.0, 0.25) } }
    /// Corpo deitado no chão. `state`: 1 fresco, 2 depenado, 3 podre.
    pub fn body(kind: u8, state: u8, pos: [f32; 3], yaw: f32) -> Self {
        let mut c = Self::new(pos, 1); (c.kind, c.corpse, c.dead, c.age) = (kind, state, 100, 100); (c.yaw, c.prev_yaw) = (yaw, yaw); c
    }
    fn rand(&mut self) -> u32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng }
    /// Distância ao longo do raio (`dir` unitário) até a galinha viva, se ele a atravessa.
    pub fn ray(&self, eye: [f32; 3], dir: [f32; 3]) -> Option<f32> {
        if self.dead > 0 { return None }
        let (r, h) = (0.3 * self.size(), 0.95 * self.size());
        ray_box(eye, dir, [self.pos[0] - r, self.pos[1], self.pos[2] - r], [self.pos[0] + r, self.pos[1] + h, self.pos[2] + r])
    }
    /// Golpe vindo na direção horizontal `dir`: empurra, assusta e tira vida. false = ainda invulnerável.
    pub fn hit(&mut self, dir: [f32; 2], damage: i32) -> bool {
        if self.hurt > 0 || self.dead > 0 { return false }
        let n = dir[0].hypot(dir[1]).max(0.001);
        (self.hp, self.hurt, self.panic, self.peck, self.timer) = (self.hp - damage, 10, 80, 0, 0);
        self.sit = 0;
        (self.push, self.vy, self.ground, self.voice) = ([dir[0] / n * 0.22, dir[1] / n * 0.22], 0.3, false, Some(true));
        if self.hp <= 0 { self.dead = 1 }
        true
    }
    pub fn shove(&mut self, v: [f32; 2]) { self.push = [self.push[0] + v[0], self.push[1] + v[1]] }
    /// 1 tick. `at(ponto)` = (sólido, água).
    pub fn tick(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        (self.prev, self.prev_yaw, self.prev_step) = (self.pos, self.yaw, self.step);
        self.age += 1;
        self.prev_head = self.head_yaw;
        (self.prev_air, self.prev_sat) = (self.air, self.sat);
        (self.fly, self.sit, self.land) = (self.fly.saturating_sub(1), self.sit.saturating_sub(1), self.land.saturating_sub(1));
        let cattle = self.kind >= 3;
        let line = match self.kind { 3 => 0.8, 4 => 0.5, _ => 0.35 };   // linha de boiar pelo tamanho
        let water = at([self.pos[0], self.pos[1] + 0.2, self.pos[2]]).1;   // nadando
        let deep = at([self.pos[0], self.pos[1] + line, self.pos[2]]).1;   // abaixo da linha de boiar
        let firm = self.ground || water;   // no ar não muda de ideia
        (self.hurt, self.peck, self.panic) = (self.hurt.saturating_sub(1), self.peck.saturating_sub(1), self.panic.saturating_sub(1));
        if self.dead > 0 { self.dead += 1; self.moving = false; self.peck = 0 }
        else if self.panic > 0 {   // fuga: corre e muda de rumo toda hora
            if self.timer == 0 { self.timer = 8 + self.rand() % 10; self.turn = (self.rand() % 628) as f32 / 100.0 }
            (self.moving, self.look) = (true, 0.0);
        } else if self.timer == 0 && firm {
            let r = self.rand() % 10;
            (self.moving, self.sit) = (r < 5, 0);
            self.timer = 20 + self.rand() % 70;
            self.look = 0.0;
            if self.moving { self.turn = (self.rand() % 628) as f32 / 100.0 }
            else if r < 7 { self.peck = 36; self.timer = self.timer.max(40) }
            else if r == 9 { self.sit = 100 + self.rand() % 120; self.timer = self.sit }
            else { self.look = (self.rand() % 200) as f32 / 100.0 - 1.0 }
            if self.kind < 3 && self.moving && self.ground && self.rand() % 8 == 0 { self.fly = 9; self.voice = Some(false); self.vy = 0.3; self.ground = false; self.timer = self.timer.max(30) }   // voinho
            if self.rand() % 6 == 0 { self.voice = Some(false) }
        }
        if water && self.dead == 0 { (self.moving, self.sit, self.peck) = (true, 0, 0) }   // na água não para: rema até a margem
        self.timer = self.timer.saturating_sub(1);
        self.head_yaw += (self.look - self.head_yaw).clamp(-0.3, 0.3);   // vira a cabeça em estalos curtos
        let d = (self.turn - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let spin = if cattle && self.panic == 0 { 0.1 } else { 0.25 };
        if self.dead == 0 { self.yaw += d.clamp(-spin, spin) }
        // cercada (buraco): vira para o lado de saída mais baixo
        if self.ground && self.dead == 0 && self.sit == 0 && self.fly == 0 {
            let [x, y, z] = self.pos;
            let side = |k: usize, h: f32| { let (dx, dz) = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)][k % 4]; at([x + dx * 0.6, y + h, z + dz * 0.6]).0 };
            let walled = (0..4).all(|k| side(k, 0.1));
            let k0 = (self.rng % 4) as usize;
            let way = |k: usize| (k as f32) * std::f32::consts::FRAC_PI_2;
            if walled && !(self.moving && (0..4).any(|k| (self.turn - way(k)).abs() < 0.01)) {
                if let Some(k) = [1.1, 2.1, 3.1].iter().find_map(|&h| (k0..k0 + 4).find(|&k| !side(k, h))) {
                    (self.turn, self.moving, self.timer) = (way(k % 4), true, 40);
                }
            }
        }
        let goal = if !self.moving { 0.0 } else if !self.ground && !water { 0.11 } else if self.panic > 0 { 0.13 } else if water { 0.06 } else { 0.045 };
        self.speed += (goal - self.speed) * 0.3;
        // cai devagar (asas); na água sobe e boia meio submersa (salto para a margem não é freado)
        self.vy = if water && self.vy < 0.2 { if deep { (self.vy + 0.02).min(0.06) } else { self.vy * 0.3 } } else if self.fly > 0 { (self.vy + 0.08).min(0.17) } else { (self.vy - 0.08) * if self.vy < 0.0 && !cattle { 0.6 } else { 0.98 } };
        let y = self.pos[1] + self.vy;
        let was = self.ground;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true; if !was { self.land = 5 } }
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
            let (half, reach) = self.radius();
            let ahead = [self.pos[0] + dx * (v + reach), self.pos[1] + 0.1, self.pos[2] + dz * (v + reach)];   // inclui o bico/focinho
            let blocked = [-half, 0.0, half].iter().any(|&o| at([ahead[0] + dz * o, ahead[1], ahead[2] - dx * o]).0);   // e os dois cantos
            if !blocked { self.pos[0] += dx * v; self.pos[2] += dz * v; walked = v }
            else if (self.ground || water) && self.fly == 0 && d.abs() < 0.3 {
                let free = |h: f32| !at([ahead[0], ahead[1] + h, ahead[2]]).0;
                if free(1.0) { self.vy = 0.5; self.ground = false; self.timer = self.timer.max(20) }   // pulo de 1 bloco
                else if !cattle && (free(2.0) || free(3.0)) { self.fly = if free(2.0) { 15 } else { 22 }; self.vy = 0.17; self.ground = false; self.timer = self.timer.max(40) }
                else { self.timer = 0 }
            }
        }
        if self.ground || water { self.step += walked * 12.0 }
        let air = if self.ground || water || self.dead > 0 { 0.0 } else { 1.0 };
        self.air += (air - self.air) * 0.4;
        self.sat += (if self.sit > 0 { 1.0 } else { 0.0 } - self.sat) * 0.2;
    }
    /// Malha interpolada (px do modelo: x lado, y cima, z frente).
    pub fn mesh(&self, b: &mut Batch, t: f32, light: f32) {
        if self.kind >= 3 { return self.cattle(b, t, light) }
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let yaw = self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t;
        let (s, c) = yaw.sin_cos();
        let age = self.age as f32 + t;
        let go = ((self.step - self.prev_step) * 2.0).min(1.0);   // 0 parada .. 1 andando
        let step = l(self.prev_step, self.step);
        let (air, sat) = (l(self.prev_air, self.air), l(self.prev_sat, self.sat));
        let squash = (self.land as f32 - t).max(0.0) * 0.3;
        // batida: fase lenta (~3 por segundo); a ponta da asa vem atrasada em relação ao ombro
        let (amp, base, w) = if self.dead > 0 { (0.0, if self.corpse > 0 { 0.1 } else { 0.3 }, 0.0) } else if air > 0.1 { (0.75 * air, 1.15 * air, 0.95) }
            else if self.panic > 0 { (0.35, 0.45, 0.85) } else if self.age % 230 < 24 { let e = (age % 230.0 / 24.0 * std::f32::consts::PI).sin().max(0.0); (0.3 * e, 0.4 * e, 0.7) } else { (0.0, 0.0, 0.0) };
        let ph_w = age * w;
        let (flap, bend) = (base + amp * ph_w.sin(), amp * 0.6 * (ph_w - 1.2).sin());
        // ciscada: desce rápido e dá 3 bicadas no chão
        let pk = if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 6.0).min(1.0).min((36.0 - u).max(0.0) / 6.0) } else { 0.0 };
        let neck = pk * (1.75 + 0.3 * (age * 1.4).sin()) + air * 0.35 - sat * 0.15;
        // vai e vem do pescoço: senoide contínua, uma vez por passada
        let thrust = step.sin() * 0.55;
        let fall = ((self.dead as f32 + t - 1.0).max(0.0) / 9.0).min(1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.57 + step.sin() * 0.07 * go).sin_cos();   // ginga e tombo ao morrer
        let tip = pk * 0.45 + air * 0.22;
        let (ts, tc) = tip.sin_cos();
        let breath = (age * 0.2).sin() * 0.12;
        let up = step.sin().abs() * 0.5 * go - sat * 4.5 - squash;
        let wag = (age * 0.45).sin() * 0.09 + step.sin() * 0.2 * go;
        let size = self.size();
        let world = |p: V3| -> V3 {
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 3.0 * fall);
            let p = [(x + 8.0 * (self.corpse > 0) as u8 as f32) * size / 16.0, y * size / 16.0, p[2] * size / 16.0];
            [feet[0] + p[0] * c - p[2] * s, feet[1] + p[1], feet[2] + p[0] * s + p[2] * c]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        let (chick, cock, bare, rot) = (self.kind == 2, self.kind == 1, self.corpse == 2, self.corpse == 3);
        // (corpo, peito, pescoço, asa, ponta, rabo)
        let [cb, cp, cn, cw, ct, cr]: [u32; 6] = if bare { [0xE9B59AFF, 0xF0C2A8FF, 0xE3AB90FF, 0xDDA387FF, 0xD29579FF, 0xC98C72FF] }
            else if chick { [0xF7D84AFF, 0xFCE570FF, 0xF7D84AFF, 0xE8C23CFF, 0xDDB232FF, 0xE8C23CFF] }
            else if cock { [0x8A3A1EFF, 0x2A2420FF, 0xE08A28FF, 0x6E2A16FF, 0x1F4A3AFF, 0x14382CFF] }
            else { [0xF2F2F2FF, 0xF8F8F8FF, 0xEEEEEEFF, 0xDCDCDCFF, 0xC0C0C0FF, 0xE0E0E0FF] };
        // cada face é fatiada em texels de 1 px do modelo (16 por bloco), com tom próprio e fixo
        let mut id = 0u32;
        let mut part = |min: V3, max: V3, tf: &dyn Fn(V3) -> V3, col: u32, skin: Skin| {
            id += 1;
            let col = if rot { (col >> 1 & 0x6F7F_5F00) + 0x0A1E_0800 | 0xFF } else { col };
            let col = if red { col & 0xFF00_00FF | (col >> 1) & 0x007F_7F00 } else { col };
            let mid = world(tf([0, 1, 2].map(|i| (min[i] + max[i]) * 0.5)));
            for a in 0..3usize { for s in [0u32, 1] {
                let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                let n = [u, v].map(|i| (max[i] - min[i] - 0.05).ceil().max(1.0) as u32);
                for i in 0..n[0] { for j in 0..n[1] {
                    let at = |i: u32, j: u32| { let mut p = [0.0; 3]; p[a] = if s == 1 { max[a] } else { min[a] };
                        p[u] = min[u] + (max[u] - min[u]) * i as f32 / n[0] as f32; p[v] = min[v] + (max[v] - min[v]) * j as f32 / n[1] as f32; world(tf(p)) };
                    let pts = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    let out: V3 = std::array::from_fn(|k| (pts[0][k] + pts[2][k]) * 0.5 - mid[k]);
                    // z (ao longo do corpo) e y de cada texel, qualquer que seja a face
                    let (y, z) = match a { 0 => (i, j), 1 => (j, i), _ => (j, 0) };
                    let h = (id * 7919 + (a as u32 * 2 + s) * 631 + i * 157 + j * 37).wrapping_mul(2654435761) >> 24;
                    let k = match skin {
                        Skin::Flat => 1.0,
                        Skin::Skin => 1.0 - (h % 3) as f32 * 0.055,
                        Skin::Feather => 1.0 - (h % 3) as f32 * 0.03 - if (z + 2 * y) % 4 == 0 { 0.09 } else { 0.0 } - if a != 1 && y == 0 { 0.06 } else { 0.0 },
                    };
                    let uv = [[0, 0], [256, 0], [256, 256], [0, 256]];
                    quad(b, pts, uv, 0, shade(col, light * lit(out) * k), out);
                } }
            } }
        };
        // tronco: inclina para a frente em torno do quadril (ciscar)
        let body = |p: V3| { let (y, z) = (p[1] - 6.0, p[2]); [p[0], 6.0 + y * tc - z * ts + up, y * ts + z * tc] };
        part([-3.0, 5.0, -4.0], [3.0, 11.0 + breath, 4.0], &body, cb, Skin::Feather);
        part([-2.0, 6.0, 4.0], [2.0, 10.0, 5.0], &body, cp, Skin::Feather);   // peito
        let tail = |p: V3| body([p[0] - wag * (p[2] + 4.0) * 2.0, p[1], p[2]]);
        if !chick { part([-2.0, 8.0, -6.0], [2.0, 12.0, -4.0], &tail, if bare { cb } else { cr }, Skin::Feather) }   // rabo
        if !chick && !bare { part([-1.0, 11.0, -7.0], [1.0, 14.0, -5.0], &tail, cr, Skin::Feather) }
        if cock && !bare { for (min, max) in [([-0.8, 13.0, -9.0], [0.8, 16.0, -6.5]), ([-0.6, 11.0, -11.0], [0.6, 14.5, -9.0]), ([-0.5, 8.0, -12.0], [0.5, 11.5, -10.8])] { part(min, max, &tail, cr, Skin::Feather) } }
        // pescoço e cabeça
        let (ns, nc) = neck.sin_cos();
        let (hs, hc) = l(self.prev_head, self.head_yaw).sin_cos();
        let base = body([0.0, 9.5, 3.0]);
        let (qs, qc) = (l(self.prev_head, self.head_yaw) * 0.3).sin_cos();   // inclina a cabeça, curiosa
        let head = |p: V3| {
            let (px, py) = (p[0] * qc - (p[1] - 12.0) * qs, p[0] * qs + (p[1] - 12.0) * qc + 12.0);
            let (x, z) = (px * hc - (p[2] - 4.0) * hs, px * hs + (p[2] - 4.0) * hc + 4.0);
            let (y, z) = (py - 9.5, z - 3.0);
            [x, base[1] + y * nc - z * ns, base[2] + y * ns + z * nc + thrust * 1.6 * go]
        };
        part([-1.5, 8.5, 2.5], [1.5, 11.5, 4.5], &head, cn, Skin::Feather);
        part([-2.0, 11.0, 3.0], [2.0, 15.0, 6.0], &head, cn, Skin::Feather);
        part([-1.5, 12.0, 6.0], [1.5, 13.0, 8.0], &head, 0xF0AC40FF, Skin::Skin);   // bico de cima
        part([-1.0, 11.4, 6.0], [1.0, 12.0, 7.4], &head, 0xC9862BFF, Skin::Skin);
        if !chick { part([-1.0, if cock { 8.6 } else { 9.6 }, 5.8], [1.0, 11.4, 6.8], &head, 0xC8302AFF, Skin::Skin);   // barbela
        part([-0.5, 15.0, if cock { 2.5 } else { 3.5 }], [0.5, if cock { 17.0 } else { 16.0 }, 5.5], &head, 0xD23830FF, Skin::Skin);   // crista
        part([-0.5, if cock { 17.0 } else { 16.0 }, 3.5], [0.5, if cock { 18.5 } else { 17.0 }, 5.0], &head, 0xC8302AFF, Skin::Skin) }
        let eye = if self.dead > 0 || self.age % 70 < 3 { 0xB8B8B8FF } else { 0x151515FF };   // pisca
        for side in [-1.0f32, 1.0] {
            part([side * 2.0 - 0.1, 13.0, 4.0], [side * 2.0 + 0.1, 14.0, 5.0], &head, eye, Skin::Flat);
            let (fs, fc) = (flap * side).sin_cos();
            let wing = |p: V3| { let (x, y) = (p[0] - side * 3.0, p[1] - 10.0); body([side * 3.0 + x * fc - y * fs, 10.0 + x * fs + y * fc, p[2]]) };
            let (bs, bc) = (bend * side).sin_cos();
            let outer = |p: V3| { let (x, y) = (p[0] - side * 3.5, p[1] - 8.2); wing([side * 3.5 + x * bc - y * bs, 8.2 + x * bs + y * bc, p[2]]) };
            part([side * 3.5 - 0.5, 8.2, -3.0], [side * 3.5 + 0.5, 10.0, 3.0], &wing, cw, Skin::Feather);
            part([side * 3.5 - 0.45, 6.2, -3.5], [side * 3.5 + 0.45, 8.3, 2.5], &outer, cw, Skin::Feather);
            if !bare { part([side * 3.5 - 0.4, 6.6, -5.5], [side * 3.5 + 0.4, 8.6, -3.5], &outer, ct, Skin::Feather) }
            if sat > 0.5 { continue }   // sentada: pernas recolhidas
            // perna em 2 partes: a coxa balança e, no ar, a canela dobra para trás e o pé sai do chão
            let ph = step + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            let (a, lift) = (ph.sin() * 0.45 * go * (1.0 - air) - 0.8 * air, ph.cos().max(0.0) * go * (1.0 - air) + 0.8 * air);
            let turn = |p: V3, y0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, z) = (p[1] - y0, p[2]); [p[0], y0 + y * c + z * s, z * c - y * s] };
            let drop = 5.5 * (1.0 - a.cos());   // o pé de apoio não sai do chão
            let thigh = |p: V3| { let q = turn(p, 5.5, a); [q[0], q[1] - drop, q[2]] };
            let knee = thigh([side * 1.5, 3.0, 0.0]);
            let shin = |p: V3| { let q = turn(p, 3.0, a - lift * 0.9); [q[0], q[1] - 3.0 + knee[1], q[2] + knee[2]] };
            part([side * 1.5 - 0.8, 3.0, -0.8], [side * 1.5 + 0.8, 6.0, 0.8], &thigh, cb, Skin::Feather);
            part([side * 1.5 - 0.4, 0.0, -0.4], [side * 1.5 + 0.4, 3.2, 0.4], &shin, 0xE8A33DFF, Skin::Skin);
            // pé sempre deitado, preso na ponta da canela
            let tip = shin([side * 1.5, 0.0, 0.0]);
            let foot = |p: V3| [p[0], p[1] + tip[1].max(0.0), p[2] + tip[2]];
            part([side * 1.5 - 1.1, 0.0, -0.4], [side * 1.5 + 1.1, 0.5, 0.6], &foot, 0xD8922FFF, Skin::Skin);
            for toe in [-0.8f32, 0.0, 0.8] { part([side * 1.5 + toe - 0.3, 0.0, 0.6], [side * 1.5 + toe + 0.3, 0.5, 2.0], &foot, 0xD8922FFF, Skin::Skin) }
        }
    }
}

#[derive(Clone, Copy)]
enum Skin { Feather, Skin, Flat }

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

pub fn batch<'a>(list: impl IntoIterator<Item = &'a Chicken>, t: f32, light: &dyn Fn([f32; 3]) -> f32) -> Batch {
    let mut b = Batch { faces: [0; 6], hide: 0, pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    for c in list { c.mesh(&mut b, t, light(c.pos)) }
    b
}

#[cfg(test)]
mod tests {
    #[test]
    fn boi_olha_para_onde_anda_e_para_antes_da_parede() {
        use super::*;
        let mut c = Chicken::of(3, [0.5, 1.0, 0.5], 7);
        (c.yaw, c.prev_yaw, c.turn) = (1.5708, 1.5708, 1.5708);   // anda para -x
        let b = batch([&c], 1.0, &|_| 1.0);
        let (lo, hi) = b.vertices.iter().fold((9.0f32, -9.0f32), |(a, z), v| (a.min(v.pos[0]), z.max(v.pos[0])));
        assert!(0.5 - lo > hi - 0.5, "focinho tem de ficar do lado -x");
        let wall = |p: [f32; 3]| (p[1] < 1.0 || p[0] < -2.0, false);
        for _ in 0..200 { (c.turn, c.moving, c.timer) = (1.5708, true, 9); c.tick(&wall); }
        assert!(c.pos[0] - 0.95 >= -2.05 && c.pos[1] < 1.1, "{:?}", c.pos);
    }
    #[test]
    fn galinha_cai_e_fica_no_chao() {
        let mut c = super::Chicken::new([0.5, 6.0, 0.5], 7);
        for _ in 0..400 { c.tick(&|p| (p[1] < 4.0, false)) }
        assert_eq!(c.pos[1], 4.0);
        assert!(c.pos[0] != 0.5 || c.pos[2] != 0.5, "não andou");
    }
    #[test]
    fn galinha_sai_de_buracos_e_sobe_degrau() {
        // buraco 1×1 com 1, 2 e 3 blocos de fundo (chão em y=4)
        for depth in 1..=3 { for seed in [3, 7, 99, 1234] {
            let floor = 4.0 - depth as f32;
            let mut c = super::Chicken::new([0.5, floor, 0.5], seed);
            let at = |p: [f32; 3]| (p[1] < floor || (p[1] < 4.0 && !(p[0].floor() == 0.0 && p[2].floor() == 0.0)), false);
            assert!((0..600).any(|_| { c.tick(&at); c.pos[1] >= 4.0 && (c.pos[0].floor() != 0.0 || c.pos[2].floor() != 0.0) }), "presa: fundo {depth}, semente {seed}");
        } }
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

#[cfg(test)]
mod swim_tests {
    use super::Chicken;
    #[test]
    fn boia_e_sai_da_agua() {
        // piscina x,z em -2..2 (fundo y=0, superfície y=4); margem de pedra em volta, no nível da água
        let at = |p: [f32; 3]| { let pool = p[0].abs() < 2.0 && p[2].abs() < 2.0; (p[1] < 0.0 || (!pool && p[1] < 4.0), pool && p[1] >= 0.0 && p[1] < 4.0) };
        let mut c = Chicken::new([0.0, 1.0, 0.0], 7);
        for _ in 0..80 { c.tick(&at); if c.pos[1] > 3.5 { break } }
        assert!(c.pos[1] > 3.5 && c.pos[1] < 4.0, "nao boiou: {}", c.pos[1]);
        let out = (0..2000).any(|_| { c.tick(&at); c.pos[1] >= 4.0 && c.pos[0].abs().max(c.pos[2].abs()) > 2.0 });
        assert!(out, "nao saiu: {:?}", c.pos);
    }
}
