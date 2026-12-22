//! Liga `net` ao jogo.
use crate::{menu, net::{self, Finder, Net, UI}, Game, SEED};
use rc_core::BlockPos;

impl Game {
    pub fn menu_click(&mut self, id: usize) -> bool {
        match id {
            menu::SINGLE => { self.load_world(); self.menu = 0 }
            menu::MULTI => { self.menu = menu::MULTIPLAYER; self.search() }
            menu::REFRESH => self.search(),
            menu::HOST => match net::port().ok_or_else(|| "porta inválida".to_string()).and_then(|p| Net::host(p).map_err(|e| e.to_string())) {
                Ok(n) => { self.load_world(); self.net = Some(n); self.finder = None; self.menu = 0 }
                Err(e) => UI.lock().unwrap().msg = e,
            },
            menu::DONE => { self.menu = menu::MAIN; self.finder = None }
            menu::QUIT => return true,
            i if i >= menu::WORLD => {
                let a = UI.lock().unwrap().found.get(i - menu::WORLD).map(|f| f.1);
                if let Some(a) = a { match Net::join(a) {
                    Ok(n) => { self.net = Some(n); self.finder = None; self.menu = 0 }   // convidado: nunca grava por cima do mundo local
                    Err(e) => UI.lock().unwrap().msg = e.to_string(),
                } }
            }
            menu::OPTS => self.menu = menu::OPTIONS,
            _ => {}
        }
        if self.menu == 0 { self.title = false }   // mundo escolhido
        false
    }
    fn load_world(&mut self) { if let Some(p) = self.world_path.take() { self.open_save(p) } }
    fn search(&mut self) {
        { let mut ui = UI.lock().unwrap(); ui.found.clear(); ui.msg.clear(); }
        self.finder = net::port().and_then(|p| Finder::new(p).ok());
    }
    /// Roda a cada volta do loop (mesmo pausado).
    pub fn net_tick(&mut self) {
        if let Some(f) = &self.finder { f.poll() }
        let Some(mut n) = self.net.take() else { return };
        for id in n.accept() {
            let Some(p) = n.peers.iter_mut().find(|p| p.id == id) else { continue };
            for (b, v) in self.world.diffs(SEED) { p.send(&format!("B {} {} {} {v}", b.x, b.y, b.z)) }
        }
        for (b, v) in std::mem::take(&mut self.world.log) { n.send(&format!("B {} {} {} {v}", b.x, b.y, b.z), None) }
        if self.ticks != self.sent_at {
            self.sent_at = self.ticks;
            let p = &self.player;
            n.send(&format!("P 0 {} {} {} {}", p.pos[0], p.pos[1], p.pos[2], p.yaw), None);
        }
        let (lines, gone) = n.pump();
        for (from, l) in lines {
            let w: Vec<&str> = l.split(' ').collect();
            match w[..] {
                ["B", x, y, z, v] => if let (Ok(x), Ok(y), Ok(z), Ok(v)) = (x.parse::<i32>(), y.parse::<i32>(), z.parse::<i32>(), v.parse::<u16>()) {
                    if !(0..256).contains(&y) || v as usize >= self.blocks.len() || x.unsigned_abs() > 1_000_000 || z.unsigned_abs() > 1_000_000 { continue }
                    self.world.set_remote(BlockPos::new(x, y, z), v, SEED);
                    if n.is_host() { n.send(&l, Some(from)) }
                },
                ["P", id, x, y, z, yaw] => if let (Ok(id), Ok(x), Ok(y), Ok(z), Ok(yaw)) = (id.parse::<u32>(), x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>(), yaw.parse::<f32>()) {
                    if ![x, y, z, yaw].iter().all(|v| v.is_finite()) { continue }
                    let id = if n.is_host() { from } else { id };
                    self.others.insert(id, ([x, y, z], yaw));
                    if n.is_host() { n.send(&format!("P {id} {x} {y} {z} {yaw}"), Some(from)) }
                },
                ["X", id] => if let Ok(id) = id.parse::<u32>() { self.others.remove(&id); },
                _ => {}
            }
        }
        for id in gone {
            self.others.remove(&id);
            if n.is_host() { n.send(&format!("X {id}"), None) }
        }
        if !n.is_host() && n.peers.is_empty() { self.others.clear(); UI.lock().unwrap().msg = "conexão encerrada".into(); self.menu = menu::MAIN; return }
        self.net = Some(n);
    }
}
