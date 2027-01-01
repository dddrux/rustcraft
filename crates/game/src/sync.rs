//! Estado de animação dos jogadores na rede e reprodução suave (buffer de ~2 ticks).
use crate::{anim::Anim, player::{Climb, Player}, Game};
use std::collections::VecDeque;

/// Atraso de reprodução em ticks: absorve a variação da rede sem travar.
const DELAY: f32 = 2.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct State {
    t: u32, pos: [f32; 3], yaw: f32, pitch: f32, sneak: bool, flags: u8, pose: u8, eat: u8, eat_id: u16, press: u8,
    gesture: u8, ride: [f32; 3], climb: [f32; 3], swings: u8, combo: u8, pub(crate) cell: f32, pub(crate) cpose: u8,
}
const GROUND: u8 = 1; const WET: u8 = 2; const FLY: u8 = 4; const DIVE: u8 = 8; const SELFIE: u8 = 16; const DEAD: u8 = 32;
impl State {
    pub(crate) fn selfie(&self) -> bool { self.flags & SELFIE != 0 }
    /// Campos depois de `P id x y z yaw item pitch sneak`.
    pub(crate) fn parse(pos: [f32; 3], yaw: f32, pitch: f32, sneak: bool, w: &[&str]) -> Option<Self> {
        if w.len() != 17 { return None }
        let f = |i: usize| w[i].parse::<f32>().ok().filter(|v| v.is_finite());
        let n = |i: usize| w[i].parse::<u32>().ok();
        Some(Self { t: n(0)?, pos, yaw, pitch, sneak, flags: n(1)? as u8, pose: n(2)?.min(6) as u8, eat: n(3)? as u8, eat_id: n(4)? as u16, press: n(5)?.min(8) as u8,
            gesture: n(6)? as u8, ride: [f(7)?, f(8)?, f(9)?], climb: [f(10)?, f(11)?.clamp(0.0, 255.0), f(12)?], swings: n(13)? as u8, combo: n(14)?.min(3) as u8, cell: f(15)?.clamp(0.0, 1.0), cpose: n(16)? as u8 })
    }
}

#[derive(Default)]
pub(crate) struct Track { q: VecDeque<State>, clk: f32, swings: Option<u8>, /// ticks caído (morto)
    pub(crate) dead: u8, pub(crate) now: State }
impl Track {
    pub(crate) fn push(&mut self, s: State) {
        if let Some(last) = self.q.back() {
            if s.t.abs_diff(last.t) > 100 { self.q.clear() } else if s.t < last.t { return } else if s.t == last.t { self.q.pop_back(); }
        }
        if self.q.is_empty() { self.clk = s.t as f32 }
        self.q.push_back(s);
        if self.q.len() > 40 { self.q.pop_front(); }
    }
    /// Avança 1 tick e devolve o estado interpolado.
    fn step(&mut self) -> Option<State> {
        let newest = self.q.back()?.t as f32;
        let want = newest - DELAY;
        self.clk += 1.0;
        if (want - self.clk).abs() > 10.0 { self.clk = want } else { self.clk += (want - self.clk) * 0.1 }
        self.clk = self.clk.min(newest);
        while self.q.len() > 1 && self.q[1].t as f32 <= self.clk { self.q.pop_front(); }
        let a = self.q[0];
        let Some(&b) = self.q.get(1) else { return Some(a) };
        let k = ((self.clk - a.t as f32) / (b.t - a.t).max(1) as f32).clamp(0.0, 1.0);
        let mut s = a;
        if (0..3).all(|i| (b.pos[i] - a.pos[i]).abs() < 8.0) {
            s.pos = std::array::from_fn(|i| a.pos[i] + (b.pos[i] - a.pos[i]) * k);
        } else if k >= 0.5 { s = b }   // teleporte
        s.yaw = a.yaw + crate::anim::wrap(b.yaw - a.yaw) * k;
        s.pitch = a.pitch + (b.pitch - a.pitch) * k;
        Some(s)
    }
    /// Aplica no boneco e anima 1 tick.
    pub(crate) fn drive(&mut self, p: &mut Player, a: &mut Anim, seated: bool) {
        let Some(s) = self.step() else { return };
        self.now = s;
        p.prev = p.pos; p.pos = s.pos; p.yaw = s.yaw; p.pitch = s.pitch;
        p.set_sneak(s.sneak);
        p.pose = if s.pose == 0 && seated { 1 } else { s.pose };
        (p.ground, p.wet, p.flying, p.dive) = (s.flags & GROUND != 0, s.flags & WET != 0, s.flags & FLY != 0, s.flags & DIVE != 0);
        p.ride = s.ride;
        p.climb = (s.climb[1] > 0.0).then(|| Climb { from: s.pos, to: s.pos, t: s.climb[0] as u8, dur: s.climb[1] as u8, yaw: s.climb[2], hang: false });
        p.vel[1] = p.pos[1] - p.prev[1];
        if self.swings.replace(s.swings).is_some_and(|n| n != s.swings) { a.remote_swing(s.combo) }
        (a.eat_t, a.eat_id, a.press_t) = (s.eat, s.eat_id, s.press);
        a.tick(p, false);
        for (v, id) in [(&mut a.cur.wave, 5), (&mut a.cur.cheer, 6)] { *v += ((s.gesture == id) as u8 as f32 - *v) * 0.4 }
        self.dead = if s.flags & DEAD != 0 { self.dead.saturating_add(1) } else { 0 };
    }
}

impl Game {
    /// A linha `P` do próprio jogador, com tudo o que o boneco precisa para se animar.
    pub(crate) fn pose_line(&self) -> String {
        let (p, a, dead) = (&self.player, &self.anim, self.menu == crate::menu::DEAD);
        let flags = p.ground as u8 * GROUND | p.wet as u8 * WET | p.flying as u8 * FLY | p.dive as u8 * DIVE | (self.phone.on && self.phone.selfie) as u8 * SELFIE | dead as u8 * DEAD;
        let c = p.climb.map_or([0.0; 3], |c| [c.t as f32, c.dur as f32, c.yaw]);
        let g = if self.gesture.1 > 0 { self.gesture.0 } else { 0 };
        format!("P 0 {} {} {} {} {} {} {} {} {flags} {} {} {} {} {g} {} {} {} {} {} {} {} {} {} {}",
            p.pos[0], p.pos[1], p.pos[2], p.yaw, p.hotbar.held(), p.pitch, p.sneak as u8,
            self.ticks as u32, p.pose, a.eat_t, a.eat_id, a.press_t, p.ride[0], p.ride[1], p.ride[2], c[0], c[1], c[2], a.swings, a.combo(), self.phone.at(1.0), self.phone.pose as u8)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// A linha `P` de um jogo anima o boneco no outro: golpe, agachar, comer, aceno; e o boneco dobra o mato.
    #[test] fn animacoes_atravessam_a_rede() {
        let mut a = Game::new(&[]);
        let mut t = Track::default();
        let (mut p, mut an) = { let p = Player::default(); let an = Anim::new(&p); (p, an) };
        let mut golpe = 0.0f32;
        for i in 0..12 {
            a.ticks = 100 + i;
            a.player.pos = [i as f32 * 0.2, 70.0, 0.5];
            a.player.set_sneak(true);
            a.anim.eat_t = 3; a.gesture = (5, 9);
            if i == 6 { a.anim.punch() }
            let line = a.pose_line();
            let w: Vec<&str> = line.split(' ').collect();
            let s = State::parse(a.player.pos, 0.0, 0.0, true, &w[9..]).expect("linha P");
            t.push(s);
            t.drive(&mut p, &mut an, false);
            golpe = golpe.max(an.cur.swing);
        }
        for _ in 0..3 { t.drive(&mut p, &mut an, false) }
        assert!((p.pos[0] - 2.2).abs() < 0.3 && p.sneak && an.eat_t == 3 && an.cur.wave > 0.5);
        assert!(golpe > 0.3, "golpe {golpe}");
        // outro jogador sobre o trigo
        let q = rc_core::BlockPos::new(1, 70, 1);
        a.world.insert_chunk(q.chunk(), Default::default());
        a.world.set(q, rc_world::block::CROP_RIPE);
        a.zombies.clear(); a.player.pos = [9.0, 70.0, 9.0];
        p.pos = [1.4, 70.0, 1.5];
        a.peers.insert(1, (p, an));
        for _ in 0..5 { a.tick_bend() }
        assert!(a.fx.stalks.iter().any(|s| s.p == q && s.k > 0.5));
    }
}
