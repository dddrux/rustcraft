//! Animação do jogador, fórmulas do vanilla 1.12.2. Atualizada a 20 TPS (`tick`); o desenho interpola com `at(alpha)`.
//! Alimenta o corpo em 3ª pessoa (`model`) e a mão em 1ª pessoa (`hand`).
use crate::player::Player;
use std::f32::consts::PI;

pub fn wrap(a: f32) -> f32 { (a + PI).rem_euclid(2.0 * PI) - PI }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Valores por tick (ângulos em radianos, exceto `arm_*` em graus como no vanilla).
#[derive(Clone, Copy, Default)]
pub struct Snap {
    /// Cabeça maior que o corpo: 0 = adulto, 0.5 = bebê.
    pub baby: f32,
    pub zed: bool,    // zumbi: braços esticados
    pub limb: f32,    // fase do balanço de pernas/braços
    pub amt: f32,     // amplitude (0..1) ~ velocidade
    pub body: f32,    // yaw do corpo (renderYawOffset)
    pub swing: f32,   // progresso do golpe 0..1
    pub equip: f32,   // 0..1: mão subindo/descendo ao trocar de item
    pub arm_pitch: f32, pub arm_yaw: f32,   // atraso do braço em relação à câmera
    pub walk: f32,    // distância andada (fase do balanço da mão)
    pub bob: f32,     // amplitude do balanço
    pub tilt: f32,    // inclinação da câmera ao pular/cair (cameraPitch do vanilla, graus)
    pub age: f32,
    pub wave: f32,    // 0..1: braço direito erguido acenando
    pub swim: f32,    // 0..1: dentro d'água
    pub cheer: f32,   // 0..1: os dois braços para o alto (comemorando)
    pub air: f32,     // 0..1: no ar (pulo/queda)
    pub land: f32,    // amortecimento ao pousar, sobe rápido e volta a 0
    pub hit: f32,     // força do último impacto (alvo de `land`)
    pub pose: u8, pub pw: f32,   // emote e quanto ele já entrou (0..1)
    pub run: f32,     // 0..1: correndo
    pub water: f32,   // 0..1: dentro d'água (braçadas)
    pub bank: f32,    // -1..1: inclinação para o lado (+ = direita), de andar de lado ou virar correndo
    pub vy: f32,      // velocidade vertical suavizada (blocos/tick)
    pub fly: f32,     // 0..1: voando (entra e sai suave)
    pub back: f32,    // 0..1: andando de costas
    pub climb: f32,   // 0..1: peso da pose de escalada
    pub ck: f32,      // 0..1: progresso da escalada
    pub turn: f32,    // -1..1: virando parado, dando passos (+ = para a direita)
    pub tp: f32,      // fase dos passos do giro
    pub spd: f32,     // velocidade horizontal do tick (blocos)
    pub acc: f32,     // -1..1: arrancando (+) ou freando (-)
}

pub struct Anim { pub prev: Snap, pub cur: Snap, swing_t: i32, swinging: bool, turning: bool, /// Id do item que a mão está mostrando (troca na hora).
    pub shown: u16 }

impl Anim {
    pub fn new(p: &Player) -> Self {
        let s = Snap { body: p.yaw, equip: 1.0, arm_pitch: p.pitch.to_degrees(), arm_yaw: p.yaw.to_degrees(), ..Default::default() };
        Self { prev: s, cur: s, swing_t: 0, swinging: false, turning: false, shown: p.hotbar.held() }
    }
    /// Começa um golpe (clique esquerdo, quebrar ou colocar bloco); ignorado se o golpe atual ainda está na 1ª metade.
    pub fn punch(&mut self) { if !self.swinging || self.swing_t >= 3 || self.swing_t < 0 { self.swing_t = -1; self.swinging = true } }

    /// 1 tick; chamar depois do movimento do jogador (usa `pos - prev` como velocidade).
    pub fn tick(&mut self, p: &Player, hitting: bool) {
        if hitting { self.punch() }
        self.prev = self.cur;
        if self.swinging { self.swing_t += 1; if self.swing_t >= 6 { self.swing_t = 0; self.swinging = false } } else { self.swing_t = 0 }
        let c = &mut self.cur;
        let (dx, dz) = (p.pos[0] - p.prev[0], p.pos[2] - p.prev[2]);
        let (d2, d) = (dx * dx + dz * dz, (dx * dx + dz * dz).sqrt());
        if p.pose != 0 && p.pose == c.pose { c.pw += (1.0 - c.pw) * 0.22 } else { c.pw *= 0.65; if c.pw < 0.05 { c.pose = p.pose; c.pw = 0.0 } }
        let body = c.body;
        c.swing = self.swing_t.max(0) as f32 / 6.0;
        c.amt = if p.climb.is_some() { 0.0 } else { c.amt + ((d * 4.0).min(1.0) - c.amt) * 0.3 };
        // de costas (mesmo critério do yaw do corpo): a passada roda ao contrário; parado, mantém o último sentido
        if d2 > 0.0025 { let back = wrap(p.yaw - (-dx).atan2(dz)).abs() > 95f32.to_radians(); c.back += ((back as u8 as f32) - c.back) * 0.3 }
        c.limb += c.amt * (1.0 - 0.14 * c.run) * (1.0 - c.air) * (1.0 - 2.0 * c.back);   // correndo a passada é mais longa
        c.acc += (((d - c.spd) * 9.0).clamp(-1.0, 1.0) - c.acc) * 0.25; c.spd = d;
        let step = PI / 0.6662;   // fase em que as pernas estão mais abertas (ver `model`)
        c.limb += (((c.limb + 0.9) / step).round() * step - c.limb) * 0.35 * c.air * c.run; c.age += 1.0;
        c.tilt += ((if p.ground { 0.0 } else { (-p.vel[1] * 0.2).atan() * 15.0 }) - c.tilt) * 0.8;
        let airborne = !p.ground && !p.wet && !p.flying && p.climb.is_none();
        if let Some(cl) = p.climb { c.climb += (1.0 - c.climb) * 0.6; c.ck = cl.k() } else { c.climb *= 0.5; if c.climb < 0.02 { c.climb = 0.0 } }
        // força do impacto pela velocidade da queda (usa `vy` do tick anterior); queda alta demora mais a levantar
        c.hit = if p.ground && c.air > 0.5 { c.hit.max((-c.vy * 1.4).clamp(0.4, 1.0) * if c.vy > -0.6 { 1.0 - 0.7 * c.run } else { 1.0 }) } else if c.hit < 0.05 { 0.0 } else { c.hit * 0.75 };
        c.land += (c.hit - c.land) * if c.hit > 0.9 { 1.0 } else { 0.5 };   // queda forte é imediata
        c.air += ((airborne as u8 as f32) - c.air) * 0.32;
        // nado (além do vanilla): só quando está na água sem pé no chão
        c.swim += (((p.wet && !p.ground && !p.flying) as u8 as f32) - c.swim) * 0.18;
        let run = if p.wet || p.flying { 0.0 } else { ((d - 0.23) / 0.04).clamp(0.0, 1.0) };
        c.run += (run - c.run) * 0.2; c.water += ((p.wet as u8 as f32) - c.water) * 0.25;
        let side = -dx * p.yaw.cos() - dz * p.yaw.sin();   // velocidade para a direita de quem olha
        let turn = wrap(p.yaw - c.arm_yaw.to_radians()) * (d * 4.0).min(1.0);
        c.bank += ((side * 4.5 + turn * 1.2).clamp(-1.0, 1.0) - c.bank) * 0.18;
        c.vy += (p.pos[1] - p.prev[1] - c.vy) * 0.4;
        c.fly += ((p.flying as u8 as f32) - c.fly) * 0.2;
        c.walk += d * 0.6; c.bob += ((if p.ground && c.air < 0.5 { d.min(0.1) * (1.0 + 0.45 * c.run) } else { 0.0 }) - c.bob) * 0.4;
        // yaw do corpo: segue a direção do movimento (ou da cabeça se golpeando); cabeça limitada a ±75° do corpo
        let mut f = c.body;
        if d2 > 0.0025 { let m = (-dx).atan2(dz); f = if wrap(p.yaw - m).abs() > 95f32.to_radians() { m - PI } else { m } }
        if self.swinging { f = p.yaw }
        // parado: o corpo espera a cabeça passar de 35° e então se vira dando passos
        let still = d2 <= 0.0025 && !self.swinging && p.ground && !p.wet && !p.flying && p.climb.is_none() && p.pose == 0;
        let off = wrap(p.yaw - c.body);
        if !still { self.turning = false } else if off.abs() > 35f32.to_radians() {
            if !self.turning && c.turn.abs() < 0.1 { c.tp = if off > 0.0 { 0.0 } else { PI } }   // o pé do lado do giro sai primeiro
            self.turning = true
        } else if off.abs() < 4f32.to_radians() { self.turning = false }
        if self.turning { c.body += (off * 0.3).clamp(-0.22, 0.22) }
        c.turn += ((if self.turning { off.signum() } else { 0.0 }) - c.turn) * if self.turning { 0.45 } else { 0.25 };
        if c.turn.abs() > 0.02 { c.tp += 0.55 } else { c.turn = 0.0 }
        c.body += wrap(f - c.body) * 0.3;
        let lim = 75f32.to_radians();
        let f2 = wrap(p.yaw - c.body).clamp(-lim, lim);
        c.body = p.yaw - f2;
        if f2 * f2 > lim * lim * 4.0 / 9.0 { c.body += f2 * 0.2 }   // 2500 graus² no vanilla
        if let Some(cl) = p.climb { c.body = body + wrap(cl.yaw - body) * 0.5 }
        if matches!(p.pose, 1 | 3 | 4) { c.body = body }   // sentado/deitado: olhar não gira o corpo
        c.arm_pitch += (p.pitch.to_degrees() - c.arm_pitch) * 0.5; c.arm_yaw += (p.yaw.to_degrees() - c.arm_yaw) * 0.5;
        // o item novo aparece no mesmo tick; só um leve movimento de subida (antes: descia e subia, ~0,3 s)
        if p.hotbar.held() != self.shown { self.shown = p.hotbar.held(); c.equip = 0.6 } else { c.equip = (c.equip + 0.4).min(1.0) }
    }

    /// Estado interpolado entre o tick anterior e o atual (`t` = fração do tick, 0..1).
    pub fn at(&self, t: f32) -> Snap {
        let (a, b) = (&self.prev, &self.cur);
        let mut sw = b.swing - a.swing; if sw < 0.0 { sw += 1.0 }
        Snap { zed: false, baby: 0.0, turn: lerp(a.turn, b.turn, t), tp: lerp(a.tp, b.tp, t), limb: lerp(a.limb, b.limb, t), amt: lerp(a.amt, b.amt, t), body: a.body + wrap(b.body - a.body) * t, swing: (a.swing + sw * t).min(1.0),
            equip: lerp(a.equip, b.equip, t), arm_pitch: lerp(a.arm_pitch, b.arm_pitch, t), arm_yaw: lerp(a.arm_yaw, b.arm_yaw, t),
            walk: lerp(a.walk, b.walk, t), bob: lerp(a.bob, b.bob, t), tilt: lerp(a.tilt, b.tilt, t), age: lerp(a.age, b.age, t), wave: lerp(a.wave, b.wave, t), cheer: lerp(a.cheer, b.cheer, t),
            swim: lerp(a.swim, b.swim, t), air: lerp(a.air, b.air, t), land: lerp(a.land, b.land, t), hit: b.hit, pose: b.pose, pw: lerp(a.pw, b.pw, t), run: lerp(a.run, b.run, t), water: lerp(a.water, b.water, t), bank: lerp(a.bank, b.bank, t), vy: lerp(a.vy, b.vy, t), fly: lerp(a.fly, b.fly, t), back: lerp(a.back, b.back, t), climb: lerp(a.climb, b.climb, t), ck: lerp(a.ck, b.ck, t), spd: b.spd, acc: lerp(a.acc, b.acc, t) }
    }
    pub fn swinging(&self) -> bool { self.swinging }
}
