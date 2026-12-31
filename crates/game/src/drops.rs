//! Itens no chão. Quem manda é o anfitrião (ou o jogo solo); o convidado só simula a queda e desenha.
//! Rede: `d item x y z` convidado pede · `D id item x y z` nasce · `R id` some · `A item` você pegou.
use crate::{model::cuboid, Game};
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::block::{self, AIR};

#[derive(Clone, Copy, Debug)]
pub struct Item { pub id: u32, pub item: u16, pub pos: [f32; 3], pub vy: f32, pub age: u32, pub prev: [f32; 3], pub vel: [f32; 2], pub delay: u32, pub n: u8, pub cuts: u8, pub wear: u16 }
/// Item indo até quem pegou (só visual). `to`: None = eu; Some = outro jogador.
pub struct Fly { d: Item, to: Option<u32>, t: u32 }
const FLY: u32 = 4;
const MAX: usize = 512;
const LIFE: u32 = 6000; // 5 min, como no vanilla
const DELAY: u32 = 10;
const FRESH: u32 = 2400; // 2 min até apodrecer
const ROT: u32 = 1200; // mais 1 min até virar osso
const CUTS: u8 = 3; // golpes de espada para depenar

fn line(d: &Item) -> String { format!("D {} {} {} {} {} {} {} {} {}", d.id, d.item, d.pos[0], d.pos[1], d.pos[2], d.vel[0], d.vel[1], d.n, d.wear) }
/// Corpo que a espada destrincha (pintinho, cão e gato não dão carne).
fn carvable(item: u16) -> bool { !yields(item).is_empty() }
/// O que sai de cada corpo: a carne própria de cada animal.
fn yields(item: u16) -> Vec<(u16, u8)> {
    use block::*;
    if matches!(item, DEAD_HEN | DEAD_ROOSTER) { return vec![(RAW_CHICKEN, 1), (FEATHER, 3)] }
    if !(CORPSE0..CORPSE0 + 8).contains(&item) { return vec![] }
    match (item - CORPSE0) + 3 {
        3 => (0..4).map(|k| (MEAT0 + k, 1)).chain([(LEATHER, 2)]).collect(),
        4 => (4..CUTS_N).map(|k| (MEAT0 + k, 1)).collect(),
        5 => vec![(MUTTON, 2)], 6 => vec![(CAVY_MEAT, 1)], 7 => vec![(DUCK_MEAT, 1), (FEATHER, 2)], 10 => vec![(HORSE_MEAT, 3), (LEATHER, 2)], _ => vec![],
    }
}
fn near(p: [f32; 3], d: [f32; 3]) -> bool { (p[0] - d[0]).abs() < 1.425 && (p[2] - d[2]).abs() < 1.425 && (-0.75..2.3).contains(&(d[1] - p[1])) }

impl Game {
    pub(crate) fn guest(&self) -> bool { self.net.as_ref().is_some_and(|n| !n.is_host()) }
    pub(crate) fn valid(&self, item: u16, p: [f32; 3]) -> bool { item != AIR && ((item as usize) < self.blocks.len() || block::is_item(item)) && p.iter().all(|v| v.is_finite() && v.abs() < 1e6) }
    /// Solta `item` em `p`. No convidado vira pedido ao anfitrião.
    pub fn spawn_drop(&mut self, item: u16, p: [f32; 3]) { self.spawn(item, p, [0.0; 2], DELAY, 1) }
    /// Q: joga 1 do slot atual (Ctrl+Q = a pilha) para onde o jogador olha.
    pub fn throw_held(&mut self) {
        let item = self.player.hotbar.held();
        if item == AIR { return }
        let mut n = 1;
        let wear = self.player.hotbar.inv.s[self.player.hotbar.sel].wear;
        if !self.player.creative {
            if self.keys[17] { n = self.player.hotbar.counts()[self.player.hotbar.sel] }
            for _ in 0..n { self.player.hotbar.inv.take_one(self.player.hotbar.sel) }
            self.player.hotbar.sync()
        }
        self.throw(item, n, wear);
        self.anim.punch();
    }
    /// Arremesso do vanilla: sai 0.3 abaixo do olho, 0.3 blocos/tick na direção do olhar, espera 2 s p/ coletar.
    pub(crate) fn throw(&mut self, item: u16, n: u8, wear: u16) {
        let (d, p) = (self.player.dir(), self.player.pos);
        let last = self.next_drop;
        self.spawn_worn(item, [p[0], p[1] + self.player.eye_h() - 0.3, p[2]], [d[0] * 0.3, d[2] * 0.3], 40, n, wear);
        if self.next_drop != last { if let Some(it) = self.drops.last_mut() { it.vy = d[1] * 0.3 + 0.1 } }
    }
    /// Bloco quebrado: nasce em ponto aleatório da célula com um pulinho para o lado, como no vanilla.
    pub(crate) fn pop(&mut self, item: u16, b: BlockPos) {
        let h = (self.ticks as u32).wrapping_add(self.next_drop * 97).wrapping_mul(2_654_435_761);
        let r = |s: u32| ((h >> s) & 255) as f32 / 255.0;
        self.spawn(item, [b.x as f32 + 0.25 + 0.5 * r(0), b.y as f32 + 0.15 + 0.4 * r(8), b.z as f32 + 0.25 + 0.5 * r(16)], [r(24) * 0.2 - 0.1, r(4) * 0.2 - 0.1], DELAY, 1);
    }
    pub(crate) fn spawn(&mut self, item: u16, p: [f32; 3], vel: [f32; 2], delay: u32, n: u8) { self.spawn_worn(item, p, vel, delay, n, 0) }
    pub(crate) fn spawn_worn(&mut self, item: u16, p: [f32; 3], vel: [f32; 2], delay: u32, n: u8, wear: u16) {
        if !self.valid(item, p) || !vel.iter().all(|v| v.is_finite() && v.abs() <= 1.0) { return }
        let count = n.clamp(1, crate::inv::max_of(item));
        if self.guest() { if let Some(net) = &mut self.net { net.send(&format!("d {item} {} {} {} {} {} {delay} {count} {wear}", p[0], p[1], p[2], vel[0], vel[1]), None) } return }
        if self.drops.len() >= MAX { self.remove_drop(0) }
        self.next_drop += 1;
        let d = Item { id: self.next_drop, item, pos: p, vy: 0.15, age: 0, prev: p, vel, delay, n: count, cuts: 0, wear };
        self.drops.push(d);
        if let Some(n) = &mut self.net { n.send(&line(&d), None) }
    }
    /// Itens no chão vão junto do save (`drops.txt`).
    /// Inventário, vida e fome; cursor e grade de criação voltam ao inventário na cópia salva.
    fn inventory_text(&self) -> String {
        let mut inv = self.player.hotbar.inv.clone(); inv.close();
        format!("{}v {}\nf {}\nx {}\n{}", inv.to_text(), self.player.vit.health, self.player.vit.food, self.player.vit.xp, self.prog.to_text())
    }
    fn apply_inventory(&mut self, text: &str) {
        self.player.hotbar.inv = crate::inv::Inventory::from_text(text, |id| self.valid(id, [0.0; 3]));
        self.player.hotbar.sync();
        self.prog = crate::progress::Progress::from_text(text);
        self.player.vit.perk = self.prog.talents;
        if let Some(h) = text.lines().find_map(|l| l.strip_prefix("v ")?.parse::<i32>().ok()) { self.player.vit.health = h.clamp(1, 20) }
        self.player.vit.food = text.lines().find_map(|l| l.strip_prefix("f ")?.parse::<i32>().ok()).map_or(20, |f| f.clamp(0, 20));
        self.player.vit.xp = text.lines().find_map(|l| l.strip_prefix("x ")?.parse::<u32>().ok()).map_or(0, |x| x.min(1_000_000));
    }
    /// O convidado guarda o próprio inventário no seu aparelho, um arquivo por mundo (semente).
    fn guest_file(&self) -> Option<std::path::PathBuf> { Some(self.root.as_ref()?.join("convidado").join(format!("{}.txt", self.seed))) }
    pub(crate) fn save_guest(&self) {
        if !self.guest_ready { return }   // antes de chegar a semente não há o que salvar
        let Some(f) = self.guest_file() else { return };
        if let Err(e) = f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&f, self.inventory_text())) { eprintln!("falha ao salvar o inventário: {e}") }
    }
    pub(crate) fn load_guest(&mut self) {
        if self.guest_ready { return }
        if let Some(t) = self.guest_file().and_then(|f| std::fs::read_to_string(f).ok()) { self.apply_inventory(&t) }
        self.guest_ready = true;
    }
    pub(crate) fn save_drops(&self) {
        if self.guest() { return self.save_guest() }
        let Some(dir) = &self.save_path else { return };
        if let Err(e) = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(dir.join("inv.txt"), self.inventory_text())) { eprintln!("falha ao salvar o inventário: {e}") }
        if let Err(e) = std::fs::write(dir.join("furnaces.txt"), self.furnaces_text()) { eprintln!("falha ao salvar as fornalhas: {e}") }
        if let Err(e) = std::fs::write(dir.join("chests.txt"), self.chests_text()) { eprintln!("falha ao salvar os baús: {e}") }
                if let Err(e) = std::fs::write(dir.join("animals.txt"), self.animals_text()) { eprintln!("falha ao salvar os animais: {e}") }
        let people: String = self.people.iter().map(|p| p.to_line() + "\n").collect();
        if let Err(e) = std::fs::write(dir.join("pessoas.txt"), people) { eprintln!("falha ao salvar as pessoas: {e}") }
        let text: String = self.drops.iter().map(|d| format!("{} {} {} {} {} {} {}\n", d.item, d.pos[0], d.pos[1], d.pos[2], d.age, d.n, d.wear)).collect();
        if let Err(e) = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(dir.join("drops.txt"), text)) { eprintln!("falha ao salvar os itens: {e}") }
    }
    /// Animais vivos: `tipo x y z pelagem [@dono]`.
    pub(crate) fn animals_text(&self) -> String {
        self.chickens.iter().filter(|c| c.dead == 0).map(|c| format!("{} {} {} {} {}{}\n", c.kind, c.pos[0], c.pos[1], c.pos[2], c.coat,
            if c.owner.is_empty() { String::new() } else { format!(" @{}", c.owner) })).collect()
    }
    pub(crate) fn load_animals(&mut self, text: &str) {
        self.chickens.clear();
        for (i, l) in text.lines().take(96).enumerate() {
            let v: Vec<f32> = l.split(' ').filter_map(|w| w.parse().ok()).filter(|n: &f32| n.is_finite()).collect();
            if let [k, x, y, z, ref rest @ ..] = v[..] { if k >= 0.0 && k < 12.0 {
                let mut c = crate::chicken::Chicken::of(k as u8, [x, y, z], (i as u32 + 1).wrapping_mul(2654435761));
                if let Some(&coat) = rest.first() { c.coat = coat as u32 }   // save antigo não tem
                if let Some(o) = l.split(' ').find_map(|w| w.strip_prefix('@')) { c.owner = crate::social::clean(o) }
                self.chickens.push(c)
            } }
        }
    }
    pub(crate) fn load_drops(&mut self, dir: &std::path::Path) {
        self.drops.clear();
        self.load_animals(&std::fs::read_to_string(dir.join("animals.txt")).unwrap_or_default());
        let people = std::fs::read_to_string(dir.join("pessoas.txt")).unwrap_or_default();
        self.people = people.lines().filter_map(|l| crate::people::Person::from_line(l, |id| self.valid(id, [0.0; 3]))).collect();
        self.load_furnaces(&std::fs::read_to_string(dir.join("furnaces.txt")).unwrap_or_default());
        self.load_chests(&std::fs::read_to_string(dir.join("chests.txt")).unwrap_or_default());
        self.apply_inventory(&std::fs::read_to_string(dir.join("inv.txt")).unwrap_or_default());
        for l in std::fs::read_to_string(dir.join("drops.txt")).unwrap_or_default().lines().take(MAX) {
            let w: Vec<&str> = l.split(' ').collect();
            let wear = w.get(6).and_then(|v| v.parse().ok()).unwrap_or(0);
            let (item, x, y, z, age, n) = match w[..] { [i, x, y, z, a] => (i, x, y, z, a, 1), [i, x, y, z, a, n] | [i, x, y, z, a, n, _] => (i, x, y, z, a, n.parse().unwrap_or(1)), _ => continue };
            if let (Ok(item), Ok(x), Ok(y), Ok(z), Ok(age)) = (item.parse(), x.parse(), y.parse(), z.parse(), age.parse()) {
                let len = self.drops.len();
                self.spawn_worn(item, [x, y, z], [0.0; 2], DELAY, n, wear);
                if self.drops.len() > len { self.drops[len].age = age; self.drops[len].vy = 0.0 }
            }
        }
    }
    /// Troca de itens com a pessoa `i`: recolhe troncos encostados nela e informa os que estão por perto.
    pub(crate) fn person_loot(&mut self, i: usize) {
        let p = self.people[i].body.pos;
        let mut k = 0;
        let mut seen = Vec::new();
        while k < self.drops.len() {
            let d = self.drops[k];
            if block::is_log(d.item) && d.age >= d.delay {
                if near(p, d.pos) {
                    self.people[i].gain(d.item, d.n);
                    self.drops.remove(k);
                    if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None) }
                    continue;
                }
                if (p[0] - d.pos[0]).hypot(p[2] - d.pos[2]) < 16.0 { seen.push(d.pos) }
            }
            k += 1;
        }
        self.people[i].items = seen;
    }
    pub(crate) fn remove_drop(&mut self, i: usize) {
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
            (["d", item, x, y, z, vx, vz, delay, n, rest @ ..], true) => if let (Ok(item), Some(x), Some(y), Some(z), Some(vx), Some(vz), Ok(delay)) = (item.parse(), f(x), f(y), f(z), f(vx), f(vz), delay.parse::<u32>()) { self.spawn_worn(item, [x, y, z], [vx, vz], delay.clamp(DELAY, 40), n.parse().unwrap_or(1), rest.first().and_then(|v| v.parse().ok()).unwrap_or(0)) },
            (["D", id, item, x, y, z, vx, vz, n, rest @ ..], false) => if let (Ok(id), Ok(item), Some(x), Some(y), Some(z), Some(vx), Some(vz)) = (id.parse(), item.parse(), f(x), f(y), f(z), f(vx), f(vz)) {
                if self.valid(item, [x, y, z]) && self.drops.len() < MAX { self.drops.push(Item { id, item, pos: [x, y, z], vy: 0.0, age: 0, prev: [x, y, z], vel: [vx, vz], delay: DELAY, n: n.parse().unwrap_or(1), cuts: 0, wear: rest.first().and_then(|v| v.parse().ok()).unwrap_or(0) }) }
            },
            (["R", id], false) => if let Ok(id) = id.parse::<u32>() { if let Some(i) = self.drops.iter().position(|d| d.id == id) { let d = self.drops.remove(i); self.fly(d) } },
            (["A", item, n, rest @ ..], false) => if let (Ok(item), Ok(n)) = (item.parse::<u16>(), n.parse::<u8>()) {
                let p = self.player.pos;
                if !self.valid(item, p) { return }
                let wear = rest.first().and_then(|v| v.parse().ok()).unwrap_or(0);
                let left = self.take(item, n.min(64), wear);
                if left > 0 { self.spawn_worn(item, p, [0.0; 2], DELAY, left, wear) }
            },
            _ => {}
        }
    }
    /// Dominó da árvore: cada bloco some na sua vez (se ainda for o mesmo), com estilhaços; tronco vira item.
    fn tick_felled(&mut self) {
        let mut due = Vec::new();
        self.player.felled.retain_mut(|f| { f.0 -= 1; if f.0 == 0 { due.push((f.1, f.2)) } f.0 > 0 });
        for (p, id) in due {
            if self.world.get(p) != id { continue }
            self.world.set(p, rc_world::block::AIR);
            crate::player::unsupported(&mut self.world, p);
            // folhas: só 1 em 3 solta estilhaços, para não pesar
            if rc_world::block::is_log(id) || (p.x + p.y + p.z).rem_euclid(3) == 0 { self.burst(id, p) }
            if let Some(item) = crate::inv::drop_of(id) { self.pop(item, p) }
        }
    }
    /// Carvão rende 0–2 de XP e diamante 3–7, em orbes (como no 1.12.2).
    fn ore_xp(&mut self, item: u16, b: BlockPos) {
        let roll = (self.ticks as u32).wrapping_add((b.x.wrapping_mul(31) ^ b.z.wrapping_mul(17)) as u32).wrapping_mul(2_654_435_761) >> 16;
        let xp = match item { block::COAL => roll % 3, block::DIAMOND => 3 + roll % 5, _ => 0 };
        if xp > 0 && !self.player.creative { self.spawn(block::XP_ORB, [b.x as f32 + 0.5, b.y as f32 + 0.4, b.z as f32 + 0.5], [0.0; 2], DELAY, xp as u8) }
    }
    /// 1 tick: queda, coleta (só a autoridade) e expiração.
    pub(crate) fn tick_drops(&mut self) {
        let points = self.player.hotbar.inv.xp_tenths / 10;
        if points > 0 { self.player.hotbar.inv.xp_tenths -= points * 10; if !self.player.creative { self.player.vit.xp += points } }
        for (b, item) in std::mem::take(&mut self.player.area) { self.pop(item, b) }
        if let Some((b, item)) = self.player.dropped.take() { for _ in 0..if item == rc_world::block::SNOWBALL { 4 } else { 1 } { self.pop(item, b) }
            if item == rc_world::block::WHEAT { self.pop(rc_world::block::SEEDS[0], b) }
            if item == rc_world::block::BEETROOT { self.pop(rc_world::block::SEEDS[3], b) }
            if let Some(x) = self.player.bonus.take() { self.pop(x, b) }
            self.ore_xp(item, b) }
        if let Some((b, n)) = self.player.cane_extra.take() { for _ in 0..n { self.pop(rc_world::block::CANE, b) } }
        self.tick_felled();
        for f in &mut self.flying { f.t += 1 }
        self.flying.retain(|f| f.t < FLY);
        let pull = (!self.guest() && self.player.vit.health > 0).then_some(self.player.pos);
        for d in &mut self.drops {
            d.age += 1;
            d.prev = d.pos;
            let cell = |p: [f32; 3]| BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
            if !self.world.has(cell(d.pos).chunk()) { continue }   // chunk descarregado: espera
            d.vy -= 0.04;
            // orbe de XP: voa até o jogador que chegar a 7 blocos
            if let (block::XP_ORB, Some(p)) = (d.item, pull) {
                let to = [p[0] - d.pos[0], p[1] + 0.8 - d.pos[1], p[2] - d.pos[2]];
                let len = to.iter().map(|v| v * v).sum::<f32>().sqrt();
                if d.age >= d.delay && (0.1..7.0).contains(&len) { d.vel = [to[0] / len * 0.25, to[2] / len * 0.25]; d.vy = to[1] / len * 0.25 }
            }
            let next = [d.pos[0] + d.vel[0], d.pos[1], d.pos[2] + d.vel[1]];
            if self.blocks.get(self.world.get(cell(next))).opaque { d.vel = [0.0; 2] } else { d.pos = next }
            let y = d.pos[1] + d.vy;
            let c = cell([d.pos[0], y, d.pos[2]]);
            let id = self.world.get(c);
            let top = if block::is_shaped(id) || self.blocks.get(id).opaque { let (bx, n) = block::boxes(id); Some(c.y as f32 + bx[..n].iter().fold(0.0f32, |m, b| m.max(b[4]))) } else { None };
            let mut ground = false;
            match top {
                Some(t) if d.vy <= 0.0 && y < t => { ground = true; d.pos[1] = t; d.vy = if d.vy < -0.1 { -d.vy * 0.5 } else { 0.0 } }
                _ => d.pos[1] = y.max(-64.0),
            }
            let f = if ground { 0.6 * 0.98 } else { 0.98 };
            d.vel = [d.vel[0] * f, d.vel[1] * f]; d.vy *= 0.98;
        }
        if self.guest() { return }
        for i in 0..self.drops.len() {
            let d = self.drops[i];
            if (block::CORPSE0..block::CORPSE0 + 8).contains(&d.item) && d.age >= FRESH + ROT { (self.drops[i].item, self.drops[i].age, self.drops[i].cuts) = (block::BONE, 0, 0); let l = line(&self.drops[i]); if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None); n.send(&l, None) } continue }
            let next = match d.item { block::DEAD_HEN..=block::DEAD_CHICK if d.age >= FRESH => block::ROTTEN, block::ROTTEN if d.age >= ROT => block::BONE, _ => continue };
            (self.drops[i].item, self.drops[i].age, self.drops[i].cuts) = (next, 0, 0);
            let l = line(&self.drops[i]);
            if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None); n.send(&l, None) }
        }
        if self.ticks % 20 == 0 { self.merge_drops() }
        let mut i = 0;
        while i < self.drops.len() {
            let d = self.drops[i];
            if d.age > LIFE { self.remove_drop(i); continue }
            // com espada na mão, galinha e galo ficam no chão para serem depenados
            let keep = block::is_sword(self.player.hotbar.held()) && carvable(d.item);
            if d.age >= d.delay {
                if !keep && near(self.player.pos, d.pos) && self.player.vit.health > 0 {
                    let left = self.take(d.item, d.n, d.wear);
                    if left == 0 { self.remove_drop(i); continue }
                    self.drops[i].n = left;
                }
                if let Some(id) = self.others.iter().find(|o| near(o.1 .0, d.pos)).map(|o| *o.0) {
                    if let Some(p) = self.net.as_mut().and_then(|n| n.peers.iter_mut().find(|p| p.id == id)) {
                        p.send(&format!("A {} {} {}", d.item, d.n, d.wear)); self.remove_drop(i); continue
                    }
                }
            }
            i += 1;
        }
    }
    /// Clique direito. Com um corpo na mão: deita no chão (não volta sozinho ao inventário).
    /// De mão vazia, mirando um corpo no chão: libera para pegar. true = fez algo.
    pub fn use_corpse(&mut self) -> bool {
        let held = self.player.hotbar.held();
        if block::is_corpse(held) {
            let Some(h) = self.player.target(&self.world) else { return false };
            self.spawn(held, [h.prev.x as f32 + 0.5, h.prev.y as f32, h.prev.z as f32 + 0.5], [0.0; 2], u32::MAX, 1);
            if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
            return true;
        }
        if held != block::AIR || self.guest() { return false }
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let Some(d) = self.drops.iter_mut().filter(|d| block::is_corpse(d.item))
            .find(|d| crate::chicken::ray_box(eye, dir, [d.pos[0] - 0.45, d.pos[1], d.pos[2] - 0.45], [d.pos[0] + 0.45, d.pos[1] + 0.45, d.pos[2] + 0.45]).is_some_and(|t| t < 3.5)) else { return false };
        d.delay = 0;
        true
    }
    /// Golpe de espada no corpo na mira: depena e, no 3º, vira frango inteiro + penas. true = acertou.
    pub fn dress(&mut self) -> bool {
        let p = &self.player;
        if self.guest() || !block::is_sword(p.hotbar.held()) { return false }
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let wall = p.target(&self.world).and_then(|h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; crate::chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)) }).unwrap_or(f32::MAX);
        let hit = self.drops.iter().enumerate().filter(|(_, d)| carvable(d.item))
            .filter_map(|(i, d)| crate::chicken::ray_box(eye, dir, [d.pos[0] - 0.45, d.pos[1], d.pos[2] - 0.45], [d.pos[0] + 0.45, d.pos[1] + 0.45, d.pos[2] + 0.45]).filter(|&t| t < wall.min(3.5)).map(|t| (t, i)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = hit else { return false };
        self.drops[i].cuts += 1;
        let d = self.drops[i];
        for k in 0..10u32 { let a = k as f32 * 2.4; self.particle([d.pos[0], d.pos[1] + 0.2, d.pos[2]], [a.cos() * 0.05, 0.03 + (k % 4) as f32 * 0.015, a.sin() * 0.05], 20 + k, 0xF0F0F0FF, 0.05, 0.006) }
        if d.cuts >= CUTS {
            if d.n > 1 { (self.drops[i].n, self.drops[i].cuts) = (d.n - 1, 0) } else { self.drops.remove(i); if let Some(n) = &mut self.net { n.send(&format!("R {}", d.id), None) } }
            for (k, (item, n)) in yields(d.item).into_iter().enumerate() { let a = k as f32 * 1.7; self.spawn(item, d.pos, [a.cos() * 0.08, a.sin() * 0.08], DELAY, n) }
        }
        true
    }
    /// Corpos no chão com o modelo 3D do animal.
    pub(crate) fn corpses(&self) -> Vec<crate::chicken::Chicken> {
        self.drops.iter().filter(|d| block::is_corpse(d.item) && (d.pos[0] - self.player.pos[0]).hypot(d.pos[2] - self.player.pos[2]) < 48.0).map(|d| {
            let (kind, state) = match d.item { block::ROTTEN => (0, 3), i if i >= block::CORPSE0 => ((i - block::CORPSE0) as u8 + 3, 1), i => ((i - block::DEAD_HEN) as u8, if d.cuts > 0 { 2 } else { 1 }) };
            let pos = std::array::from_fn(|i| d.prev[i] + (d.pos[i] - d.prev[i]) * self.alpha);
            crate::chicken::Chicken::body(kind, state, pos, d.id as f32 * 2.4)
        }).collect()
    }
    /// Põe `n` itens no inventário; devolve o que não coube.
    fn take(&mut self, item: u16, mut n: u8, wear: u16) -> u8 {
        if item == block::XP_ORB { if !self.player.creative { self.player.vit.xp += n as u32 } return 0 }
        while n > 0 && self.player.hotbar.inv.give_stack(crate::inv::Stack { id: item, n: 1, wear }) { n -= 1 }
        self.player.hotbar.sync();
        n
    }
    /// Junta pilhas iguais encostadas no chão, como no vanilla.
    fn merge_drops(&mut self) {
        let mut i = 0;
        while i < self.drops.len() {
            let mut j = i + 1;
            while j < self.drops.len() {
                let (a, b) = (self.drops[i], self.drops[j]);
                let close = (a.pos[0] - b.pos[0]).abs() < 0.75 && (a.pos[2] - b.pos[2]).abs() < 0.75 && (a.pos[1] - b.pos[1]).abs() < 0.25;
                if a.item == b.item && !block::is_corpse(a.item) && close && a.n as u16 + b.n as u16 <= crate::inv::max_of(a.item) as u16 {
                    self.drops[i].n += b.n; self.drops[i].age = a.age.min(b.age); self.drops.remove(j);
                    if let Some(net) = &mut self.net { net.send(&format!("R {}", b.id), None) }
                } else { j += 1 }
            }
            i += 1;
        }
    }
    /// Cubinhos girando e flutuando.
    pub(crate) fn drop_batch(&self, seen: &dyn Fn([f32; 3], f32, f32, f32) -> bool) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        let time = self.ticks as f32 + self.alpha;
        let a = self.alpha;
        let mix = |p: [f32; 3], q: [f32; 3], k: f32| -> [f32; 3] { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * k) };
        // (item, posição interpolada entre ticks, escala)
        let ground = self.drops.iter().flat_map(|d| (0..if d.n > 1 { 2 } else { 1 }).map(move |k| { let mut p = mix(d.prev, d.pos, a); let o = k as f32 * 0.08; p[0] += o; p[1] += o; p[2] -= o; (*d, p, 1.0) }));
        let flying = self.flying.iter().filter_map(|f| {
            let p = match f.to { None => self.player.cam, Some(id) => self.others.get(&id)?.0 };
            let k = ((f.t as f32 + a) / FLY as f32).min(1.0);
            let mut at = mix(f.d.pos, [p[0], p[1] + 0.8, p[2]], k * k * (3.0 - 2.0 * k));
            at[1] += (k * std::f32::consts::PI).sin() * 0.35;
            Some((f.d, at, 1.0 - 0.5 * k))
        });
        for (d, pos, size) in ground.filter(|g| !block::is_corpse(g.0.item)).chain(flying) {
            if (pos[0] - self.player.pos[0]).hypot(pos[2] - self.player.pos[2]) > 48.0 || !seen(pos, 0.7, -0.2, 1.2) { continue }
            let first = b.vertices.len();
            'draw: {
            // vanilla: gira 1 rad a cada 20 ticks e sobe/desce 0.1 com período de ~63 ticks
            // recém-solto: rodopia, cresce com um leve excesso e só depois começa a flutuar
            let age = d.age as f32 + a;
            let (s, c) = (time / 20.0 + d.id as f32 + 5.0 * (-age / 8.0).exp()).sin_cos();
            let grow = (age / 5.0).min(1.0) - 1.0;
            let size = size * (0.4 + 0.6 * (1.0 + 2.7 * grow.powi(3) + 1.7 * grow * grow));   // ease-out-back
            // no ar estica na vertical, conforme a velocidade
            let tall = 1.0 + d.vy.abs().min(0.4) * 0.6;
            let up = 0.1 + 0.1 * (time / 10.0 + d.id as f32).sin() * (age / 20.0).min(1.0);
            // item com modelo 3D: mesmo tamanho e giro do sprite
            let k = 0.4 * size;
            let spin = |v: [f32; 3]| { let (x, z) = ((v[0] - 0.5) * k, (v[2] - 0.5) * k); [pos[0] + x * c - z * s, pos[1] + up + v[1] * k * tall, pos[2] + x * s + z * c] };
            if crate::items3d::draw(&mut b, &spin, d.item, &|i, _| match i { 3 => 0, 2 => 3, 0 | 1 => 1, _ => 2 }) { break 'draw }
            if block::is_item(d.item) || block::is_torch(d.item) || block::is_plant(d.item) {   // item plano (2 lados)
                let px: [u32; 256] = if block::is_plant(d.item) {
                    let t = atlas::tile(self.blocks.get(d.item).tex, 0) as usize;
                    std::array::from_fn(|i| { let c = atlas::pixels()[(t - 1) * atlas::STRIDE + i]; if c >> 24 == 0 { 0 } else { c << 8 | 255 } })
                } else { crate::hud::sprite(d.item) };
                let k = 0.4 * size / 16.0;
                for (i, &col) in px.iter().enumerate().filter(|p| *p.1 != 0) {
                    let (x, y) = ((i % 16) as f32 * k - 8.0 * k, (15 - i / 16) as f32 * k * tall);
                    let q = b.vertices.len() as u32;
                    for (dx, dy) in [(0.0, 0.0), (k, 0.0), (k, k * tall), (0.0, k * tall)] { b.vertices.push(Vertex { pos: [pos[0] + (x + dx) * c, pos[1] + up + y + dy, pos[2] + (x + dx) * s], uv: [0, 0], rgba: col, tile: 0 }) }
                    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
                }
                break 'draw
            }
            let tf = |v: [f32; 3]| { let (x, z) = ((v[0] - 0.5) * 0.25 * size, (v[2] - 0.5) * 0.25 * size); [pos[0] + x * c - z * s, pos[1] + up + v[1] * 0.25 * size * tall, pos[2] + x * s + z * c] };
            let name = self.blocks.get(d.item).tex;
            let (bx, n) = block::boxes(d.item);
            for k in &bx[..n] {
                cuboid(&mut b, [k[0], k[1], k[2]], [k[3], k[4], k[5]], &tf, &|i, _| {
                    let lvl = [1, 1, 0, 3, 2, 2][i.min(5)];
                    let nm = match name { "grass_top" => match i { 2 => name, 3 => "dirt", _ => "grass_side" }, n if (n.starts_with("log_") || n.starts_with("crafting") || n.starts_with("furnace")) && (i == 2 || i == 3) => atlas::top_of(n), n => n };
                    Some((0xFFFF_FFFF, atlas::tile(nm, lvl)))
                });
            }
            }
            // escuro de caverna: o pipeline Cutout já aplica o dia, então compensa para a luz do lugar
            let day = (crate::sky::light((self.world.time % 24000) as f32) * self.weather.dim()).max(0.01);
            let l = (crate::shadow::factor(&self.world, &self.blocks, [pos[0], pos[1] + 0.3, pos[2]], day) / day).min(1.0);
            for v in &mut b.vertices[first..] { v.rgba = crate::mesh::shade(v.rgba, l) }
        }
        b
    }
}
