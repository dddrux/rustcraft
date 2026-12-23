//! Itens no chão. Quem manda é o anfitrião (ou o jogo solo); o convidado só simula a queda e desenha.
//! Rede: `d item x y z` convidado pede · `D id item x y z` nasce · `R id` some · `A item` você pegou.
use crate::{model::cuboid, Game};
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline};
use rc_world::block::{self, AIR};

#[derive(Clone, Copy, Debug)]
pub struct Item { pub id: u32, pub item: u16, pub pos: [f32; 3], pub vy: f32, pub age: u32 }
const MAX: usize = 512;
const LIFE: u32 = 6000; // 5 min, como no vanilla
const DELAY: u32 = 10;

fn line(d: &Item) -> String { format!("D {} {} {} {} {}", d.id, d.item, d.pos[0], d.pos[1], d.pos[2]) }
fn near(p: [f32; 3], d: [f32; 3]) -> bool { (p[0] - d[0]).hypot(p[2] - d[2]) < 1.3 && (-0.6..2.0).contains(&(d[1] - p[1])) }

impl Game {
    fn guest(&self) -> bool { self.net.as_ref().is_some_and(|n| !n.is_host()) }
    fn valid(&self, item: u16, p: [f32; 3]) -> bool { item != AIR && ((item as usize) < self.blocks.len() || block::is_item(item)) && p.iter().all(|v| v.is_finite() && v.abs() < 1e6) }
    /// Solta `item` em `p`. No convidado vira pedido ao anfitrião.
    pub fn spawn_drop(&mut self, item: u16, p: [f32; 3]) {
        if !self.valid(item, p) { return }
        if self.guest() { if let Some(n) = &mut self.net { n.send(&format!("d {item} {} {} {}", p[0], p[1], p[2]), None) } return }
        if self.drops.len() >= MAX { self.remove_drop(0) }
        self.next_drop += 1;
        let d = Item { id: self.next_drop, item, pos: p, vy: 0.15, age: 0 };
        self.drops.push(d);
        if let Some(n) = &mut self.net { n.send(&line(&d), None) }
    }
    fn remove_drop(&mut self, i: usize) {
        let d = self.drops.remove(i);
        if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None) }
    }
    pub(crate) fn drop_lines(&self) -> Vec<String> { self.drops.iter().map(line).collect() }
    /// Mensagens de itens vindas da rede (`from` = id do remetente).
    pub(crate) fn drop_msg(&mut self, w: &[&str], host: bool) {
        let f = |s: &str| s.parse::<f32>().ok();
        match (w, host) {
            (["d", item, x, y, z], true) => if let (Ok(item), Some(x), Some(y), Some(z)) = (item.parse(), f(x), f(y), f(z)) { self.spawn_drop(item, [x, y, z]) },
            (["D", id, item, x, y, z], false) => if let (Ok(id), Ok(item), Some(x), Some(y), Some(z)) = (id.parse(), item.parse(), f(x), f(y), f(z)) {
                if self.valid(item, [x, y, z]) && self.drops.len() < MAX { self.drops.push(Item { id, item, pos: [x, y, z], vy: 0.0, age: 0 }) }
            },
            (["R", id], false) => if let Ok(id) = id.parse::<u32>() { self.drops.retain(|d| d.id != id) },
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
        for d in &mut self.drops {
            d.age += 1;
            d.vy = (d.vy - 0.04) * 0.98;
            let y = d.pos[1] + d.vy;
            let c = BlockPos::new(d.pos[0].floor() as i32, y.floor() as i32, d.pos[2].floor() as i32);
            let id = self.world.get(c);
            let top = if block::is_shaped(id) || self.blocks.get(id).opaque { let (bx, n) = block::boxes(id); Some(c.y as f32 + bx[..n].iter().fold(0.0f32, |m, b| m.max(b[4]))) } else { None };
            match top { Some(t) if d.vy <= 0.0 && y < t => { d.pos[1] = t; d.vy = 0.0 } _ => d.pos[1] = y.max(-64.0) }
        }
        if self.guest() { return }
        let mut i = 0;
        while i < self.drops.len() {
            let d = self.drops[i];
            if d.age > LIFE { self.remove_drop(i); continue }
            if d.age >= DELAY {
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
        for d in &self.drops {
            if (d.pos[0] - self.player.pos[0]).hypot(d.pos[2] - self.player.pos[2]) > 48.0 { continue }
            let (s, c) = (time * 0.08 + d.id as f32).sin_cos();
            let up = 0.08 + 0.05 * (time * 0.1 + d.id as f32).sin();
            let tf = |v: [f32; 3]| { let (x, z) = ((v[0] - 0.5) * 0.25, (v[2] - 0.5) * 0.25); [d.pos[0] + x * c - z * s, d.pos[1] + up + v[1] * 0.25, d.pos[2] + x * s + z * c] };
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
