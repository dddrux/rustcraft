//! Pessoas vivas: a civilização aqui não morreu. Cortam árvores, juntam tábuas, erguem uma casa e ficam por perto.
//! Usam a física, o corpo e as animações do jogador. Ainda não são salvas no mundo (as casas sim).
use crate::{anim::Anim, player::Player, skin::Skin, skingen};
use rc_core::BlockPos;
use rc_world::{block::*, Blocks, World};

/// Tábuas de uma casa 5×5 com porta; cada tronco rende 4.
pub const HOUSE: usize = 71;
const PER_LOG: u32 = 4;

/// Blocos da casa a partir do canto `c` (1º espaço livre acima do chão), na ordem de construção.
pub fn plan(c: BlockPos) -> Vec<BlockPos> {
    let mut v = Vec::with_capacity(HOUSE);
    for y in 0..3 { for z in 0..5 { for x in 0..5 {
        let wall = x == 0 || x == 4 || z == 0 || z == 4;
        if wall && !(x == 2 && z == 0 && y < 2) { v.push(BlockPos::new(c.x + x, c.y + y, c.z + z)) }
    } } }
    for z in 0..5 { for x in 0..5 { v.push(BlockPos::new(c.x + x, c.y + 3, c.z + z)) } }
    v
}

pub struct Person {
    pub body: Player, pub anim: Anim, pub skin: &'static Skin,
    pub wood: u32, pub site: Option<BlockPos>, pub built: usize,
    tree: Option<BlockPos>, skip: Vec<(i32, i32)>, timer: u32, stuck: u32, best: f32, rng: u32, goal: [f32; 2], pub working: bool,
    path: Vec<[i32; 3]>, path_goal: [f32; 2], path_age: u32,
}

impl Person {
    pub fn new(pos: [f32; 3], female: bool, seed: u32) -> Self {
        let mut body = Player::default();
        (body.pos, body.prev, body.cam) = (pos, pos, pos);
        let skin = Box::leak(Box::new(Skin::from_pixels(skingen::generate(female, seed))));
        let anim = Anim::new(&body);
        Self { body, anim, skin, wood: 0, site: None, built: 0, tree: None, skip: vec![], timer: 0, stuck: 0, best: f32::MAX, rng: seed | 1, goal: [pos[0], pos[2]], working: false, path: vec![], path_goal: [f32::MAX; 2], path_age: 0 }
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
                if taken.iter().any(|t| (t.x - c.x).abs() < 7 && (t.z - c.z).abs() < 7) { continue }
                // inclui a fileira em frente à porta (z = -1)
                let ok = (-1..5).all(|z| (0..5).all(|x| {
                    let ground = w.get(BlockPos::new(c.x + x, y - 1, c.z + z));
                    bl.get(ground).opaque && !is_log(ground) && !is_planks(ground) && (0..4).all(|h| { let id = w.get(BlockPos::new(c.x + x, y + h, c.z + z)); id == AIR || is_plant(id) })
                }));
                if ok { return Some(c) }
            }
        }
        None
    }

    /// Anda até `goal` pelo caminho calculado; pula degraus e nada para não afundar.
    fn walk(&mut self, w: &World, bl: &Blocks, go: bool, reach: f32) {
        let mut keys = [false; 256];
        keys[32] = self.body.wet;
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
            while self.path.first().is_some_and(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < 0.35 && (c[1] as f32 - p[1]).abs() < 1.1) {
                self.path.remove(0);
                self.stuck = 0;
            }
            let (tx, ty, tz) = self.path.first().map_or((self.goal[0], p[1], self.goal[1]), |c| (c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5));
            self.body.yaw = (p[0] - tx).atan2(tz - p[2]);
            keys[87] = true;
            let moved = (p[0] - self.body.prev[0]).hypot(p[2] - self.body.prev[2]);
            keys[32] |= self.body.ground && (ty > p[1] + 0.6 || moved < 0.02);
        }
        self.body.tick_move(w, bl, &keys);
    }

    /// 1 tick. `taken` = terrenos das outras pessoas; `avoid` = pés do jogador (não construir em cima dele).
    pub fn tick(&mut self, w: &mut World, bl: &Blocks, taken: &[BlockPos], avoid: [f32; 3]) {
        self.timer += 1;
        self.working = false;
        let p = self.body.pos;
        let dist = |g: [f32; 2]| (g[0] - p[0]).hypot(g[1] - p[2]);
        let mut go = false;
        if self.site.is_none() && self.timer % 40 == 1 { self.site = self.find_site(w, bl, taken) }
        let need = (HOUSE - self.built) as u32;
        if !self.done() && self.wood < need {
            if self.tree.is_none() && self.timer % 20 == 2 { self.tree = self.find_tree(w); (self.stuck, self.best) = (0, f32::MAX) }
            if let Some(t) = self.tree {
                self.goal = [t.x as f32 + 0.5, t.z as f32 + 0.5];
                let d = dist(self.goal);
                if d > 2.0 {
                    go = true;
                    if d < self.best - 0.2 { (self.best, self.stuck) = (d, 0) } else { self.stuck += 1 }
                    if self.stuck > 100 || self.path_age > 600 { self.skip.push((t.x, t.z)); self.tree = None }   // não dá para chegar: tenta outra
                } else {
                    self.working = true;
                    self.body.yaw = (p[0] - self.goal[0]).atan2(self.goal[1] - p[2]);
                    if self.timer % 20 == 0 {
                        // o tronco mais baixo ainda de pé nesta coluna
                        match (t.y..t.y + 12).map(|y| BlockPos::new(t.x, y, t.z)).find(|&q| is_log(w.get(q))) {
                            Some(q) => { w.set(q, AIR); self.wood += PER_LOG }
                            None => self.tree = None,
                        }
                    }
                }
            }
        } else if let Some(c) = self.site.filter(|_| !self.done()) {
            self.goal = [c.x as f32 + 2.5, c.z as f32 - 0.5];   // em frente à porta
            if dist(self.goal) > 1.0 { go = true }
            else {
                self.working = true;
                self.body.yaw = 0.0;
                if self.timer % 6 == 0 {
                    let q = plan(c)[self.built];
                    let inside = |f: [f32; 3]| (f[0] - q.x as f32 - 0.5).abs() < 0.8 && (f[2] - q.z as f32 - 0.5).abs() < 0.8 && f[1] < q.y as f32 + 1.0 && f[1] + 1.8 > q.y as f32;
                    if !inside(avoid) {
                        let there = w.get(q);
                        if there == AIR || is_plant(there) { w.set(q, PLANKS); self.wood -= 1 }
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
            // jogador por perto: para e olha para ele
            let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
            if ax.hypot(az) < 4.0 && (avoid[1] - p[1]).abs() < 3.0 {
                go = false;
                self.body.yaw = (-ax).atan2(az);
            }
        }
        let reach = if !self.done() && self.wood < need { 1.9 } else { 0.8 };
        self.walk(w, bl, go, reach);
        self.anim.tick(&self.body, self.working);
    }
}
