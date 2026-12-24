//! Pessoas vivas: a civilização aqui não morreu. Cortam árvores, juntam tábuas, erguem uma casa e ficam por perto.
//! Usam a física, o corpo e as animações do jogador. Ainda não são salvas no mundo (as casas sim).
use crate::{anim::Anim, player::Player, skin::Skin, skingen};
use rc_core::BlockPos;
use rc_world::{block::*, Blocks, World};

/// Blocos de uma casa (5×5 com cantos de tronco, janelas, tocha e telhado de duas águas); 1 de madeira cada.
pub const HOUSE: usize = 111;
const PER_LOG: u32 = 4;

/// Casa a partir do canto `c` (1º espaço livre acima do chão): (lugar, bloco) na ordem de construção.
pub fn plan(c: BlockPos) -> Vec<(BlockPos, u16)> {
    let mut v = Vec::with_capacity(HOUSE);
    let mut put = |x: i32, y: i32, z: i32, id: u16| v.push((BlockPos::new(c.x + x, c.y + y, c.z + z), id));
    // contorno em volta, para quem constrói dar a volta em vez de cruzar
    let ring: Vec<(i32, i32)> = (0..5).map(|x| (x, 0)).chain((1..5).map(|z| (4, z))).chain((0..4).rev().map(|x| (x, 4))).chain((1..4).rev().map(|z| (0, z))).collect();
    for y in 0..3 {
        for &(x, z) in &ring {
            let door = x == 2 && z == 0 && y < 2;
            let window = y == 1 && (x == 2 && z == 4 || z == 2);
            if door || window { continue }
            put(x, y, z, if (x == 0 || x == 4) && (z == 0 || z == 4) { LOG } else { PLANKS });
        }
    }
    put(1, 0, 1, TORCH);
    // frontões e telhado, subindo; beiral de 1 bloco
    for y in 3..7 {
        for z in [0, 4] { for x in y - 3..=7 - y { put(x, y, z, PLANKS) } }
        for z in -1..6 {
            if y == 6 { put(2, y, z, SLAB0) } else { put(y - 4, y, z, STAIR0); put(8 - y, y, z, STAIR0 + 1) }
        }
    }
    v
}

/// De onde colocar o bloco `q`: do lado de fora, na face mais próxima.
fn stand(c: BlockPos, q: BlockPos) -> [f32; 2] {
    let (x, z) = (q.x - c.x, q.z - c.z);
    let along = |v: i32, o: i32| (o + v.clamp(0, 4)) as f32 + 0.5;
    if x <= 1 { [c.x as f32 - 1.5, along(z, c.z)] }
    else if x >= 3 { [c.x as f32 + 6.5, along(z, c.z)] }
    else if z <= 2 { [along(x, c.x), c.z as f32 - 1.5] }
    else { [along(x, c.x), c.z as f32 + 6.5] }
}

/// Folhas da copa do tronco cortado em `t`; poupa as encostadas em outro tronco.
fn crown(w: &World, t: BlockPos) -> Vec<BlockPos> {
    let mut v = Vec::new();
    for y in t.y..t.y + 14 { for x in t.x - 2..=t.x + 2 { for z in t.z - 2..=t.z + 2 {
        let near_log = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(a, b, c)| is_log(w.get(BlockPos::new(x + a, y + b, z + c))));
        if is_leaves(w.get(BlockPos::new(x, y, z))) && !near_log { v.push(BlockPos::new(x, y, z)) }
    } } }
    v.reverse();   // consumida do fim: de baixo para cima
    v
}

pub struct Person {
    pub body: Player, pub anim: Anim, pub skin: &'static Skin,
    pub wood: u32, pub site: Option<BlockPos>, pub built: usize,
    tree: Option<BlockPos>, skip: Vec<(i32, i32)>, timer: u32, stuck: u32, best: f32, rng: u32, goal: [f32; 2], pub working: bool,
    path: Vec<[i32; 3]>, path_goal: [f32; 2], path_age: u32,
    crown: Vec<BlockPos>,
    digging: u32, since: u32,
    wait: u32,
    stare: u32, flee: u32, hits: u32, calm: u32, rest: u32,
    /// Quebrados neste tick (o jogo vira item) e troncos caídos por perto (o jogo informa).
    pub broke: Vec<(BlockPos, u16)>, pub items: Vec<[f32; 3]>, chase: u32, reaching: u32, ignored: Vec<(i32, i32)>,
    face: [f32; 2], glance: [f32; 2], greet: u32, near: bool,
}

impl Person {
    pub fn new(pos: [f32; 3], female: bool, seed: u32) -> Self {
        let mut body = Player::default();
        (body.pos, body.prev, body.cam) = (pos, pos, pos);
        let skin = Box::leak(Box::new(Skin::from_pixels(skingen::generate(female, seed))));
        let anim = Anim::new(&body);
        Self { body, anim, skin, wood: 0, site: None, built: 0, tree: None, skip: vec![], timer: 0, stuck: 0, best: f32::MAX, rng: seed | 1, goal: [pos[0], pos[2]], working: false, path: vec![], path_goal: [f32::MAX; 2], path_age: 0, crown: vec![], digging: 0, since: 0, wait: 0, stare: 0, flee: 0, hits: 0, calm: 0, rest: 0, broke: vec![], items: vec![], chase: 0, reaching: 0, ignored: vec![], face: [0.0; 2], glance: [0.0; 2], greet: 0, near: false }
    }

    pub fn done(&self) -> bool { self.built >= HOUSE }

    /// Tronco de árvore natural (tem folhas acima, para não desmontar construções) mais perto.
    fn find_tree(&self, w: &World) -> Option<BlockPos> {
        let [px, py, pz] = self.body.pos.map(|v| v.floor() as i32);
        let mut best: Option<(i32, BlockPos)> = None;
        for x in px - 20..=px + 20 { for z in pz - 20..=pz + 20 {
            let d = (x - px).pow(2) + (z - pz).pow(2);
            if best.is_some_and(|b| b.0 <= d) || self.skip.contains(&(x, z)) { continue }
            let Some(y) = (py - 3..=py + 5).find(|&y| is_log(w.get(BlockPos::new(x, y, z)))) else { continue };
            if (1..=12).any(|up| is_leaves(w.get(BlockPos::new(x, y + up, z)))) { best = Some((d, BlockPos::new(x, y, z))) }
        } }
        best.map(|b| b.1)
    }

    /// Terreno plano 5×5 livre, o mais perto possível, longe das outras casas.
    fn find_site(&self, w: &World, bl: &Blocks, taken: &[BlockPos]) -> Option<BlockPos> {
        let [px, py, pz] = self.body.pos.map(|v| v.floor() as i32);
        let mut spots: Vec<(i32, i32)> = (-16..=16).flat_map(|x| (-16..=16).map(move |z| (x, z))).collect();
        spots.sort_by_key(|&(x, z)| x * x + z * z);
        for (dx, dz) in spots {
            for y in [py, py + 1, py - 1, py + 2, py - 2] {
                let c = BlockPos::new(px + dx, y, pz + dz);
                if taken.iter().any(|t| (t.x - c.x).abs() < 9 && (t.z - c.z).abs() < 9) { continue }
                // inclui a fileira da porta (z = -1) e a folga do beiral até o telhado
                let ok = (-1..5).all(|z| (0..5).all(|x| {
                    let ground = w.get(BlockPos::new(c.x + x, y - 1, c.z + z));
                    bl.get(ground).opaque && !is_log(ground) && !is_planks(ground) && (0..7).all(|h| { let id = w.get(BlockPos::new(c.x + x, y + h, c.z + z)); id == AIR || is_plant(id) || is_leaves(id) })
                })) && (-1..6).all(|x| (-1..6).all(|z| (3..7).all(|h| { let id = w.get(BlockPos::new(c.x + x, y + h, c.z + z)); id == AIR || is_leaves(id) })));
                if ok { return Some(c) }
            }
        }
        None
    }

    /// Vira cabeça e corpo aos poucos (mouse de jogador, sem estalo) e anda.
    fn step(&mut self, w: &World, bl: &Blocks, mut keys: [bool; 256]) {
        use std::f32::consts::{PI, TAU};
        let err = (self.body.yaw - self.face[0] + PI).rem_euclid(TAU) - PI;
        self.face[0] += err.clamp(-0.5, 0.5);
        self.face[1] += (self.body.pitch - self.face[1]).clamp(-0.25, 0.25);
        (self.body.yaw, self.body.pitch) = (self.face[0], self.face[1]);
        // ainda virando muito: não sai andando de lado
        if err.abs() > 1.2 { keys[87] = false; if !self.body.wet { keys[32] = false } }
        self.body.tick_move(w, bl, &keys);
    }

    /// Folha no caminho: no corpo, sobre a cabeça (para pular) ou sob os pés (para descer).
    fn blocking_leaf(&self, w: &World) -> Option<BlockPos> {
        let p = self.body.pos;
        let c = *self.path.first()?;
        let y = (p[1] + 0.1).floor() as i32;
        let (dx, dz) = (c[0] as f32 + 0.5 - p[0], c[2] as f32 + 0.5 - p[2]);
        let d = dx.hypot(dz).max(1e-3);
        let own = [p[0].floor() as i32, p[2].floor() as i32];
        let mut cells = Vec::new();
        // à frente: as duas quinas da caixa e o centro
        for side in [-0.29, 0.0, 0.29] {
            let (x, z) = ((p[0] + (dx * 0.55 - dz * side) / d).floor() as i32, (p[2] + (dz * 0.55 + dx * side) / d).floor() as i32);
            for h in c[1].min(y)..=c[1].max(y) + 1 { cells.push(BlockPos::new(x, h, z)) }
        }
        for h in y..=y + 1 + (c[1] > y) as i32 { cells.push(BlockPos::new(own[0], h, own[1])) }
        if c[1] < y && own == [c[0], c[2]] { cells.push(BlockPos::new(own[0], y - 1, own[1])) }
        cells.into_iter().find(|&q| is_leaves(w.get(q)))
    }

    /// Levou um golpe vindo de `from`: é empurrada e encara quem bateu; no 3º seguido, foge.
    pub fn hit(&mut self, from: [f32; 3]) {
        let (dx, dz) = (self.body.pos[0] - from[0], self.body.pos[2] - from[2]);
        let d = dx.hypot(dz).max(1e-3);
        self.body.set_pose(0);
        self.body.vel = [dx / d * 0.4, 0.36, dz / d * 0.4];
        self.body.ground = false;
        self.hits = if self.calm == 0 { 1 } else { self.hits + 1 };
        (self.calm, self.stare) = (100, 30);
        if self.hits >= 3 {
            (self.hits, self.stare, self.flee) = (0, 0, 80);
            self.goal = [self.body.pos[0] + dx / d * 12.0, self.body.pos[2] + dz / d * 12.0];
        }
    }

    /// Recolheu `n` troncos do chão: viram tábuas.
    pub fn gain(&mut self, n: u8) { self.wood += n as u32 * PER_LOG; self.chase = 0 }

    /// Tronco caído mais perto e ao alcance.
    fn loot(&self) -> Option<[f32; 3]> {
        let p = self.body.pos;
        self.items.iter().copied()
            .filter(|i| (-3.0..2.3).contains(&(i[1] - p[1])) && !self.ignored.contains(&(i[0].floor() as i32, i[2].floor() as i32)))
            .min_by(|a, b| (a[0] - p[0]).hypot(a[2] - p[2]).total_cmp(&(b[0] - p[0]).hypot(b[2] - p[2])))
    }

    fn look_at(&mut self, q: BlockPos) {
        let p = self.body.pos;
        let (dx, dy, dz) = (q.x as f32 + 0.5 - p[0], q.y as f32 + 0.5 - p[1] - 1.62, q.z as f32 + 0.5 - p[2]);
        self.body.yaw = (-dx).atan2(dz);
        self.body.pitch = (-dy).atan2(dx.hypot(dz));
    }

    /// Olha para o bloco e bate até quebrar (como um jogador com a mão).
    fn punch(&mut self, w: &mut World, q: BlockPos) {
        self.look_at(q);
        self.working = true;
        self.digging += 1;
        if self.digging >= 6 { self.broke.push((q, w.get(q))); w.set(q, AIR); self.digging = 0 }
    }

    /// Anda até `goal` pelo caminho calculado; pula degraus e nada para não afundar.
    fn walk(&mut self, w: &mut World, bl: &Blocks, go: bool, reach: f32) {
        let mut keys = [false; 256];
        keys[32] = self.body.wet;
        // cumprimento: agacha e levanta, como jogador
        keys[16] = !go && !self.working && self.greet / 4 % 2 == 1;
        if go {
            let p = self.body.pos;
            self.path_age += 1;
            let lost = self.path.first().is_none_or(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) > 2.0);
            // só recalcula no chão ou na água: no ar a origem seria falsa
            if (self.body.ground || self.body.wet) && (self.goal != self.path_goal || lost || self.path_age > 40) {
                let start = [p[0].floor() as i32, (p[1] + 0.1).floor() as i32, p[2].floor() as i32];
                self.path = crate::path::find(w, bl, start, self.goal, reach);
                (self.path_goal, self.path_age) = (self.goal, 0);
            }
            if let Some(q) = self.blocking_leaf(w) {
                self.punch(w, q);
                self.stuck = 0;
                self.step(w, bl, keys);
                return;
            }
            // corta caminho em diagonal quando a reta está livre
            while self.path.len() > 1 && crate::path::straight(w, bl, p, self.path[1]) { self.path.remove(0); self.stuck = 0; }
            while self.path.first().is_some_and(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < 0.35 && (c[1] as f32 - p[1]).abs() < 1.1) {
                self.path.remove(0);
                self.stuck = 0;
            }
            let (tx, ty, tz) = self.path.first().map_or((self.goal[0], p[1], self.goal[1]), |c| (c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5));
            self.body.yaw = (p[0] - tx).atan2(tz - p[2]);
            keys[87] = true;
            keys[17] = (self.goal[0] - p[0]).hypot(self.goal[1] - p[2]) > 6.0;   // corre quando está longe
            // bem longe e no plano: corre pulando, como jogador
            keys[32] |= keys[17] && self.body.ground && ty <= p[1] + 0.1 && (self.goal[0] - p[0]).hypot(self.goal[1] - p[2]) > 10.0;
            self.body.pitch = 0.0;
            let moved = (p[0] - self.body.prev[0]).hypot(p[2] - self.body.prev[2]);
            keys[32] |= self.body.ground && (ty > p[1] + 0.6 || moved < 0.02);
        }
        self.step(w, bl, keys);
    }

    /// 1 tick. `taken` = terrenos das outras pessoas; `avoid` = pés do jogador (não construir em cima dele).
    pub fn tick(&mut self, w: &mut World, bl: &Blocks, taken: &[BlockPos], avoid: [f32; 3]) {
        self.timer += 1;
        self.working = false;
        let p = self.body.pos;
        let dist = |g: [f32; 2]| (g[0] - p[0]).hypot(g[1] - p[2]);
        let mut go = false;
        self.calm = self.calm.saturating_sub(1);
        if self.stare > 0 || self.flee > 0 {
            let flee = self.flee > 0;
            (self.stare, self.flee) = (self.stare.saturating_sub(1), self.flee.saturating_sub(1));
            if !flee {
                let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
                self.body.yaw = (-ax).atan2(az);
                self.body.pitch = (p[1] - avoid[1]).atan2(ax.hypot(az));
            }
            self.walk(w, bl, flee, 1.0);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // noite com casa pronta: entra pela porta e dorme; de manhã levanta
        let night = (13000..23000).contains(&(w.time % 24000));
        if let Some(c) = self.site.filter(|_| night && self.done()) {
            self.goal = [c.x as f32 + 2.5, c.z as f32 + 2.5];
            if self.body.pose == 0 {
                let inside = dist(self.goal) < 0.7;
                self.walk(w, bl, !inside, 0.3);
                if inside && self.body.ground { self.body.set_pose(4) }
            } else {
                self.body.tick_move(w, bl, &[false; 256]);
            }
            self.anim.tick(&self.body, false);
            return;
        }
        if self.body.pose != 0 { self.body.set_pose(0) }
        if self.site.is_none() && self.timer % 40 == 1 { self.site = self.find_site(w, bl, taken) }
        // folhas primeiro: uma a cada 3 ticks, parado onde cortou
        if let Some(&q) = self.crown.last() {
            self.working = true;
            if is_leaves(w.get(q)) { self.punch(w, q) } else { self.crown.pop(); }
            self.walk(w, bl, false, 0.8);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // fôlego entre uma árvore e outra: para e olha em volta
        if self.rest > 0 {
            self.rest -= 1;
            if self.rest % 20 == 10 {
                self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                self.glance = [self.face[0] + (self.rng % 25) as f32 * 0.1 - 1.2, 0.0];
                (self.body.yaw, self.body.pitch) = (self.glance[0], self.glance[1]);
            }
            self.walk(w, bl, false, 0.8);
            self.anim.tick(&self.body, false);
            return;
        }
        let need = (HOUSE - self.built) as u32;
        let loot = self.loot().filter(|_| !self.done() && self.wood < need && self.tree.is_none());
        if let Some(i) = loot {
            self.goal = [i[0], i[2]];
            go = true;
            self.chase += 1;
            if self.chase > 200 { self.ignored.push((i[0].floor() as i32, i[2].floor() as i32)); self.chase = 0 }
        } else if !self.done() && self.wood < need {
            if self.tree.is_none() && self.timer % 20 == 2 { self.tree = self.find_tree(w); (self.stuck, self.best, self.since) = (0, f32::MAX, self.timer) }
            if let Some(t) = self.tree {
                self.goal = [t.x as f32 + 0.5, t.z as f32 + 0.5];
                let d = dist(self.goal);
                if d > 2.0 {
                    go = true;
                    if d < self.best - 0.2 { (self.best, self.stuck) = (d, 0) } else { self.stuck += 1 }
                    if self.stuck > 100 || self.timer - self.since > 1200 { self.skip.push((t.x, t.z)); self.tree = None }   // não dá para chegar: tenta outra
                } else {
                    self.working = true;
                    self.body.yaw = (p[0] - self.goal[0]).atan2(self.goal[1] - p[2]);
                    // bate no tronco mais baixo até quebrar, olhando para ele
                    match (t.y..t.y + 12).map(|y| BlockPos::new(t.x, y, t.z)).find(|&q| is_log(w.get(q))) {
                        Some(q) => {
                            self.look_at(q);
                            self.digging += 1;
                            if self.digging >= 24 {
                                self.broke.push((q, w.get(q)));
                                w.set(q, AIR);
                                self.digging = 0;
                                if !(t.y..t.y + 12).any(|y| is_log(w.get(BlockPos::new(t.x, y, t.z)))) { self.crown = crown(w, t); self.tree = None; self.rest = 30 + self.rng % 30 }
                            }
                        }
                        None => self.tree = None,
                    }
                }
            }
        } else if let Some(c) = self.site.filter(|_| !self.done()) {
            let (q, id) = plan(c)[self.built];
            self.goal = stand(c, q);
            // chega perto; se o lugar estiver obstruído, desiste de chegar e coloca de onde está
            if dist(self.goal) > 1.2 && self.reaching < 160 { go = true; self.reaching += 1 }
            else {
                self.working = true;
                self.look_at(q);
                // limpa as folhas do terreno antes de levantar a casa
                if self.built == 0 {
                    for x in -1..6 { for z in -1..6 { for y in 0..7 {
                        let q = BlockPos::new(c.x + x, c.y + y, c.z + z);
                        if is_leaves(w.get(q)) { self.crown.push(q) }
                    } } }
                    if !self.crown.is_empty() { self.anim.tick(&self.body, true); return }
                }
                self.wait = self.wait.saturating_sub(1);
                if self.wait == 0 {
                    self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                    self.wait = 5 + self.rng % 6;
                    self.reaching = 0;
                    let inside = |f: [f32; 3]| (f[0] - q.x as f32 - 0.5).abs() < 0.8 && (f[2] - q.z as f32 - 0.5).abs() < 0.8 && f[1] < q.y as f32 + 1.0 && f[1] + 1.8 > q.y as f32;
                    if !inside(avoid) {
                        let there = w.get(q);
                        if there == AIR || is_plant(there) || is_leaves(there) { w.set(q, id); self.wood -= 1 }
                        self.built += 1;   // ocupado por outra coisa: fica como está
                    }
                }
            }
        }
        if self.done() || self.site.is_none() && self.wood >= need {
            // tempo livre: passeia perto de casa
            if self.timer % 100 == 0 {
                self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                let c = self.site.map_or([p[0], p[2]], |c| [c.x as f32 + 2.5, c.z as f32 - 3.0]);
                self.goal = [c[0] + (self.rng % 9) as f32 - 4.0, c[1] - (self.rng / 9 % 4) as f32];
            }
            go = dist(self.goal) > 0.8 && self.timer % 100 < 60;
            // jogador por perto: para, olha nos olhos e cumprimenta na chegada
            let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
            let near = ax.hypot(az) < 4.0 && (avoid[1] - p[1]).abs() < 3.0;
            if near && !self.near { self.greet = 16 }
            self.near = near;
            self.greet = self.greet.saturating_sub(1);
            if near {
                go = false;
                self.body.yaw = (-ax).atan2(az);
                self.body.pitch = (p[1] - avoid[1]).atan2(ax.hypot(az));
            } else if !go {
                // parado: olha em volta de tempos em tempos
                if self.timer % 45 == 0 {
                    self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                    self.glance = [self.face[0] + (self.rng % 25) as f32 * 0.1 - 1.2, (self.rng / 25 % 7) as f32 * 0.1 - 0.25];
                }
                if self.timer > 45 { (self.body.yaw, self.body.pitch) = (self.glance[0], self.glance[1]) }
            }
        }
        let reach = if loot.is_some() { 0.3 } else if !self.done() && self.wood < need { 1.9 } else { 0.8 };
        self.walk(w, bl, go, reach);
        self.anim.tick(&self.body, self.working);
    }
}
