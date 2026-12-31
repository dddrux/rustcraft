//! Sobrevivência 1.12.2: vida, queda, afogamento, regeneração, renascimento; HUD e rachaduras de quebra.
//! Fome: andar, pular e regenerar cansam; comer carne (botão direito) recupera.
use crate::{hud::quad, menu, player::Player, Game};
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{block::{boxes_in, is_plant, is_torch}, Blocks, World};

pub const MAX_HEALTH: i32 = 20;
pub const MAX_AIR: i32 = 300;
pub const MAX_FOOD: i32 = 20;
/// Pontos de fome que o item recupera (None = não é comida). Assado vale mais que cru.
/// Duração de uma refeição (1,6 s).
const EAT_TICKS: u8 = 32;

pub fn food_value(id: u16) -> Option<i32> {
    use rc_world::block::{COOKED_CHICKEN, CUTS_N, MEAT0, RAW_CHICKEN};
    match id {
        rc_world::block::BREAD => Some(5),
        rc_world::block::BEETROOT | rc_world::block::POTATO => Some(1),
        rc_world::block::CARROT => Some(3),
        RAW_CHICKEN => Some(2),
        COOKED_CHICKEN => Some(6),
        i if (MEAT0..MEAT0 + CUTS_N).contains(&i) => Some(3),
        i if (MEAT0 + CUTS_N..MEAT0 + 2 * CUTS_N).contains(&i) => Some(8),
        rc_world::block::MUTTON => Some(3),
        rc_world::block::COOKED_MUTTON => Some(8),
        rc_world::block::HORSE_MEAT => Some(3),
        rc_world::block::COOKED_HORSE => Some(8),
        rc_world::block::CAVY_MEAT => Some(2),
        rc_world::block::COOKED_CAVY => Some(5),
        rc_world::block::DUCK_MEAT => Some(2),
        rc_world::block::RAW_FISH => Some(2),
        rc_world::block::COOKED_FISH => Some(5),
        rc_world::block::SEAWEED => Some(1),
        rc_world::block::COOKED_DUCK => Some(6),
        _ => None,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Vitals { pub health: i32, pub air: i32, pub fall: f32, pub hurt: u8, pub food: i32, /// postos da árvore de melhorias (ver `progress`)
    pub perk: [u8; 5], pub tired: f32, pub xp: u32, pub mana: u8, regen: u8, /// fração de dano que a armadura segurou e ainda não virou meio coração
    soak: f32 }
impl Default for Vitals { fn default() -> Self { Self { health: MAX_HEALTH, air: MAX_AIR, fall: 0.0, hurt: 0, food: MAX_FOOD, perk: [0; 5], tired: 0.0, xp: 0, mana: 20, regen: 0, soak: 0.0 } } }

impl Player {
    /// Magia simples: 10 de mana curam 2 corações.
    pub fn heal_spell(&mut self) -> bool {
        if self.creative || self.vit.mana < 10 || self.vit.health >= MAX_HEALTH { return false }
        self.vit.mana -= 10;
        self.vit.health = (self.vit.health + 4).min(MAX_HEALTH);
        true
    }
    /// Magia de impulso: 6 de mana dão um salto alto (só do chão).
    pub fn leap_spell(&mut self) -> bool {
        if self.creative || self.vit.mana < 6 || !self.ground { return false }
        self.vit.mana -= 6;
        self.vel[1] = 0.65;
        self.ground = false;
        true
    }
    /// Magia de investida: 5 de mana lançam o jogador para a frente.
    pub fn dash_spell(&mut self) -> bool {
        if self.creative || self.vit.mana < 5 || self.climb.is_some() { return false }
        self.vit.mana -= 5;
        self.vel = [-self.yaw.sin() * 1.1, 0.25, self.yaw.cos() * 1.1];
        self.ground = false;
        true
    }
    /// Magia de colheita: 5 de mana fazem a plantação 3x3 mirada avançar um estágio.
    pub fn harvest_spell(&mut self, w: &mut rc_world::World) -> bool {
        use rc_world::block::{is_crop, is_ripe};
        if self.creative || self.vit.mana < 5 { return false }
        let Some(h) = self.target(w) else { return false };
        // mirando no chão, vale a camada de cima
        let y = if is_crop(w.get(h.pos)) { h.pos.y } else { h.pos.y + 1 };
        let mut any = false;
        for x in -1..=1 { for z in -1..=1 {
            let p = rc_core::BlockPos::new(h.pos.x + x, y, h.pos.z + z);
            let id = w.get(p);
            if is_crop(id) && !is_ripe(id) { w.set(p, id + 1); any = true }
        } }
        if any { self.vit.mana -= 5 }
        any
    }
    /// Magia de luz: 3 de mana acendem uma tocha na face mirada.
    pub fn light_spell(&mut self, w: &mut rc_world::World) -> bool {
        use rc_world::block::{AIR, TORCH};
        if self.creative || self.vit.mana < 3 { return false }
        let Some(h) = self.target(w) else { return false };
        let under = w.get(rc_core::BlockPos { y: h.prev.y - 1, ..h.prev });
        if w.get(h.prev) != AIR || !rc_world::block::vanilla().get(under).opaque { return false }
        w.set(h.prev, TORCH);
        self.vit.mana -= 3;
        true
    }
    /// Magia de fôlego: 4 de mana devolvem todo o ar debaixo d'água.
    pub fn breath_spell(&mut self) -> bool {
        if self.creative || self.vit.mana < 4 || self.vit.air >= MAX_AIR { return false }
        self.vit.mana -= 4;
        self.vit.air = MAX_AIR;
        true
    }
    /// (defesa, resistência) das peças vestidas, com os valores do 1.12.2.
    pub fn armor(&self) -> (i32, i32) {
        use rc_world::block::armor_of;
        const DEF: [[i32; 4]; 4] = [[2, 6, 5, 2], [2, 5, 3, 1], [3, 8, 6, 3], [1, 3, 2, 1]];
        (0..4).map(|k| self.hotbar.inv.s[crate::inv::ARMOR + k].id).filter_map(armor_of).fold((0, 0), |(d, t), (m, p)| {
            (d + DEF[m][p], t + if m == 2 { 2 } else { 0 })
        })
    }
    /// Golpe, explosão, fogo, raio: a armadura segura parte.
    pub fn damage(&mut self, n: i32) {
        if n <= 0 || self.creative { return }
        let (def, tough) = self.armor();
        let (n, def) = (n as f32, def as f32);
        let cut = (def - n / (2.0 + tough as f32 / 4.0)).max(def / 5.0).min(20.0) / 25.0;
        let total = self.vit.soak + n * (1.0 - cut) * (1.0 - 0.08 * self.vit.perk[0] as f32);
        let whole = (total + 1e-3).floor();
        self.vit.soak = (total - whole).max(0.0);
        self.damage_raw(whole as i32);
        let cost = (n / 4.0).max(1.0) as u16;
        for k in 0..4 { self.wear_slot(crate::inv::ARMOR + k, cost) }
    }
    /// Gasta `cost` usos do item no slot; ao chegar no limite ele quebra.
    pub fn wear_slot(&mut self, i: usize, cost: u16) {
        if self.creative { return }
        let st = &mut self.hotbar.inv.s[i];
        let max = rc_world::block::max_wear(st.id);
        if max == 0 || st.is_empty() { return }
        st.wear = st.wear.saturating_add(cost);
        if st.wear >= max { *st = Default::default(); self.hotbar.sync() }
    }
    /// Desgaste da ferramenta na mão.
    pub fn wear_held(&mut self, cost: u16) {
        // isqueiro e vara só gastam no próprio uso (`wear_slot` direto), não ao bater ou cavar
        if !matches!(self.hotbar.held(), rc_world::block::FLINT_STEEL | rc_world::block::FISHING_ROD) { self.wear_slot(self.hotbar.sel, cost) }
    }
    /// Queda, afogamento e fome ignoram a armadura.
    pub fn damage_raw(&mut self, n: i32) { if !self.creative && n > 0 { self.vit.health = (self.vit.health - n).max(0); self.vit.hurt = 10 } }
    /// 1 tick, depois do movimento.
    pub fn tick_vitals(&mut self, w: &World) {
        self.vit.hurt = self.vit.hurt.saturating_sub(1);
        if self.creative { self.vit.fall = 0.0; self.vit.air = MAX_AIR; return }
        // queda: dano = blocos caídos - 3; água amortece
        if self.wet || self.flying || self.in_water(w) { self.vit.fall = 0.0 }
        else if self.ground { let d = (self.vit.fall - 3.0 - self.vit.perk[3] as f32 - 1e-3).ceil() as i32; self.vit.fall = 0.0; self.damage_raw(d) }
        else { self.vit.fall += (self.prev[1] - self.pos[1]).max(0.0) }
        // ar: 15 s; depois 2 de dano por segundo
        if Player::submerged(w, [self.pos[0], self.pos[1] + self.eye_h(), self.pos[2]]) {
            self.vit.air -= 1;
            if self.vit.air <= -20 { self.vit.air = 0; self.damage_raw(2) }
        } else { self.vit.air = MAX_AIR }
        let before = self.vit.tired;
        // cansaço: 4 pontos = 1 de fome (andar 200 blocos ≈ 1 ponto; regenerar 1 de vida = 1 ponto)
        self.vit.tired += (self.pos[0] - self.prev[0]).hypot(self.pos[2] - self.prev[2]).min(1.0) * 0.02 + 0.001;
        if !self.ground && !self.wet && !self.flying && self.vit.fall == 0.0 && self.pos[1] > self.prev[1] + 0.3 { self.vit.tired += 0.1 }   // começo do pulo
        self.vit.tired -= (self.vit.tired - before) * 0.15 * self.vit.perk[2] as f32;
        while self.vit.tired >= 4.0 { self.vit.tired -= 4.0; self.vit.food = (self.vit.food - 1).max(0) }
        // a cada 4 s: regenera se alimentado; sem comida perde vida até sobrar meio coração
        // magma: queima quem pisa sem agachar
        let under = rc_core::BlockPos::new(self.pos[0].floor() as i32, (self.pos[1] - 0.1).floor() as i32, self.pos[2].floor() as i32);
        if self.ground && !self.sneak && self.vit.regen % 20 == 0 && w.get(under) == rc_world::block::MAGMA { self.damage(1) }
        // fogo: 1 de dano a cada meio segundo encostado (pés ou cabeça)
        let [x, y, z] = self.pos.map(|v| v.floor() as i32);
        if self.vit.regen % 10 == 0 && (0..2).any(|k| w.get(rc_core::BlockPos::new(x, y + k, z)) == rc_world::block::FIRE) { self.damage(1) }
        self.vit.regen += 1;
        if self.vit.regen % 40 == 0 { self.vit.mana = (self.vit.mana + 1).min(20) }
        if self.vit.regen >= 80 {
            self.vit.regen = 0;
            if self.vit.food >= 18 && self.vit.health < MAX_HEALTH { self.vit.health += 1; self.vit.tired += 4.0 }
            else if self.vit.food == 0 && self.vit.health > 1 { self.damage_raw(1) }
        }
    }
}

impl Game {
    /// Morreu: solta tudo onde caiu e abre a tela de morte.
    pub(crate) fn check_death(&mut self) {
        if self.player.vit.health > 0 || self.menu == menu::DEAD { return }
        self.close_furnace(); self.close_chest();   // o que está no baú/fornalha fica lá
        self.menu = menu::DEAD; self.inv_open = false; self.chat.open = false; self.attack = false;
        let p = self.player.pos;
        let mut inv = std::mem::take(&mut self.player.hotbar.inv);
        self.player.hotbar.sync();
        inv.s[crate::inv::OUT] = Default::default();
        for (k, st) in inv.s.iter().chain([&inv.cursor, &inv.off]).filter(|s| !s.is_empty()).enumerate() {
            let a = k as f32 * 2.4;
            self.spawn_worn(st.id, [p[0], p[1] + 1.0, p[2]], [a.cos() * 0.12, a.sin() * 0.12], 40, st.n, st.wear);
        }
    }
    /// Come o item da mão. false = não é comida ou não há fome.
    fn can_eat(&self) -> bool {
        !self.player.creative && self.player.vit.food < MAX_FOOD && food_value(self.player.hotbar.held()).is_some()
    }
    /// Botão direito apertado com comida na mão: começa a mastigar.
    pub(crate) fn start_eating(&mut self) -> bool {
        if !self.can_eat() { return false }
        (self.anim.eat_t, self.anim.eat_id) = (1, self.player.hotbar.held());
        true
    }
    /// 1 tick segurando o botão: mordidas com migalhas e som; come no tick 32 (vanilla).
    pub(crate) fn tick_eating(&mut self) {
        if self.anim.eat_t == 0 { return }
        if !self.grab || self.inv_open || self.menu != 0 || self.anim.eat_id != self.player.hotbar.held() || !self.can_eat() { self.anim.eat_t = 0; return }
        self.anim.eat_t += 1;
        let t = self.anim.eat_t;
        if t >= EAT_TICKS { self.eat(); self.anim.eat_t = 0 }
        if t >= 6 && t % 4 == 0 {
            let (e, d) = (self.player.eye(), self.player.dir());
            let at = [e[0] + d[0] * 0.4, e[1] + d[1] * 0.4 - 0.25, e[2] + d[2] * 0.4];
            for i in 0..5u32 {
                let k = (i * 7 + t as u32 * 13) % 11;
                let v = [(k as f32 - 5.0) * 0.008, 0.03 + i as f32 * 0.008, ((k * 3 % 11) as f32 - 5.0) * 0.008];
                self.particle(at, v, 8, [0xC89050FF, 0x8A5A2AFF][i as usize % 2], 0.02, 0.02);
            }
            if let Some(s) = &self.sounds { s.block(rc_world::block::LEAVES, crate::sound::Kind::Dig, None) }
        }
    }
    pub fn eat(&mut self) -> bool {
        if !self.can_eat() { return false }
        let Some(v) = food_value(self.player.hotbar.held()) else { return false };
        self.player.vit.food = (self.player.vit.food + v).min(MAX_FOOD);
        self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync();
        true
    }
    /// Volta ao ponto inicial com a vida cheia.
    pub fn respawn(&mut self) {
        self.world.stream(self.seed, rc_core::ChunkPos { x: 0, z: 0 }, 2, 64);
        let top = (0..256).rev().find(|&y| self.world.get(BlockPos::new(0, y, 0)) != 0).unwrap_or(80);
        let mut p = [0.5, top as f32 + 1.0, 0.5];
        if let Some(b) = self.prog.spawn {
            self.world.stream(self.seed, rc_core::ChunkPos { x: b.x >> 4, z: b.z >> 4 }, 2, 64);
            if crate::progress::is_sofa(self.world.get(b)) { p = [b.x as f32 + 0.5, b.y as f32 + 1.0, b.z as f32 + 0.5] }
        }
        self.player.pos = p; self.player.prev = p; self.player.cam = p; self.player.vel = [0.0; 3]; self.player.climb = None; self.player.vit = Default::default();
        self.anim = crate::anim::Anim::new(&self.player);
        self.menu = 0;
    }
}

/// Máscaras 9x9 (bit 8 = coluna da esquerda).
const HEART: [u16; 9] = [0b000000000, 0b011000110, 0b111101111, 0b111111111, 0b111111111, 0b011111110, 0b001111100, 0b000111000, 0b000010000];
const BUBBLE: [u16; 9] = [0, 0b000111000, 0b001000100, 0b010100010, 0b010000010, 0b010000010, 0b001000100, 0b000111000, 0];
/// Coxinha em camadas: contorno, carne, brilho e osso.
const FOOD: [[u16; 9]; 4] = [
    [0b000111100, 0b001111110, 0b011111111, 0b011111111, 0b011111111, 0b001111110, 0b011111100, 0b110100000, 0b111000000],
    [0, 0b000111100, 0b001111110, 0b001111110, 0b001111110, 0b000111100, 0, 0, 0],
    [0, 0, 0b000001100, 0b000000100, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0b001000000, 0b010000000, 0],
];
const SHIELD: [u16; 9] = [0b111111111, 0b111111111, 0b111111111, 0b111111111, 0b111111111, 0b011111110, 0b001111100, 0b000111000, 0b000010000];
const SHINE: [u16; 9] = [0, 0, 0b001000000, 0, 0, 0, 0, 0, 0];
fn mask(b: &mut Batch, x: f32, y: f32, s: f32, m: &[u16; 9], cols: u32, c: u32) {
    for (j, row) in m.iter().enumerate() { for i in 0..cols { if row >> (8 - i) & 1 != 0 { let (a, d) = (x + i as f32 * s, y + j as f32 * s); quad(b, a, d, a + s, d + s, c) } } }
}
/// Nível e fração da barra para o total de pontos (curva do 1.12.2).
pub fn xp_level(mut xp: u32) -> (u32, f32) {
    let mut l = 0;
    loop {
        let need = if l < 16 { 2 * l + 7 } else if l < 31 { 5 * l - 38 } else { 9 * l - 158 };
        if xp < need { return (l, xp as f32 / need as f32) }
        xp -= need; l += 1;
    }
}
/// Algarismos 3x5 (bit 14 = canto superior esquerdo).
const DIGITS: [u16; 10] = [0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71111, 0o75757, 0o75717];
fn number(b: &mut Batch, cx: f32, y: f32, s: f32, n: u32, c: u32) {
    let t = n.to_string();
    let x0 = cx - (t.len() * 4 - 1) as f32 * s / 2.0;
    for (k, d) in t.bytes().enumerate() {
        for i in 0..15 {
            if DIGITS[(d - b'0') as usize] >> (14 - i) & 1 == 0 { continue }
            let (x, y) = (x0 + (k * 4 + i % 3) as f32 * s, y + (i / 3) as f32 * s);
            quad(b, x, y, x + s, y + s, c);
        }
    }
}
/// Corações, fome, bolhas e barra de XP sobre a hotbar, nas posições do vanilla.
pub fn hud(w: u32, h: u32, v: &Vitals, armor: i32, ticks: u64) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = rc_core::settings::gui_scale(h);
    let (x0, x1, base) = (w as f32 / 2.0 - 91.0 * s, w as f32 / 2.0 + 91.0 * s, h as f32 - 24.0 * s);
    quad(&mut b, x0, base - 7.0 * s, x1, base - 2.0 * s, 0x000000C0);   // barra de XP
    quad(&mut b, x0 + s, base - 6.0 * s, x1 - s, base - 3.0 * s, 0x2A3A18FF);
    let (level, frac) = xp_level(v.xp);
    if frac > 0.0 { quad(&mut b, x0 + s, base - 6.0 * s, x0 + s + (x1 - x0 - 2.0 * s) * frac, base - 3.0 * s, 0x80FF20FF) }
    if level > 0 {
        let (cx, ny) = (w as f32 / 2.0, base - 13.0 * s);
        number(&mut b, cx + s, ny + s, s, level, 0x000000FF);
        number(&mut b, cx, ny, s, level, 0x80FF20FF);
    }
    // mana: linha azul logo acima da barra de XP
    quad(&mut b, x0, base - 8.0 * s, x0 + (x1 - x0) * v.mana as f32 / 20.0, base - 7.0 * s, 0x3C78FFFF);
    let y = base - 17.0 * s;
    let flash = v.hurt > 0 && v.hurt / 3 % 2 == 1;
    // armadura: 10 escudos acima dos corações (cada um vale 2 pontos)
    if armor > 0 { for i in 0..10 {
        let x = x0 + (i * 8) as f32 * s;
        mask(&mut b, x, y - 10.0 * s, s, &SHIELD, 9, 0x20242CFF);
        let fill = armor - i * 2;
        if fill > 0 { mask(&mut b, x, y - 10.0 * s, s, &SHIELD.map(|r| r & (r << 1) & (r >> 1)), if fill == 1 { 5 } else { 9 }, 0xD0D6E0FF) }
    } }
    for i in 0..10 {
        let x = x0 + (i * 8) as f32 * s;
        let shake = if v.health <= 4 && (ticks / 2 + i as u64 * 7) % 3 == 0 { s } else { 0.0 };
        mask(&mut b, x, y + shake, s, &HEART, 9, if flash { 0xFFFFFFFF } else { 0x200808FF });
        let fill = v.health - i * 2;
        if fill > 0 { mask(&mut b, x, y + shake, s, &HEART.map(|r| r & (r << 1) & (r >> 1)), if fill == 1 { 5 } else { 9 }, 0xE0201CFF); mask(&mut b, x, y + shake, s, &SHINE, 9, 0xFFA8A0FF) }
        let (fx, fill) = (x1 - ((i * 8) as f32 + 9.0) * s, v.food - i * 2);
        mask(&mut b, fx, y, s, &FOOD[0], 9, 0x241408FF);
        if fill > 0 { for (m, c) in FOOD.iter().zip([0x241408FF, 0xA85A24FF, 0xE89A50FF, 0xF0E6D0FF]) { mask(&mut b, fx, y, s, m, if fill == 1 { 5 } else { 9 }, c) } }
    }
    if v.air < MAX_AIR {
        for i in 0..(v.air.max(0) + 29) / 30 { mask(&mut b, x1 - ((i * 8) as f32 + 9.0) * s, y - 10.0 * s, s, &BUBBLE, 9, 0x7FC4FFFF) }
    }
    if v.hurt > 0 { quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0xA0000000 | v.hurt as u32 * 8) }
    b
}

/// Rachaduras pintadas nos texels do próprio bloco mirado (só onde a textura existe, na forma real dele);
/// `k` = progresso 0..1 em 10 estágios.
pub fn crack(w: &World, bl: &Blocks, p: BlockPos, k: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let stage = (k * 10.0) as i32 + 1;
    let mut px = [false; 256];
    for branch in 0..7u32 {
        let (mut x, mut y, mut h) = (8i32, 8i32, branch.wrapping_mul(2_654_435_761) | 1);
        let dir = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (1, -1)][branch as usize];
        for _ in 0..stage.min(10) {
            h ^= h << 13; h ^= h >> 17; h ^= h << 5;
            if h & 1 == 0 { x += dir.0 } else { y += dir.1 }
            if h & 6 == 0 { x += dir.0; y += dir.1 }
            if (0..16).contains(&x) && (0..16).contains(&y) { px[(y * 16 + x) as usize] = true }
        }
    }
    let id = w.get(p);
    let o = [p.x as f32, p.y as f32, p.z as f32];
    let tile = atlas::tile(bl.get(id).tex, 0);
    if tile == 0 { return b }
    let tex = &atlas::pixels()[(tile as usize - 1) * atlas::STRIDE..][..256];
    // uma face (4 cantos + uv, 256 = textura inteira): leva cada texel rachado e visível até a posição nela
    let mut face = |q: [[f32; 3]; 4], uv: [[u16; 2]; 4], out: &[f32]| {
        let d = |i: usize| [0, 1, 2].map(|a| q[i][a] - q[0][a]);
        let t = |i: usize| [0, 1].map(|a| uv[i][a] as f32 - uv[0][a] as f32);
        let (e1, e3, t1, t3) = (d(1), d(3), t(1), t(3));
        let det = t1[0] * t3[1] - t3[0] * t1[1];
        if det == 0.0 { return }
        let n = [e1[1] * e3[2] - e1[2] * e3[1], e1[2] * e3[0] - e1[0] * e3[2], e1[0] * e3[1] - e1[1] * e3[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        let lo = [0, 1].map(|a| uv.iter().map(|c| c[a]).min().unwrap_or(0) as f32);
        let hi = [0, 1].map(|a| uv.iter().map(|c| c[a]).max().unwrap_or(0) as f32);
        for i in (0..256).filter(|&i| px[i] && tex[i] >> 24 != 0) {
            let (x0, y0) = (((i % 16) as f32 * 16.0).max(lo[0]), ((i / 16) as f32 * 16.0).max(lo[1]));
            let (x1, y1) = (((i % 16 + 1) as f32 * 16.0).min(hi[0]), ((i / 16 + 1) as f32 * 16.0).min(hi[1]));
            if x0 >= x1 || y0 >= y1 { continue }   // texel fora desta face
            for &side in out {
                let base = b.vertices.len() as u32;
                for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                    let (du, dv) = (x - uv[0][0] as f32, y - uv[0][1] as f32);
                    let (s, r) = ((du * t3[1] - t3[0] * dv) / det, (t1[0] * dv - du * t1[1]) / det);
                    let pos = [0, 1, 2].map(|a| q[0][a] + e1[a] * s + e3[a] * r + n[a] / len * side * 0.002);
                    b.vertices.push(Vertex { pos, uv: [0, 0], rgba: 0x00000090, tile: 0 });
                }
                b.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3, base, base + 2, base + 1, base, base + 3, base + 2]);
            }
        }
    };
    if is_plant(id) {
        for (a, c) in [(0.15, 0.85), (0.85, 0.15)] {
            let q = [(0.15, 0.0, a), (0.85, 0.0, c), (0.85, 1.0, c), (0.15, 1.0, a)].map(|(x, y, z)| [o[0] + x, o[1] + y, o[2] + z]);
            face(q, [[4, 252], [252, 252], [252, 4], [4, 4]], &[1.0, -1.0]);
        }
    } else if is_torch(id) {
        for (q, uv) in crate::mesh::torch_quads(id, o) { face(q, uv, &[1.0, -1.0]) }
    } else {
        let (bx, n) = boxes_in(id, |dx, dz| w.get(BlockPos::new(p.x + dx, p.y, p.z + dz)));
        for bb in &bx[..n] {
            for a in 0..3usize { for s in [-1.0f32, 1.0] {
                let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                let plane = bb[a + if s > 0.0 { 3 } else { 0 }];
                let mut uv = [[0u16; 2]; 4];
                let mut q = [[0.0f32; 3]; 4];
                for (i, (du, dv)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                    let mut c = [0.0f32; 3];
                    c[a] = plane; c[u] = bb[u + du * 3]; c[v] = bb[v + dv * 3];
                    let (tx, ty) = match a { 0 => (if s > 0.0 { 1.0 - c[2] } else { c[2] }, 1.0 - c[1]), 1 => (c[0], c[2]), _ => (if s > 0.0 { c[0] } else { 1.0 - c[0] }, 1.0 - c[1]) };
                    uv[i] = [(tx * 256.0) as u16, (ty * 256.0) as u16];
                    q[i] = [o[0] + c[0], o[1] + c[1], o[2] + c[2]];
                }
                face(q, uv, &[s]);   // normal (u x v) aponta para +a: `s` leva para fora
            } }
        }
    }
    b
}

#[cfg(test)]
mod xp_tests {
    #[test] fn levels() {
        assert_eq!(super::xp_level(0), (0, 0.0));
        assert_eq!(super::xp_level(7), (1, 0.0));
        assert_eq!(super::xp_level(352).0, 16);
    }
}
