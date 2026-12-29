//! O jogador e as montarias: selar, pôr o bote na água, subir, conduzir, garupa e descer.
use crate::{chicken::{Chicken, SADDLE_BIT}, Game};
use rc_core::BlockPos;
use rc_world::block::{BOAT_ITEM, CARROT, SADDLE, WATER, WHEAT};

impl Game {
    fn aimed_mount(&self) -> Option<usize> {
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        self.chickens.iter().enumerate().filter(|(_, c)| c.kind >= 10).filter_map(|(i, c)| c.ray(eye, dir).filter(|&t| t < 3.5).map(|t| (t, i))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    fn consume(&mut self) {
        if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
    }
    /// Botão direito. `true` = usado.
    pub(crate) fn use_mount(&mut self) -> bool {
        let held = self.player.hotbar.held();
        if let Some(i) = self.aimed_mount() {
            let c = &self.chickens[i];
            if c.kind == 10 && !c.saddled() {
                if held != SADDLE || c.baby > 0 || self.guest() { return false }
                self.chickens[i].coat |= SADDLE_BIT;
                self.consume();
                return true;
            }
            // agachado, sem ninguém montado: tira a sela
            if c.kind == 10 && self.player.sneak && !c.ridden() && !self.guest() {
                self.chickens[i].coat &= !SADDLE_BIT;
                self.player.hotbar.inv.give(SADDLE);
                self.player.hotbar.sync();
                return true;
            }
            // agachado num bote vazio: recolhe
            if c.kind == 11 && self.player.sneak && !c.ridden() && !self.guest() {
                self.chickens.remove(i);
                if self.player.hotbar.inv.give(BOAT_ITEM) { self.player.hotbar.sync() } else { self.spawn(BOAT_ITEM, self.player.pos, [0.0; 2], 10, 1) }
                return true;
            }
            if held == WHEAT || held == CARROT { return false }   // alimentar o cavalo selado
            if self.guest() { if let Some(n) = &mut self.net { n.send(&format!("MT {i}"), None) } return true }
            let id = self.my_id;
            return self.chickens[i].board(id);
        }
        if held != BOAT_ITEM || self.guest() { return false }
        // o raio comum atravessa a água: procura a primeira água (ou o chão) à frente
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let mut last = eye;
        for k in 1..=50 {
            let q: [f32; 3] = std::array::from_fn(|a| eye[a] + dir[a] * k as f32 * 0.1);
            let id = self.world.get(BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32));
            if id == WATER || self.blocks.get(id).opaque {
                let y = if id == WATER { q[1].floor() + 0.7 } else { last[1].floor() };
                let mut boat = Chicken::of(11, [q[0], y, q[2]], self.ticks as u32);
                boat.face(self.player.yaw);
                self.chickens.push(boat);
                self.consume();
                return true;
            }
            last = q;
        }
        false
    }
    /// Desce (Shift). `false` se não estava montado.
    pub(crate) fn dismount(&mut self) -> bool {
        let (id, guest) = (self.my_id, self.guest());
        let Some(c) = self.chickens.iter_mut().find(|c| c.seat_of(id).is_some()) else { return false };
        let at = c.seat(c.seat_of(id).unwrap_or(0));
        if guest { if let Some(n) = &mut self.net { n.send("MD", None) } }
        else { c.leave(id) }
        self.player.pos = [at[0], at[1] + 0.3, at[2]];
        self.player.pose = 0;
        true
    }
    /// Depois da física do jogador: manda os comandos e prende o jogador ao lugar dele.
    pub(crate) fn ride_tick(&mut self) {
        let id = self.my_id;
        let busy = self.inv_open || self.menu != 0 || self.chat.open;
        let axis = |a: usize, b: usize| if busy { 0.0 } else { self.keys[a] as i32 as f32 - self.keys[b] as i32 as f32 };
        let (fwd, side) = (axis(87, 83), axis(68, 65));
        let yaw = self.player.yaw;
        let (run, jump) = (!busy && self.keys[17], !busy && self.keys[32]);
        let guest = self.guest();
        let mut seat = None;
        for c in &mut self.chickens {
            let s = c.seat_of(id);
            c.mine = s.is_some();
            let Some(s) = s else { continue };
            // WASD relativo à câmera: W segue o olhar, A/D viram, S dá ré; parado, a montaria não gira com o olhar
            let quarter = std::f32::consts::FRAC_PI_4;
            let order = if fwd > 0.0 { (if run && c.kind == 10 { 1.5 } else { 1.0 }, yaw + side * quarter) } else if fwd < 0.0 { (-1.0, yaw - side * quarter) }
                else if side != 0.0 { (0.6, yaw + side * 2.0 * quarter) } else { (0.0, c.yaw()) };
            if s == 0 && !guest { c.input = Some(order); c.leap = jump }
            seat = Some((s, order));
        }
        let Some((s, (go, want))) = seat else { return };
        if guest && s == 0 { if let Some(n) = &mut self.net { n.send(&format!("MI {go} {want} {}", jump as u8), None) } }
        self.seat_rider();
    }
    pub(crate) fn mounted(&self) -> bool { self.chickens.iter().any(|c| c.seat_of(self.my_id).is_some()) }
    /// Prende o jogador ao assento. Chamado de novo depois que os bichos andam, para a câmera não atrasar 1 tick.
    pub(crate) fn seat_rider(&mut self) {
        let id = self.my_id;
        let Some(at) = self.chickens.iter().find_map(|c| c.seat_of(id).map(|s| c.seat(s))) else { return };
        let (pose, ride) = self.chickens.iter().find_map(|c| c.seat_of(id).map(|s| {
            let (run, phase, _) = c.stride();
            if c.kind == 10 { (5, [c.yaw(), run, phase]) }
            else if s == 0 { (6, [c.yaw(), phase.sin() * c.going(), phase]) }   // remada: mesmo seno dos remos
            else { (1, [c.yaw(), 0.0, 0.0]) }
        })).unwrap_or((1, [0.0; 3]));
        let p = &mut self.player;
        p.ride = ride;
        p.seated(pose);
        (p.pos, p.vel, p.ground, p.wet, p.flying, p.sneak) = (at, [0.0; 3], true, false, false, false);
    }
    /// Pedidos dos convidados (só o anfitrião).
    pub(crate) fn mount_msg(&mut self, from: u32, w: &[&str]) {
        match *w {
            ["MT", i] => if let Some(c) = i.parse::<usize>().ok().and_then(|i| self.chickens.get_mut(i)) { c.board(from); }
            ["MD"] => for c in &mut self.chickens { c.leave(from) }
            ["MI", go, yaw, jump] => if let (Ok(go), Ok(yaw)) = (go.parse::<f32>(), yaw.parse::<f32>()) {
                if !go.is_finite() || !yaw.is_finite() { return }
                if let Some(c) = self.chickens.iter_mut().find(|c| c.seat_of(from) == Some(0)) { c.input = Some((go.clamp(-1.0, 1.5), yaw)); c.leap = jump == "1" }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn convidado_pega_garupa_pelas_mensagens_da_rede() {
        let mut host = Game::new(&[]);
        host.chickens.clear();
        let mut h = Chicken::of(10, [0.5, 4.0, 2.5], 2);
        h.coat |= SADDLE_BIT;
        host.chickens.push(h);
        assert!(host.chickens[0].board(0));
        host.mount_msg(7, &["MT", "0"]);
        assert!(host.chickens[0].seat_of(7) == Some(1), "garupa");
        let mut guest_list = vec![];
        for l in crate::chicken::net_lines(&host.chickens) { crate::chicken::apply_net(&mut guest_list, &l.split(' ').collect::<Vec<_>>()) }
        assert!(guest_list[0].seat_of(7) == Some(1) && guest_list[0].seat_of(0) == Some(0));
        host.mount_msg(7, &["MD"]);
        assert!(host.chickens[0].seat_of(7).is_none() && host.chickens[0].seat_of(0) == Some(0));
    }
    #[test] fn cavalo_galopa_e_pula() {
        let chao = |p: [f32; 3]| (p[1] < 4.0, false);
        let mut h = Chicken::of(10, [0.5, 4.0, 0.5], 2);
        h.coat |= SADDLE_BIT;
        h.face(0.0);
        assert!(h.board(0));
        for _ in 0..30 { h.input = Some((1.5, 0.0)); h.tick(&chao) }
        assert!(h.pos[2] > 9.0, "{:?}", h.pos);
        h.leap = true;
        for _ in 0..5 { h.tick(&chao) }
        assert!(h.pos[1] > 5.5, "{:?}", h.pos);
    }
    #[test] fn monta_anda_e_desce_dentro_do_jogo() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        g.chickens.clear();
        (g.player.pos, g.player.prev, g.player.yaw, g.player.pitch) = ([0.5, 4.0, 0.5], [0.5, 4.0, 0.5], 0.0, 0.3);
        let mut h = Chicken::of(10, [0.5, 4.0, 2.5], 2);
        h.coat |= SADDLE_BIT;
        g.chickens.push(h);
        assert!(g.use_mount() && g.chickens[0].seat_of(0) == Some(0));
        g.keys[87] = true;
        for _ in 0..40 { g.tick() }
        assert!(g.chickens[0].pos[2] > 5.0 && g.player.pose == 5, "{:?}", g.chickens[0].pos);
        assert!((g.player.pos[2] - g.chickens[0].pos[2]).abs() < 1.0);
        let seat = g.chickens[0].seat(0);
        assert!((0..3).all(|i| (g.player.pos[i] - seat[i]).abs() < 1e-4) && g.anim.at(1.0).bob < 0.01, "câmera");
        (g.keys[87], g.keys[68]) = (false, true);
        for _ in 0..20 { g.tick() }
        assert!(g.chickens[0].yaw() > 1.0, "D vira {}", g.chickens[0].yaw());
        assert!(g.dismount() && !g.chickens[0].ridden() && g.player.pose == 0);
    }
}
