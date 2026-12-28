//! PvP em rede: quem ataca pede, o anfitrião confere alcance e intervalo, quem apanha aplica.
use crate::{chicken, inv::{Stack, ARMOR}, net::Net, Game};
use rc_world::block::{is_armor, is_sword, ITEM0};
use std::collections::HashMap;

const COOLDOWN: u8 = 9;   // ticks entre golpes (igual à animação da espada)

#[derive(Default)]
pub(crate) struct State { cd: u8, pub hurt: HashMap<u32, u8>, last: HashMap<u32, u64> }

impl Game {
    /// Golpe no jogador que está na mira. true = havia um (não quebra o bloco atrás).
    pub(crate) fn hit_player(&mut self) -> bool {
        if self.net.is_none() { return false }
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let wall = p.target(&self.world).and_then(|h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)) }).unwrap_or(f32::MAX);
        let near = self.others.iter().filter_map(|(&id, o)| {
            let q = o.0;
            chicken::ray_box(eye, dir, [q[0] - 0.4, q[1], q[2] - 0.4], [q[0] + 0.4, q[1] + 1.85, q[2] + 0.4]).filter(|&t| t < wall.min(3.5)).map(|t| (t, id, q))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id, q)) = near else { return false };
        if self.pvp.cd > 0 { return true }
        self.pvp.cd = COOLDOWN;
        let held = p.hotbar.held();
        let mut damage: i32 = if is_sword(held) { [4, 5, 6, 4, 7][((rc_world::block::base_tool(held) - ITEM0) / 5) as usize] + 3 * rc_world::block::is_enchanted(held) as i32 } else { 1 };
        let crit = !p.ground && !p.wet && !p.flying && p.vel[1] < -0.1;
        if crit { damage += damage / 2 }
        // 3º golpe do combo (de cima): mais forte e empurra mais (o contador só avança depois deste clique)
        let heavy = is_sword(held) && self.anim.next_combo() == 3;
        let cost = if is_sword(held) { 1 } else { 2 };
        if heavy { damage += 2 }
        let n = dir[0].hypot(dir[2]).max(0.001);
        let k = if heavy || p.sprint { 0.75 } else { 0.45 };
        let line = format!("PV {id} {damage} {} {}", dir[0] / n * k, dir[2] / n * k);
        if let Some(net) = &mut self.net { if net.is_host() { net.send_to(id, &line) } else { net.send(&line, None) } }
        self.sparks([q[0] - dir[0] * 0.4, q[1] + 1.1, q[2] - dir[2] * 0.4], crit || heavy);
        self.player.wear_held(cost);
        true
    }

    /// Avisa os outros que o braço se mexeu.
    pub(crate) fn send_swing(&mut self) { if let Some(n) = &mut self.net { n.send("SW 0", None) } }

    pub(crate) fn pvp_msg(&mut self, net: &mut Net, from: u32, w: &[&str]) {
        match w[..] {
            ["SW", id] => if let Ok(id) = id.parse::<u32>() {
                let id = if net.is_host() { from } else { id };
                let sword = self.others.get(&id).is_some_and(|o| is_sword(o.2));
                if let Some((_, a)) = self.peers.get_mut(&id) { if sword { a.slash() } else { a.punch() } }
                if net.is_host() { net.send(&format!("SW {id}"), Some(from)) }
            },
            ["HT", id] => if let Ok(id) = id.parse::<u32>() {
                let id = if net.is_host() { from } else { id };
                self.pvp.hurt.insert(id, 8);
                if net.is_host() { net.send(&format!("HT {id}"), Some(from)) }
            },
            ["AR", id, a, b, c, d] => if let Ok(id) = id.parse::<u32>() {
                let id = if net.is_host() { from } else { id };
                if let Some((p, _)) = self.peers.get_mut(&id) {
                    for (k, v) in [a, b, c, d].iter().enumerate() {
                        let v = v.parse::<u16>().unwrap_or(0);
                        p.hotbar.inv.s[ARMOR + k] = if is_armor(v) { Stack { id: v, n: 1, wear: 0 } } else { Stack::default() };
                    }
                }
                if net.is_host() { net.send(&format!("AR {id} {a} {b} {c} {d}"), Some(from)) }
            },
            ["PV", target, damage, x, z] => if let (Ok(target), Ok(damage), Ok(x), Ok(z)) = (target.parse::<u32>(), damage.parse::<i32>(), x.parse::<f32>(), z.parse::<f32>()) {
                if !x.is_finite() || !z.is_finite() { return }
                let damage = damage.clamp(1, 14);
                if net.is_host() {
                    // o anfitrião é o juiz: intervalo entre golpes e distância entre os dois
                    let now = self.ticks as u64;
                    if self.pvp.last.get(&from).is_some_and(|&t| now.saturating_sub(t) < COOLDOWN as u64 - 2) { return }
                    let Some(a) = self.others.get(&from).map(|o| o.0) else { return };
                    let b = if target == 0 { self.player.pos } else if let Some(o) = self.others.get(&target) { o.0 } else { return };
                    if (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>() > 36.0 { return }
                    self.pvp.last.insert(from, now);
                    if target != 0 { net.send_to(target, &format!("PV {target} {damage} {x} {z}")); return }
                }
                self.take_hit(net, damage, [x.clamp(-1.0, 1.0), z.clamp(-1.0, 1.0)]);
            },
            _ => {}
        }
    }

    fn take_hit(&mut self, net: &mut Net, damage: i32, push: [f32; 2]) {
        if self.player.creative || self.player.vit.health <= 0 { return }
        self.player.damage(damage);
        self.player.vel[0] += push[0]; self.player.vel[2] += push[1];
        self.player.vel[1] = 0.32;
        net.send("HT 0", None);
        if self.player.vit.health <= 0 {
            let msg = "Um jogador foi derrotado em combate";
            net.send(&format!("C {msg}"), None);
            self.chat_remote(msg);
        }
    }

    pub(crate) fn tick_pvp(&mut self) {
        self.pvp.cd = self.pvp.cd.saturating_sub(1);
        // avisa o que está vestido (1x por segundo: quem entra depois também vê)
        if self.ticks % 20 == 0 {
            let s = &self.player.hotbar.inv.s;
            let line = format!("AR 0 {} {} {} {}", s[ARMOR].id, s[ARMOR + 1].id, s[ARMOR + 2].id, s[ARMOR + 3].id);
            if let Some(n) = &mut self.net { n.send(&line, None) }
        }
        self.pvp.hurt.retain(|_, t| { *t -= 1; *t > 0 });
    }
}
