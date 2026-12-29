//! Cérebro dos bichos: temperamento fixo (sai da pelagem), fome, medo e confiança, e um comportamento por vez.
//! Roda só no anfitrião, antes do `tick`; nada daqui vai para o save nem para a rede.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) enum Act { #[default] Idle, Walk, Graze, Rest, Inspect, Greet, Play }

#[derive(Default)]
pub(super) struct Mind {
    pub act: Act,
    t: u32,
    goal: [f32; 2],
    /// Multiplicador do passo (0 = normal): arrasta-se, passeia ou trota.
    pub pace: f32,
    hunger: u32,
    /// Ticks em que ainda desconfia de gente (apanhou ou viu apanhar).
    fear: u32,
    trust: u32,
    /// Distância do jogador mais próximo no tick anterior.
    near: f32,
    social: u32,
    /// O `tick` achou parede ou barranco: deixa ele resolver o rumo.
    pub stuck: u32,
    /// De noite ainda está indo para perto do bando: não deita.
    pub awake: bool,
    was_night: bool,
    pal: u32,
}

/// (coragem, sociabilidade, curiosidade) de 0 a 1.
fn nature(coat: u32) -> (f32, f32, f32) {
    let h = (coat & 0xFFFF).wrapping_add(1).wrapping_mul(2654435761);
    let f = |s: u32| (h >> s & 255) as f32 / 255.0;
    (f(8), f(16), f(24))
}

#[derive(Clone, Copy)]
struct Seen { pos: [f32; 3], kind: u8, alive: bool, young: bool, love: bool, struck: bool, threat: [f32; 2], act: Act, goal: [f32; 2], pal: u32, coat: u32 }

fn species(k: u8) -> u8 { if k < 3 { 0 } else { k } }
fn flat(a: [f32; 3], b: [f32; 3]) -> f32 { (a[0] - b[0]).hypot(a[2] - b[2]) }
fn rel(from_yaw: f32, to_yaw: f32) -> f32 { (to_yaw - from_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI }

/// Decisões antes do `tick`. `players` = (posição, item na mão); `foes` = zumbis.
pub fn think(list: &mut [Chicken], players: &[([f32; 3], u16)], foes: &[[f32; 3]]) {
    let all: Vec<Seen> = list.iter().map(|c| Seen { pos: c.pos, kind: c.kind, alive: c.dead == 0, young: c.baby > 0 || c.kind == 2, love: c.love > 0, struck: c.hurt == 10, threat: c.threat,
        act: c.mind.act, goal: c.mind.goal, pal: c.mind.pal, coat: c.coat }).collect();
    let girth: Vec<f32> = list.iter().map(|c| c.girth()).collect();
    for (i, c) in list.iter_mut().enumerate() {
        if c.dead > 0 || c.kind == 11 || c.ridden() { continue }
        c.think_one(i, &all, &girth, players, foes);
    }
}

impl Chicken {
    fn chance(&mut self, p: f32) -> bool { ((self.rand() % 1000) as f32) < p * 1000.0 }
    fn start(&mut self, act: Act, t: u32, pace: f32) { (self.mind.act, self.mind.t, self.mind.pace, self.mind.pal) = (act, t, pace, 0) }
    /// Anda até `to`; `true` quando chegou.
    fn go(&mut self, to: [f32; 3], stop: f32) -> bool {
        let there = flat(self.pos, to) <= stop;
        if self.mind.stuck == 0 { self.turn = heading(self.pos, to) }
        (self.moving, self.sit, self.peck) = (!there, 0, 0);
        there
    }
    fn halt(&mut self) { self.moving = false; }
    /// Vira a cabeça para `to`, se não precisar torcer o pescoço.
    fn gaze(&mut self, to: [f32; 3]) -> bool {
        let a = rel(self.yaw, heading(self.pos, to));
        if a.abs() < 1.7 { self.look = a.clamp(-1.0, 1.0); true } else { false }
    }
    fn scare(&mut self, from: [f32; 3], ticks: u32) {
        if self.panic == 0 { (self.timer, self.voice) = (0, Some(false)) }
        (self.panic, self.threat, self.sit, self.peck) = (self.panic.max(ticks), [from[0], from[2]], 0, 0);
    }

    fn think_one(&mut self, i: usize, all: &[Seen], girth: &[f32], players: &[([f32; 3], u16)], foes: &[[f32; 3]]) {
        let at = self.pos;
        let (bold, social, curious) = nature(self.coat);
        let young = self.baby > 0 || self.kind == 2;
        let m = &mut self.mind;
        (m.fear, m.social, m.stuck, m.t) = (m.fear.saturating_sub(1), m.social.saturating_sub(1), m.stuck.saturating_sub(1), m.t.saturating_sub(1));
        m.hunger = (m.hunger + 1).min(2000);
        m.awake = false;
        if self.hurt == 10 { (m.fear, m.trust) = (2400, 0) }
        // galo canta ao amanhecer
        if m.was_night && !self.night && self.kind == 1 { self.voice = Some(false) }
        m.was_night = self.night;
        let person = players.iter().filter(|p| (p.0[1] - at[1]).abs() < 4.0).map(|p| (flat(at, p.0), p.0, p.1)).min_by(|a, b| a.0.total_cmp(&b.0));
        let closing = person.map_or(0.0, |p| self.mind.near - p.0);
        self.mind.near = person.map_or(0.0, |p| p.0);
        if self.tamed() { self.follow_owner(players); self.mind.pace = if self.mind.near > 8.0 { 2.2 } else { 1.2 }; if self.love == 0 && self.told_to_sit() { return } }

        // zumbi por perto: presa foge; cachorro valente encara e late
        let foe = foes.iter().filter(|f| (f[1] - at[1]).abs() < 3.0).map(|f| (flat(at, *f), *f)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, f)) = foe.filter(|f| f.0 < 8.0) {
            self.night = false;
            if self.kind == 8 && (self.tamed() || bold > 0.5) && self.baby == 0 {
                self.go(f, 3.0); self.gaze(f); self.mind.pace = 1.8; self.timer = 3;
                if self.rand() % 25 == 0 { self.voice = Some(false) }
            } else { self.scare(f, if d < 4.0 { 30 } else { 12 }) }
            return;
        }
        let mine = species(self.kind);
        let kin = |j: usize| j != i && species(all[j].kind) == mine && all[j].alive && (all[j].pos[1] - at[1]).abs() < 3.0;
        // alguém da espécie apanhou por perto: foge junto e guarda o susto
        if self.panic == 0 { if let Some(j) = (0..all.len()).find(|&j| kin(j) && all[j].struck && flat(at, all[j].pos) < 8.0) {
            self.mind.fear = 900;
            self.scare([all[j].threat[0], at[1], all[j].threat[1]], 50);
        } }
        if self.panic > 0 { self.start(Act::Idle, 0, 1.0); return }
        if self.tamed() && self.love == 0 { return }
        if !self.ground { return }   // no ar ou nadando: o corpo decide

        let near = |ok: &dyn Fn(usize) -> bool| (0..all.len()).filter(|&j| kin(j) && ok(j)).map(|j| (flat(at, all[j].pos), j)).min_by(|a, b| a.0.total_cmp(&b.0));
        // gente: desconfiado se afasta; arisco se assusta com quem chega correndo
        if let Some((d, p, held)) = person {
            if !likes(self.kind, held) && !self.tamed() && self.mind.trust < 200 {
                if self.mind.fear > 0 && d < 5.0 + 2.0 * (1.0 - bold) { self.scare(p, 20); return }
                if closing > 0.24 && d < 6.0 - 4.0 * bold && bold < 0.6 { self.scare(p, 16); return }
            }
        }
        if self.night {
            // antes de deitar, chega perto dos seus
            if let Some((_, j)) = near(&|_| true).filter(|m| m.0 > 2.2 + girth[i] && m.0 < 14.0) {
                if self.mind.stuck == 0 && social > 0.2 { self.go(all[j].pos, 2.0); (self.mind.awake, self.mind.pace, self.timer) = (true, 0.9, 3) }
            }
            return;
        }
        self.timer = 3;   // daqui em diante quem manda é o cérebro

        // prioridades: par, comida na mão, mãe
        let lure = person.filter(|p| likes(self.kind, p.2) && self.baby == 0 && p.0 < 10.0 && self.mind.fear < 1200);
        let mate = if self.love > 0 { near(&|j| all[j].love).filter(|m| m.0 < 8.0) } else { None };
        let mother = if young { near(&|j| !all[j].young).filter(|m| m.0 < 16.0 && m.0 > 3.0) } else { None };
        if let Some((_, j)) = mate { self.start(Act::Idle, 0, 1.2); self.go(all[j].pos, 1.2); self.gaze(all[j].pos); return }
        if let Some((d, p, _)) = lure {
            self.start(Act::Idle, 0, if d > 5.0 { 1.6 } else { 1.0 });
            if self.go(p, if self.mind.trust > 100 { 1.5 } else { 1.8 }) && !self.gaze(p) { self.turn = heading(at, p) }
            self.gaze(p);
            if d < 3.0 { self.mind.trust = (self.mind.trust + 1).min(600); self.mind.fear = self.mind.fear.saturating_sub(3) }
            return;
        }
        if let Some((d, j)) = mother { self.start(Act::Idle, 0, if d > 6.0 { 2.0 } else { 1.1 }); self.go(all[j].pos, 2.0); return }

        // miúdo sai do caminho
        if matches!(self.kind, 0..=2 | 6 | 7) {
            if let Some((d, p, _)) = person { if d < 1.6 && self.mind.trust < 200 { self.start(Act::Walk, 14, 1.9); self.mind.goal = [at[0] * 2.0 - p[0] + (at[0] - p[0]) * 2.0, at[2] * 2.0 - p[2] + (at[2] - p[2]) * 2.0]; } }
        }
        // alguém brincando de me pegar: corro
        if self.mind.act != Act::Play {
            if let Some(j) = (0..all.len()).find(|&j| j != i && all[j].alive && all[j].act == Act::Play && all[j].pal == self.coat.wrapping_add(1) && flat(at, all[j].pos) < 2.5) {
                let f = all[j].pos;
                let side = if self.rand() & 1 == 0 { 2.0 } else { -2.0 };
                self.start(Act::Walk, 25, 2.2);
                self.mind.goal = [at[0] + (at[0] - f[0]) * 2.0 + (at[2] - f[2]) * side, at[2] + (at[2] - f[2]) * 2.0 - (at[0] - f[0]) * side];
                self.voice = Some(false);
            }
        }

        if self.mind.t == 0 { self.choose(i, all, person, closing, (bold, social, curious)) }
        match self.mind.act {
            Act::Walk => {
                let to = [self.mind.goal[0], at[1], self.mind.goal[1]];
                if self.go(to, 0.8) { self.mind.t = 0 }
            }
            Act::Graze => {
                // um bocado, um passo, outro bocado
                if self.peck > 0 { self.halt() }
                else if self.mind.t % 60 > 40 { self.moving = true; self.mind.pace = 0.5 }
                else { self.halt(); if self.mind.t % 60 > 36 { self.peck = 36; self.look = 0.0; self.mind.hunger = self.mind.hunger.saturating_sub(250) } }
            }
            Act::Rest => self.halt(),
            Act::Inspect => match person {
                Some((d, p, _)) if closing < 0.15 && d < 12.0 => {
                    if self.go(p, 2.6 + (1.0 - bold) * 1.5) { if !self.gaze(p) { self.turn = heading(at, p) } if self.peck == 0 && self.mind.t % 70 == 20 { self.peck = 36 } }
                    else { self.gaze(p); if self.mind.t % 50 < 14 { self.halt() } }   // hesita
                }
                _ => self.mind.t = 0,
            },
            Act::Greet => {
                self.halt();
                let pal = self.mind.pal;
                if let Some(s) = all.iter().find(|s| s.alive && s.coat.wrapping_add(1) == pal) {
                    if rel(self.yaw, heading(at, s.pos)).abs() > 0.5 { self.turn = heading(at, s.pos) }
                    self.gaze(s.pos);
                }
            }
            Act::Play => {
                let pal = self.mind.pal;
                match all.iter().find(|s| s.alive && s.coat.wrapping_add(1) == pal && flat(at, s.pos) < 14.0) {
                    Some(s) => { let close = self.go(s.pos, 1.0); if close { self.vy = 0.34; self.ground = false; self.mind.t = 0; self.mind.social = 200 } }
                    None if pal != 0 => self.mind.t = 0,
                    None => {   // sozinho: corre em círculos e dá pinotes
                        self.moving = true;
                        if self.mind.stuck == 0 { self.turn = self.yaw + 0.22 }
                        if self.mind.t % 22 == 0 { self.vy = 0.3; self.ground = false }
                    }
                }
            }
            Act::Idle => {
                self.halt();
                // olha em volta aos poucos; quem está perto chama a atenção
                let watched = person.filter(|p| p.0 < 7.0).is_some_and(|p| self.gaze(p.1));
                if !watched && self.mind.t % 25 == 0 { self.look = if self.chance(0.4) { 0.0 } else { (self.rand() % 200) as f32 / 100.0 - 1.0 } }
            }
        }
        // passando perto de alguém, olha sem parar
        if self.moving { if let Some((d, p, _)) = person { if d < 5.0 { self.gaze(p); } } else { self.look = 0.0 } }
        // desvia de quem está à frente
        if self.moving && self.mind.act != Act::Play {
            let fwd = [-self.turn.sin(), self.turn.cos()];
            let ahead = (0..all.len()).any(|j| { let d = [all[j].pos[0] - at[0], all[j].pos[2] - at[2]]; let along = d[0] * fwd[0] + d[1] * fwd[1];
                j != i && all[j].alive && along > 0.0 && along < girth[i] + girth[j] + 0.5 && (d[0] * fwd[1] - d[1] * fwd[0]).abs() < girth[i] + girth[j] && (all[j].pos[1] - at[1]).abs() < 1.0 });
            if ahead { self.turn += if self.coat & 2 == 0 { 0.7 } else { -0.7 } }
        }
    }

    /// Escolhe o que fazer agora, pelo temperamento, pela fome e pelo que o bando está fazendo.
    fn choose(&mut self, i: usize, all: &[Seen], person: Option<(f32, [f32; 3], u16)>, closing: f32, (bold, social, curious): (f32, f32, f32)) {
        let at = self.pos;
        let young = self.baby > 0 || self.kind == 2;
        let kin: Vec<Seen> = (0..all.len()).filter(|&j| j != i && all[j].alive && species(all[j].kind) == species(self.kind) && flat(at, all[j].pos) < 20.0 && (all[j].pos[1] - at[1]).abs() < 3.0).map(|j| all[j]).collect();
        let nearest = kin.iter().copied().min_by(|a, b| flat(at, a.pos).total_cmp(&flat(at, b.pos)));
        let grazer = !matches!(self.kind, 8 | 9);
        // bando: se afastou demais, volta
        if let Some(k) = nearest.filter(|k| flat(at, k.pos) > 9.0 - social * 4.0) {
            if self.chance(0.4 + social * 0.5) { self.start(Act::Walk, 200, 1.1); self.mind.goal = [k.pos[0], k.pos[2]]; return }
        }
        // brincadeira: filhotes, cães e gatos (o gato espreita aves; o cão corre atrás do gato)
        if self.mind.social == 0 && (young || matches!(self.kind, 8 | 9)) && self.chance(if young { 0.2 } else { 0.1 + curious * 0.15 }) {
            let toy = all.iter().enumerate().find(|(j, s)| *j != i && s.alive && flat(at, s.pos) < 9.0 && match self.kind { 8 => matches!(s.kind, 8 | 9), 9 => matches!(s.kind, 2 | 6 | 9), _ => s.young });
            self.start(Act::Play, 70, if self.kind == 9 { 2.4 } else { 2.0 });
            self.mind.pal = toy.map_or(0, |(_, s)| s.coat.wrapping_add(1));
            self.mind.social = 300;
            return;
        }
        // curiosidade: vai ver quem está parado
        if let Some((d, ..)) = person {
            if d > 3.0 && d < 9.0 && closing.abs() < 0.05 && self.mind.fear == 0 && bold > 0.3 && self.mind.social == 0 && self.chance(curious * 0.25) {
                self.start(Act::Inspect, 160, 0.8); self.mind.social = 500; return;
            }
        }
        // cumprimento entre vizinhos
        if let Some(k) = nearest.filter(|k| flat(at, k.pos) < 3.5) {
            if self.mind.social == 0 && self.chance(social * 0.2) {
                self.start(Act::Greet, 45, 1.0); self.mind.pal = k.coat.wrapping_add(1); self.mind.social = 400; self.voice = Some(false); return;
            }
        }
        // o que um faz, os outros imitam
        if let Some(k) = kin.iter().find(|k| k.act == Act::Walk && flat(at, k.pos) < 10.0) {
            if self.chance(social * 0.45) {
                let off = |s: &mut Self| (s.rand() % 400) as f32 / 100.0 - 2.0;
                let (dx, dz) = (off(self), off(self));
                self.start(Act::Walk, 160, 0.8); self.mind.goal = [k.goal[0] + dx, k.goal[1] + dz]; return;
            }
        }
        let eating = kin.iter().any(|k| k.act == Act::Graze && flat(at, k.pos) < 8.0);
        let hungry = self.mind.hunger as f32 / 2000.0 + if eating { 0.3 } else { 0.0 };
        if grazer && self.chance(hungry * 0.6) { let t = 120 + self.rand() % 200; self.start(Act::Graze, t, 0.5); return }
        let r = self.rand() % 100;
        if r < 36 {
            // passeio até um ponto, cada vez num passo
            let a = (self.rand() % 628) as f32 / 100.0;
            // curva suave: na maioria das vezes segue mais ou menos para onde já olha
            let a = if self.chance(0.7) { self.yaw + (a - 3.14) * 0.35 } else { a };
            let far = 2.0 + (self.rand() % 50) as f32 / 10.0;
            let pace = 0.65 + (self.rand() % 60) as f32 / 100.0;
            self.start(Act::Walk, 140, pace);
            self.mind.goal = [at[0] - a.sin() * far, at[2] + a.cos() * far];
        } else if r < 46 && !young {
            let t = 160 + self.rand() % 300;
            self.start(Act::Rest, t, 1.0); (self.sit, self.look, self.moving) = (t, 0.0, false);
        } else {
            let t = 30 + self.rand() % 90;
            self.start(Act::Idle, t, 1.0);
            if matches!(self.kind, 8 | 9) && self.chance(0.3) { self.peck = 36 }
        }
        if self.rand() % if self.kind >= 3 && self.kind != 7 { 30 } else { 12 } == 0 { self.voice = Some(false) }
    }
}
