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
    pub guard: f32,   // 0..1: em guarda de combate (logo depois de golpear)
    pub combo: u8,    // golpe de espada em curso (1..3); 0 = nenhum
    pub walk: f32,    // distância andada (fase do balanço da mão)
    pub bob: f32,     // amplitude do balanço
    pub tilt: f32,    // inclinação da câmera ao pular/cair (cameraPitch do vanilla, graus)
    pub age: f32,
    /// Celular na mão: 0..1 quanto já saiu; câmera frontal, pose e rosto (preenchidos no desenho).
    pub cell: f32, pub selfie: bool, pub cpose: u8,
    pub wave: f32,    // 0..1: braço direito erguido acenando
    pub swim: f32,    // 0..1: dentro d'água
    pub cheer: f32,   // 0..1: os dois braços para o alto (comemorando)
    pub air: f32,     // 0..1: no ar (pulo/queda)
    pub eat: f32,     // 0..1: comida levada à boca
    pub press: f32,   // 1..0: botão do controle remoto sendo apertado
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
    pub fy: [f32; 2], // yaw de cada pé no mundo (0 direito, 1 esquerdo): parado, ficam plantados
    pub fl: [f32; 2], // 0..1: quanto cada pé está no ar dando um passo
    pub up: f32,      // fase de subir um degrau/bloco (1 = parado)
    pub down: f32,    // fase de descer (1 = parado)
    pub lead: f32,    // ±1: perna que vai na frente ao subir/descer
    pub oy: f32,      // atraso vertical do desenho: o corpo sobe o degrau deslizando, sem teleporte
    pub spd: f32,     // velocidade horizontal do tick (blocos)
    pub acc: f32,     // -1..1: arrancando (+) ou freando (-)
}

pub struct Anim { pub prev: Snap, pub cur: Snap, swing_t: i32, swinging: bool, turning: bool, body_v: f32, stepping: Option<(usize, f32, f32)>, y0: Option<f32>, was_ground: bool, /// Id do item que a mão está mostrando (troca na hora).
    pub shown: u16, /// Ticks comendo (0 = não está) e o item que começou a ser comido.
    pub eat_t: u8, pub eat_id: u16, combo: u8, last: u8, idle: u8, pub press_t: u8, /// golpes já começados (vai pela rede)
    pub swings: u8 }

impl Anim {
    pub fn new(p: &Player) -> Self {
        let s = Snap { body: p.yaw, equip: 1.0, fy: [p.yaw; 2], up: 1.0, down: 1.0, lead: 1.0, arm_pitch: p.pitch.to_degrees(), arm_yaw: p.yaw.to_degrees(), ..Default::default() };
        Self { prev: s, cur: s, swing_t: 0, swinging: false, turning: false, body_v: 0.0, stepping: None, y0: None, was_ground: p.ground, shown: p.hotbar.held(), eat_t: 0, eat_id: 0, combo: 0, last: 0, idle: 0, press_t: 0, swings: 0 }
    }
    /// Começa um golpe (clique esquerdo, quebrar ou colocar bloco); ignorado se o golpe atual ainda está na 1ª metade.
    /// Próximo golpe do combo (volta ao 1º depois de uma pausa).
    pub fn next_combo(&self) -> u8 { if self.idle > 14 { 1 } else { self.last % 3 + 1 } }
    /// Golpe de espada; só encadeia quando o anterior já passou do corte.
    pub fn slash(&mut self) {
        if self.swinging && self.combo > 0 && self.swing_t < 7 { return }
        self.combo = self.next_combo(); self.last = self.combo; self.idle = 0;
        self.swing_t = -1; self.swinging = true; self.swings = self.swings.wrapping_add(1);
    }
    /// Golpe vindo da rede: recomeça sempre, com o mesmo passo do combo.
    pub fn remote_swing(&mut self, combo: u8) { self.combo = combo; self.last = combo; if combo > 0 { self.idle = 0 } self.swing_t = -1; self.swinging = true }
    pub fn combo(&self) -> u8 { self.combo }
    pub fn punch(&mut self) { if self.swinging && self.combo > 0 { return } if !self.swinging || self.swing_t >= 3 || self.swing_t < 0 { self.swing_t = -1; self.swinging = true; self.swings = self.swings.wrapping_add(1) } }

    /// 1 tick; chamar depois do movimento do jogador (usa `pos - prev` como velocidade).
    pub fn tick(&mut self, p: &Player, hitting: bool) {
        if hitting { self.punch() }
        self.prev = self.cur;
        let len = if self.combo > 0 { if self.combo == 3 { 13 } else { 10 } } else { 6 };
        if self.swinging { self.swing_t += 1; if self.swing_t >= len { self.swing_t = 0; self.swinging = false; self.combo = 0 } } else { self.swing_t = 0; self.idle = self.idle.saturating_add(1) }
        let c = &mut self.cur;
        let (dx, dz) = (p.pos[0] - p.prev[0], p.pos[2] - p.prev[2]);
        let (d2, d) = (dx * dx + dz * dz, (dx * dx + dz * dz).sqrt());
        if p.pose != 0 && p.pose == c.pose { c.pw += (1.0 - c.pw) * 0.22 } else { c.pw *= 0.65; if c.pw < 0.05 { c.pose = p.pose; c.pw = 0.0 } }
        let body = c.body;
        c.swing = self.swing_t.max(0) as f32 / len as f32;
        c.combo = self.combo;
        c.guard += (((self.last > 0 && self.idle < 50) as u8 as f32) - c.guard) * 0.25;
        c.press = self.press_t as f32 / 8.0;
        self.press_t = self.press_t.saturating_sub(1);
        c.eat += ((self.eat_t > 0) as u8 as f32 - c.eat) * 0.4;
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
        c.walk += d * 0.6; c.bob += ((if p.ground && !matches!(p.pose, 1 | 5 | 6) && c.air < 0.5 { d.min(0.1) * (1.0 + 0.45 * c.run) } else { 0.0 }) - c.bob) * 0.4;
        // yaw do corpo (tronco/quadril): mola com peso, acelera e freia; a cabeça vai na frente, até 75°
        let moving = d2 > 0.0025;
        // parado: o corpo espera a cabeça passar de 35° e então vira; os pés ficam no chão e reposicionam um por vez
        let still = !moving && p.ground && !p.wet && !p.flying && p.climb.is_none() && p.pose == 0;
        let off = wrap(p.yaw - c.body);
        if !still { self.turning = false } else if off.abs() > 35f32.to_radians() { self.turning = true } else if off.abs() < 4f32.to_radians() { self.turning = false }
        let mut target = c.body;
        if moving {   // histerese no "de costas": andando de lado o corpo não fica trocando de direção
            let m = (-dx).atan2(dz);
            target = if wrap(p.yaw - m).abs() > (if c.back > 0.5 { 82f32 } else { 100.0 }).to_radians() { m - PI } else { m };
        }
        if self.swinging || self.turning { target = p.yaw }
        self.body_v = ((self.body_v + wrap(target - c.body) * if moving || self.swinging { 0.34 } else { 0.24 }) * 0.52).clamp(-0.5, 0.5);
        c.body += self.body_v;
        let lim = 75f32.to_radians();
        let f2 = wrap(p.yaw - c.body);
        if f2.abs() > lim { c.body = p.yaw - lim.copysign(f2) }
        if let Some(cl) = p.climb { c.body = body + wrap(cl.yaw - body) * 0.5; self.body_v = 0.0 }
        if matches!(p.pose, 1 | 3 | 4) { c.body = body; self.body_v = 0.0 }
        if matches!(p.pose, 5 | 6) { c.body = body + wrap(if p.ride != [0.0; 3] { p.ride[0] } else { p.yaw } - body); self.body_v = 0.0 }   // sentado/deitado: olhar não gira o corpo
        c.arm_pitch += (p.pitch.to_degrees() - c.arm_pitch) * 0.5; // pelo caminho mais curto: o yaw dos NPCs salta de +180° para -180° e o corpo tombava de lado
        c.arm_yaw += wrap(p.yaw - c.arm_yaw.to_radians()).to_degrees() * 0.5;
        // o item novo aparece no mesmo tick; só um leve movimento de subida (antes: descia e subia, ~0,3 s)
        if p.hotbar.held() != self.shown { c.equip = (c.equip - 0.34).max(0.0); if c.equip <= 0.0 { self.shown = p.hotbar.held() } }
        else { c.equip = (c.equip + 0.25).min(1.0) }
        self.feet(still);
        self.levels(p);
    }

    /// Pés: andando acompanham o quadril; parado ficam plantados e dão um passo de cada vez (como no GTA V).
    fn feet(&mut self, still: bool) {
        let c = &mut self.cur;
        if !still {
            self.stepping = None;
            for i in 0..2 { c.fy[i] += wrap(c.body - c.fy[i]) * 0.5; c.fl[i] = if c.fl[i] < 0.02 { 0.0 } else { c.fl[i] * 0.5 } }
            return;
        }
        if let Some((i, from, k)) = self.stepping {
            let k = (k + 0.2).min(1.0);
            let e = k * k * (3.0 - 2.0 * k);
            // o passo antecipa um pouco o giro que ainda está acontecendo
            c.fy[i] = from + wrap(c.body + (self.body_v * 3.0).clamp(-0.3, 0.3) - from) * e;
            c.fl[i] = if k >= 1.0 { 0.0 } else { (k * PI).sin() };
            self.stepping = if k >= 1.0 { None } else { Some((i, from, k)) };
        } else {
            let e = [wrap(c.body - c.fy[0]), wrap(c.body - c.fy[1])];
            // empate: sai primeiro o pé do lado do giro
            let i = if (e[0].abs() - e[1].abs()).abs() < 0.05 { (e[0] < 0.0) as usize } else { (e[1].abs() > e[0].abs()) as usize };
            let settle = !self.turning && self.body_v.abs() < 0.02;   // parou de girar: ajeita os pés
            if e[i].abs() > (if settle { 7f32 } else { 28.0 }).to_radians() { self.stepping = Some((i, c.fy[i], 0.0)) }
        }
        let max = 70f32.to_radians();   // giro muito rápido: a perna não torce além disso
        for i in 0..2 { let e = wrap(c.body - c.fy[i]); if e.abs() > max { c.fy[i] = c.body - max.copysign(e) } }
    }

    /// Subir e descer: degrau (no chão) ou bloco (pulo/queda que termina em outra altura).
    fn levels(&mut self, p: &Player) {
        let c = &mut self.cur;
        let dy = p.pos[1] - p.prev[1];
        c.up = (c.up + 0.15).min(1.0); c.down = (c.down + 0.15).min(1.0);
        c.oy = if c.oy.abs() < 0.01 { 0.0 } else { c.oy * 0.6 };
        let air = !p.ground && !p.wet && !p.flying && p.climb.is_none();
        let mut change = 0.0;
        if air { if self.y0.is_none() { self.y0 = Some(p.prev[1]) } }
        else if let Some(y0) = self.y0.take() { if p.ground && p.climb.is_none() { change = p.pos[1] - y0 } }
        else if p.ground && self.was_ground && dy.abs() > 0.1 && dy.abs() < 1.1 { change = dy; c.oy = (c.oy - dy).clamp(-1.0, 1.0) }
        if change.abs() > 0.4 || (change.abs() > 0.1 && c.oy != 0.0) {
            c.lead = -c.lead;
            if change > 0.0 { c.up = 0.0 } else { c.down = 0.0 }
        }
        self.was_ground = p.ground;
    }

    /// Estado interpolado entre o tick anterior e o atual (`t` = fração do tick, 0..1).
    pub fn at(&self, t: f32) -> Snap {
        let (a, b) = (&self.prev, &self.cur);
        let mut sw = b.swing - a.swing; if sw < 0.0 { sw += 1.0 }
        let phase = |a: f32, b: f32| if b < a { b } else { lerp(a, b, t) };   // recomeçou: não volta para trás
        Snap { cell: 0.0, selfie: false, cpose: 0, zed: false, baby: 0.0, fy: std::array::from_fn(|i| a.fy[i] + wrap(b.fy[i] - a.fy[i]) * t), fl: std::array::from_fn(|i| lerp(a.fl[i], b.fl[i], t)), up: phase(a.up, b.up), down: phase(a.down, b.down), lead: b.lead, oy: lerp(a.oy, b.oy, t), limb: lerp(a.limb, b.limb, t), amt: lerp(a.amt, b.amt, t), body: a.body + wrap(b.body - a.body) * t, swing: (a.swing + sw * t).min(1.0),
            equip: lerp(a.equip, b.equip, t), arm_pitch: lerp(a.arm_pitch, b.arm_pitch, t), arm_yaw: lerp(a.arm_yaw, b.arm_yaw, t),
            walk: lerp(a.walk, b.walk, t), guard: lerp(a.guard, b.guard, t), combo: b.combo, bob: lerp(a.bob, b.bob, t), tilt: lerp(a.tilt, b.tilt, t), age: lerp(a.age, b.age, t), wave: lerp(a.wave, b.wave, t), cheer: lerp(a.cheer, b.cheer, t),
            swim: lerp(a.swim, b.swim, t), air: lerp(a.air, b.air, t), land: lerp(a.land, b.land, t), eat: lerp(a.eat, b.eat, t), press: if b.press > a.press { b.press } else { lerp(a.press, b.press, t) }, hit: b.hit, pose: b.pose, pw: lerp(a.pw, b.pw, t), run: lerp(a.run, b.run, t), water: lerp(a.water, b.water, t), bank: lerp(a.bank, b.bank, t), vy: lerp(a.vy, b.vy, t), fly: lerp(a.fly, b.fly, t), back: lerp(a.back, b.back, t), climb: lerp(a.climb, b.climb, t), ck: lerp(a.ck, b.ck, t), spd: b.spd, acc: lerp(a.acc, b.acc, t) }
    }
    pub fn swinging(&self) -> bool { self.swinging }
}
