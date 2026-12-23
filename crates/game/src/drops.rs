//! Itens no chão. Quem manda é o anfitrião (ou o jogo solo); o convidado só simula a queda e desenha.
//! Rede: `d item x y z` convidado pede · `D id item x y z` nasce · `R id` some · `A item` você pegou.
use crate::{model::cuboid, Game};
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline};
use rc_world::block::{self, AIR};

#[derive(Clone, Copy, Debug)]
pub struct Item { pub id: u32, pub item: u16, pub pos: [f32; 3], pub vy: f32, pub age: u32, pub prev: [f32; 3], pub vel: [f32; 2], pub delay: u32 }
/// Item indo até quem pegou (só visual). `to`: None = eu; Some = outro jogador.
pub struct Fly { d: Item, to: Option<u32>, t: u32 }
const FLY: u32 = 4;
const MAX: usize = 512;
const LIFE: u32 = 6000; // 5 min, como no vanilla
const DELAY: u32 = 10;

fn line(d: &Item) -> String { format!("D {} {} {} {} {} {} {}", d.id, d.item, d.pos[0], d.pos[1], d.pos[2], d.vel[0], d.vel[1]) }
fn near(p: [f32; 3], d: [f32; 3]) -> bool { (p[0] - d[0]).hypot(p[2] - d[2]) < 1.3 && (-0.6..2.0).contains(&(d[1] - p[1])) }

impl Game {
    fn guest(&self) -> bool { self.net.as_ref().is_some_and(|n| !n.is_host()) }
    fn valid(&self, item: u16, p: [f32; 3]) -> bool { item != AIR && ((item as usize) < self.blocks.len() || block::is_item(item)) && p.iter().all(|v| v.is_finite() && v.abs() < 1e6) }
    /// Solta `item` em `p`. No convidado vira pedido ao anfitrião.
    pub fn spawn_drop(&mut self, item: u16, p: [f32; 3]) { self.spawn(item, p, [0.0; 2], DELAY) }
    /// Q: joga 1 do slot atual para onde o jogador olha.
    pub fn throw_held(&mut self) {
        let item = self.player.hotbar.held();
        if item == AIR { return }
        if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
        let (s, c) = self.player.yaw.sin_cos();
        let p = self.player.pos;
        self.spawn(item, [p[0], p[1] + 1.3, p[2]], [-s * 0.3, c * 0.3], 40)
    }
    fn spawn(&mut self, item: u16, p: [f32; 3], vel: [f32; 2], delay: u32) {
        if !self.valid(item, p) || !vel.iter().all(|v| v.is_finite() && v.abs() <= 1.0) { return }
        if self.guest() { if let Some(n) = &mut self.net { n.send(&format!("d {item} {} {} {} {} {} {delay}", p[0], p[1], p[2], vel[0], vel[1]), None) } return }
        if self.drops.len() >= MAX { self.remove_drop(0) }
        self.next_drop += 1;
        let d = Item { id: self.next_drop, item, pos: p, vy: 0.15, age: 0, prev: p, vel, delay };
        self.drops.push(d);
        if let Some(n) = &mut self.net { n.send(&line(&d), None) }
    }
    /// Itens no chão vão junto do save (`drops.txt`).
    pub(crate) fn save_drops(&self) {
        let Some(dir) = &self.save_path else { return };
        if self.guest() { return }
        let text: String = self.drops.iter().map(|d| format!("{} {} {} {} {}\n", d.item, d.pos[0], d.pos[1], d.pos[2], d.age)).collect();
        if let Err(e) = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(dir.join("drops.txt"), text)) { eprintln!("falha ao salvar os itens: {e}") }
    }
    pub(crate) fn load_drops(&mut self, dir: &std::path::Path) {
        self.drops.clear();
        for l in std::fs::read_to_string(dir.join("drops.txt")).unwrap_or_default().lines().take(MAX) {
            let w: Vec<&str> = l.split(' ').collect();
            let [item, x, y, z, age] = w[..] else { continue };
            if let (Ok(item), Ok(x), Ok(y), Ok(z), Ok(age)) = (item.parse(), x.parse(), y.parse(), z.parse(), age.parse()) {
                let n = self.drops.len();
                self.spawn(item, [x, y, z], [0.0; 2], DELAY);
                if self.drops.len() > n { self.drops[n].age = age; self.drops[n].vy = 0.0 }
            }
        }
    }
    fn remove_drop(&mut self, i: usize) {
        let d = self.drops.remove(i);
        self.fly(d);
        if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None) }
    }
    /// Quem está mais perto do item que sumiu "puxa" ele (expirado longe de todos só some).
    fn fly(&mut self, d: Item) {
        let dist = |p: [f32; 3]| (0..3).map(|a| (p[a] - d.pos[a]).powi(2)).sum::<f32>();
        let best = std::iter::once((None, self.player.pos)).chain(self.others.iter().map(|o| (Some(*o.0), o.1 .0))).min_by(|a, b| dist(a.1).total_cmp(&dist(b.1)));
        if let Some((to, p)) = best { if dist(p) < 9.0 { self.flying.push(Fly { d, to, t: 0 }) } }
    }
    pub(crate) fn drop_lines(&self) -> Vec<String> { self.drops.iter().map(line).collect() }
    /// Mensagens de itens vindas da rede (`from` = id do remetente).
    pub(crate) fn drop_msg(&mut self, w: &[&str], host: bool) {
        let f = |s: &str| s.parse::<f32>().ok();
        match (w, host) {
            (["d", item, x, y, z, vx, vz, delay], true) => if let (Ok(item), Some(x), Some(y), Some(z), Some(vx), Some(vz), Ok(delay)) = (item.parse(), f(x), f(y), f(z), f(vx), f(vz), delay.parse::<u32>()) { self.spawn(item, [x, y, z], [vx, vz], delay.clamp(DELAY, 40)) },
            (["D", id, item, x, y, z, vx, vz], false) => if let (Ok(id), Ok(item), Some(x), Some(y), Some(z), Some(vx), Some(vz)) = (id.parse(), item.parse(), f(x), f(y), f(z), f(vx), f(vz)) {
                if self.valid(item, [x, y, z]) && self.drops.len() < MAX { self.drops.push(Item { id, item, pos: [x, y, z], vy: 0.0, age: 0, prev: [x, y, z], vel: [vx, vz], delay: DELAY }) }
            },
            (["R", id], false) => if let Ok(id) = id.parse::<u32>() { if let Some(i) = self.drops.iter().position(|d| d.id == id) { let d = self.drops.remove(i); self.fly(d) } },
            (["A", item], false) => if let Ok(item) = item.parse::<u16>() {
                let p = self.player.pos;
                if !self.valid(item, p) { return }
                if self.player.hotbar.inv.give(item) { self.player.hotbar.sync() } else { self.spawn_drop(item, p) }
            },
            _ => {}
        }
    }
    /// 1 tick: queda, coleta (só a autoridade) e expiração.
    pub(crate) fn tick_drops(&mut self) {
        if let Some((b, item)) = self.player.dropped.take() { self.spawn_drop(item, [b.x as f32 + 0.5, b.y as f32 + 0.3, b.z as f32 + 0.5]) }
        for f in &mut self.flying { f.t += 1 }
        self.flying.retain(|f| f.t < FLY);
        for d in &mut self.drops {
            d.age += 1;
            d.prev = d.pos;
            let cell = |p: [f32; 3]| BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
            if !self.world.has(cell(d.pos).chunk()) { continue }   // chunk descarregado: espera
            let wet = self.world.get(cell(d.pos)) == block::WATER;
            d.vy = if wet { d.vy * 0.8 + 0.015 } else { (d.vy - 0.04) * 0.98 };   // flutua na água
            let next = [d.pos[0] + d.vel[0], d.pos[1], d.pos[2] + d.vel[1]];
            if self.blocks.get(self.world.get(cell(next))).opaque { d.vel = [0.0; 2] } else { d.pos = next }
            let y = d.pos[1] + d.vy;
            let c = cell([d.pos[0], y, d.pos[2]]);
            let id = self.world.get(c);
            let top = if block::is_shaped(id) || self.blocks.get(id).opaque { let (bx, n) = block::boxes(id); Some(c.y as f32 + bx[..n].iter().fold(0.0f32, |m, b| m.max(b[4]))) } else { None };
            match top { Some(t) if d.vy <= 0.0 && y < t => { d.pos[1] = t; d.vy = 0.0; d.vel = [d.vel[0] * 0.5, d.vel[1] * 0.5] } _ => d.pos[1] = y.max(-64.0) }
        }
        if self.guest() { return }
        let mut i = 0;
        while i < self.drops.len() {
            let d = self.drops[i];
            if d.age > LIFE { self.remove_drop(i); continue }
            if d.age >= d.delay {
                if near(self.player.pos, d.pos) && self.player.hotbar.inv.give(d.item) { self.player.hotbar.sync(); self.remove_drop(i); continue }
                if let Some(id) = self.others.iter().find(|o| near(o.1 .0, d.pos)).map(|o| *o.0) {
                    if let Some(p) = self.net.as_mut().and_then(|n| n.peers.iter_mut().find(|p| p.id == id)) {
                        p.send(&format!("A {}", d.item)); self.remove_drop(i); continue
                    }
                }
            }
            i += 1;
        }
    }
    /// Cubinhos girando e flutuando.
    pub(crate) fn drop_batch(&self) -> Batch {
        let mut b = Batch { pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        let time = self.ticks as f32 + self.alpha;
        let a = self.alpha;
        let mix = |p: [f32; 3], q: [f32; 3], k: f32| -> [f32; 3] { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * k) };
        // (item, posição interpolada entre ticks, escala)
        let ground = self.drops.iter().map(|d| (*d, mix(d.prev, d.pos, a), 1.0));
        let flying = self.flying.iter().filter_map(|f| {
            let p = match f.to { None => self.player.cam, Some(id) => self.others.get(&id)?.0 };
            let k = ((f.t as f32 + a) / FLY as f32).min(1.0);
            Some((f.d, mix(f.d.pos, [p[0], p[1] + 0.8, p[2]], k * k * (3.0 - 2.0 * k)), 1.0 - 0.5 * k))
        });
        for (d, pos, size) in ground.chain(flying) {
            if (pos[0] - self.player.pos[0]).hypot(pos[2] - self.player.pos[2]) > 48.0 { continue }
            let (s, c) = (time * 0.08 + d.id as f32).sin_cos();
            let up = 0.08 + 0.05 * (time * 0.1 + d.id as f32).sin();
            let tf = |v: [f32; 3]| { let (x, z) = ((v[0] - 0.5) * 0.25 * size, (v[2] - 0.5) * 0.25 * size); [pos[0] + x * c - z * s, pos[1] + up + v[1] * 0.25 * size, pos[2] + x * s + z * c] };
            let name = self.blocks.get(if block::is_item(d.item) { block::STONE } else { d.item }).tex;
            let (bx, n) = block::boxes(d.item);
            for k in &bx[..n] {
                cuboid(&mut b, [k[0], k[1], k[2]], [k[3], k[4], k[5]], &tf, &|i, _| {
                    let lvl = [1, 1, 0, 3, 2, 2][i.min(5)];
                    let nm = match name { "grass_top" if i == 3 => name, n if n.starts_with("log_") && (i == 2 || i == 3) => atlas::top_of(n), n => n };
                    Some((0xFFFF_FFFF, atlas::tile(nm, lvl)))
                });
            }
        }
        b
    }
}
