//! Liga `net` ao jogo.
use crate::{menu, net::UI, Game};
use rc_core::BlockPos;

impl Game {
    /// Roda a cada volta do loop (mesmo pausado).
    pub fn net_tick(&mut self) {
        if let Some(f) = &self.finder { f.poll() }
        let Some(mut n) = self.net.take() else { return };
        for id in n.accept() {
            let Some(p) = n.peers.iter_mut().find(|p| p.id == id) else { continue };
            p.send(&format!("S {}", self.seed));
            for l in self.drop_lines() { p.send(&l) }
            p.send(&crate::social::line(0));
            p.send(&format!("ID {id}"));
            for (&i, t) in &self.tags { if i != id && i != 0 { p.send(&format!("N {i} - 0 {}", t.0)) } }
            for (b, v) in self.world.diffs(self.seed) { p.send(&format!("B {} {} {} {v}", b.x, b.y, b.z)) }
        }
        for (b, v) in std::mem::take(&mut self.world.log) { n.send(&format!("B {} {} {} {v}", b.x, b.y, b.z), None) }
        let dead = self.menu == menu::DEAD;   // morto não roda ticks: avisa uma vez
        if self.ticks != self.sent_at && !dead || dead && self.sent_at != u64::MAX {
            self.sent_at = if dead { u64::MAX } else { self.ticks };
            n.send(&self.pose_line(), None);
            if n.is_host() && self.ticks % 2 == 0 { for line in crate::chicken::net_lines(&self.chickens) { n.send(&line, None) } }
            if n.is_host() && self.ticks % 2 == 0 { for (i, h) in self.people.iter().enumerate() { n.send(&h.net_line(i), None) } }
            if n.is_host() && self.ticks % 2 == 0 { for line in crate::zombie::net_lines(&self.zombies) { n.send(&line, None) } }
            if n.is_host() && self.ticks % 10 == 0 { n.send(&crate::eco::net_line(), None) }
            if self.ticks % 40 == 0 { n.send(&crate::social::line(0), None) }
            if n.is_host() && self.ticks % 4 == 0 { for line in self.weather_lines() { n.send(&line, None) } }
        }
        let (lines, gone) = n.pump();
        let mut kicked = None;
        for (from, l) in lines {
            let w: Vec<&str> = l.split(' ').collect();
            match w[..] {
                ["B", x, y, z, v] => if let (Ok(x), Ok(y), Ok(z), Ok(v)) = (x.parse::<i32>(), y.parse::<i32>(), z.parse::<i32>(), v.parse::<u16>()) {
                    if !(0..256).contains(&y) || v as usize >= self.blocks.len() || x.unsigned_abs() > 1_000_000 || z.unsigned_abs() > 1_000_000 { continue }
                    self.world.set_remote(BlockPos::new(x, y, z), v, self.seed);
                    if n.is_host() { n.send(&l, Some(from)) }
                },
                ["P", id, x, y, z, yaw, item, pitch, sneak, ref rest @ ..] => if let (Ok(id), Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(item), Ok(pitch)) = (id.parse::<u32>(), x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), yaw.parse::<f32>(), item.parse::<u16>(), pitch.parse::<f32>()) {
                    if ![x, y, z, yaw, pitch].iter().all(|v| v.is_finite()) || (item as usize >= self.blocks.len() && !rc_world::block::is_item(item)) { continue }
                    let Some(state) = crate::sync::State::parse([x, y, z], yaw, pitch, sneak == "1", rest) else { continue };
                    let id = if n.is_host() { from } else { id };
                    self.others.insert(id, ([x, y, z], yaw, item, pitch, sneak == "1"));
                    self.tracks.entry(id).or_default().push(state);
                    if n.is_host() { n.send(&format!("P {id} {}", w[2..].join(" ")), Some(from)) }
                },
                ["N", id, kind, seed, nick] => if let Ok(id) = id.parse::<u32>() {
                    let id = if n.is_host() { from } else { id };
                    if n.is_host() && crate::net::banned().iter().any(|b| b.0.eq_ignore_ascii_case(&crate::social::clean(nick))) {
                        for p in n.peers.iter_mut().filter(|p| p.id == from) { p.send("KICK Você foi banido deste mundo"); p.kick = true }
                        continue;
                    }
                    self.set_tag(id, kind, seed, nick);
                    if n.is_host() { n.send(&format!("N {id} {kind} {seed} {}", crate::social::clean(nick)), Some(from)) }
                },
                ["TP", x, y, z] => if let (false, Ok(x), Ok(y), Ok(z)) = (n.is_host(), x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>()) {
                    if [x, y, z].iter().all(|v| v.is_finite() && v.abs() <= 1_000_000.0) { self.teleport([x, y, z]) }
                },
                ["KICK", ..] => if !n.is_host() { kicked = Some(l[4..].trim().chars().take(100).collect::<String>()) },
                ["PT", i] => if let (true, Ok(i)) = (n.is_host(), i.parse::<usize>()) { self.pet_msg(from, i) },
                ["ID", id] => if let (false, Ok(id)) = (n.is_host(), id.parse::<u32>()) { self.my_id = id },
                ["MT" | "MD" | "MI", ..] => if n.is_host() { self.net = Some(n); self.mount_msg(from, &w); n = self.net.take().unwrap() },
                ["S", seed] => if let (false, Ok(seed)) = (n.is_host(), seed.parse::<u32>()) { if seed != self.seed { self.reset_world(seed) } self.people.clear(); self.chickens.clear(); self.load_guest() },   // as pessoas vêm do anfitrião
                ["V", ..] => if !n.is_host() { crate::people::apply_net(&mut self.people, &w) },
                ["K" | "KN", ..] => if !n.is_host() { crate::chicken::apply_net(&mut self.chickens, &w) },
                ["HK", i, x, z, d] => if let (true, Ok(i), Ok(x), Ok(z), Ok(d)) = (n.is_host(), i.parse::<usize>(), x.parse::<f32>(), z.parse::<f32>(), d.parse::<i32>()) {
                    if x.is_finite() && z.is_finite() { if let Some(c) = self.chickens.get_mut(i) { c.hit([x.clamp(-1.0, 1.0), z.clamp(-1.0, 1.0)], d.clamp(1, 11)); } }
                },
                ["E", ..] => if !n.is_host() { crate::eco::apply_net(self, &w) },
                ["Z", ..] => if !n.is_host() { crate::zombie::apply_net(&mut self.zombies, &w) },
                ["ZX", x, y, z, yaw] => if let (false, Ok(x), Ok(y), Ok(z), Ok(yaw)) = (n.is_host(), x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), yaw.parse::<f32>()) {
                    if [x, y, z, yaw].iter().all(|v| v.is_finite()) && self.fallen.len() < 32 {
                        let mut d = crate::zombie::Zombie::new([x, y, z]);
                        d.body.yaw = yaw;
                        self.fall(d);
                    }
                },
                ["H", i, x, y, z] => if let (true, Ok(i), Ok(x), Ok(y), Ok(z)) = (n.is_host(), i.parse::<usize>(), x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>()) {
                    if self.zombies.get_mut(i).is_some_and(|d| d.hit([x, y, z])) { self.kill_zombie(i); }
                },
                ["M", d] => if let (false, Ok(d)) = (n.is_host(), d.parse::<i32>()) { self.player.damage(d.clamp(0, 6)) },
                ["C", ..] => { self.chat_remote(&l[2..]); if n.is_host() { n.send(&l, Some(from)) } }
                ["W" | "Wt" | "Ww" | "Wm" | "Wb" | "Wi", ..] => if !n.is_host() { self.weather_net(&w) },
                ["HT" | "PV" | "AR", ..] => self.pvp_msg(&mut n, from, &w),
                ["X", id] => if let Ok(id) = id.parse::<u32>() { self.others.remove(&id); self.tracks.remove(&id); self.tags.remove(&id); },
                ["d" | "D" | "R" | "A", ..] => { let host = n.is_host(); self.net = Some(n); self.drop_msg(&w, host); n = self.net.take().unwrap() }
                _ => {}
            }
        }
        for id in gone {
            self.others.remove(&id);
            self.tags.remove(&id);
            for c in &mut self.chickens { c.leave(id) }
            if n.is_host() { n.send(&format!("X {id}"), None) }
        }
        if kicked.is_some() { n.peers.clear() }
        if !n.is_host() && n.peers.is_empty() { self.save_guest(); self.guest_ready = false; self.others.clear(); self.tracks.clear(); self.drops.clear(); UI.lock().unwrap().msg = kicked.unwrap_or_else(|| "conexão encerrada".into()); self.menu = menu::MAIN; self.title = true; return }
        self.net = Some(n);
    }
}
