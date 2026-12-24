//! Sobrevivência 1.12.2: vida, queda, afogamento, regeneração, renascimento; HUD e rachaduras de quebra.
//! Fome: andar, pular e regenerar cansam; comer carne (botão direito) recupera.
use crate::{hud::quad, menu, player::Player, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline, Vertex};
use rc_world::World;

pub const MAX_HEALTH: i32 = 20;
pub const MAX_AIR: i32 = 300;
pub const MAX_FOOD: i32 = 20;
/// Pontos de fome que o item recupera (None = não é comida). Assado vale mais que cru.
pub fn food_value(id: u16) -> Option<i32> {
    use rc_world::block::{COOKED_CHICKEN, CUTS_N, MEAT0, RAW_CHICKEN};
    match id {
        RAW_CHICKEN => Some(2),
        COOKED_CHICKEN => Some(6),
        i if (MEAT0..MEAT0 + CUTS_N).contains(&i) => Some(3),
        i if (MEAT0 + CUTS_N..MEAT0 + 2 * CUTS_N).contains(&i) => Some(8),
        rc_world::block::MUTTON => Some(3),
        rc_world::block::COOKED_MUTTON => Some(8),
        rc_world::block::CAVY_MEAT => Some(2),
        rc_world::block::COOKED_CAVY => Some(5),
        _ => None,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Vitals { pub health: i32, pub air: i32, pub fall: f32, pub hurt: u8, pub food: i32, pub tired: f32, pub xp: u32, regen: u8 }
impl Default for Vitals { fn default() -> Self { Self { health: MAX_HEALTH, air: MAX_AIR, fall: 0.0, hurt: 0, food: MAX_FOOD, tired: 0.0, xp: 0, regen: 0 } } }

impl Player {
    pub fn damage(&mut self, n: i32) { if !self.creative && n > 0 { self.vit.health = (self.vit.health - n).max(0); self.vit.hurt = 10 } }
    /// 1 tick, depois do movimento.
    pub fn tick_vitals(&mut self, w: &World) {
        self.vit.hurt = self.vit.hurt.saturating_sub(1);
        if self.creative { self.vit.fall = 0.0; self.vit.air = MAX_AIR; return }
        // queda: dano = blocos caídos - 3; água amortece
        if self.wet || self.flying { self.vit.fall = 0.0 }
        else if self.ground { let d = (self.vit.fall - 3.0 - 1e-3).ceil() as i32; self.vit.fall = 0.0; self.damage(d) }
        else { self.vit.fall += (self.prev[1] - self.pos[1]).max(0.0) }
        // ar: 15 s; depois 2 de dano por segundo
        if Player::submerged(w, [self.pos[0], self.pos[1] + self.eye_h(), self.pos[2]]) {
            self.vit.air -= 1;
            if self.vit.air <= -20 { self.vit.air = 0; self.damage(2) }
        } else { self.vit.air = MAX_AIR }
        // cansaço: 4 pontos = 1 de fome (andar 200 blocos ≈ 1 ponto; regenerar 1 de vida = 1 ponto)
        self.vit.tired += (self.pos[0] - self.prev[0]).hypot(self.pos[2] - self.prev[2]).min(1.0) * 0.02 + 0.001;
        if !self.ground && !self.wet && !self.flying && self.vit.fall == 0.0 && self.pos[1] > self.prev[1] + 0.3 { self.vit.tired += 0.1 }   // começo do pulo
        while self.vit.tired >= 4.0 { self.vit.tired -= 4.0; self.vit.food = (self.vit.food - 1).max(0) }
        // a cada 4 s: regenera se alimentado; sem comida perde vida até sobrar meio coração
        self.vit.regen += 1;
        if self.vit.regen >= 80 {
            self.vit.regen = 0;
            if self.vit.food >= 18 && self.vit.health < MAX_HEALTH { self.vit.health += 1; self.vit.tired += 4.0 }
            else if self.vit.food == 0 && self.vit.health > 1 { self.damage(1) }
        }
    }
}

impl Game {
    /// Morreu: solta tudo onde caiu e abre a tela de morte.
    pub(crate) fn check_death(&mut self) {
        if self.player.vit.health > 0 || self.menu == menu::DEAD { return }
        self.menu = menu::DEAD; self.inv_open = false; self.chat.open = false; self.attack = false;
        let p = self.player.pos;
        let mut inv = std::mem::take(&mut self.player.hotbar.inv);
        self.player.hotbar.sync();
        inv.s[crate::inv::OUT] = Default::default();
        for (k, st) in inv.s.iter().chain([&inv.cursor]).filter(|s| !s.is_empty()).enumerate() {
            let a = k as f32 * 2.4;
            self.spawn(st.id, [p[0], p[1] + 1.0, p[2]], [a.cos() * 0.12, a.sin() * 0.12], 40, st.n);
        }
    }
    /// Come o item da mão. false = não é comida ou não há fome.
    pub fn eat(&mut self) -> bool {
        let Some(v) = food_value(self.player.hotbar.held()) else { return false };
        if self.player.creative || self.player.vit.food >= MAX_FOOD { return false }
        self.player.vit.food = (self.player.vit.food + v).min(MAX_FOOD);
        self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync();
        true
    }
    /// Volta ao ponto inicial com a vida cheia.
    pub fn respawn(&mut self) {
        self.world.stream(self.seed, rc_core::ChunkPos { x: 0, z: 0 }, 2, 64);
        let top = (0..256).rev().find(|&y| self.world.get(BlockPos::new(0, y, 0)) != 0).unwrap_or(80);
        let p = [0.5, top as f32 + 1.0, 0.5];
        self.player.pos = p; self.player.prev = p; self.player.cam = p; self.player.vel = [0.0; 3]; self.player.vit = Default::default();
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
pub fn hud(w: u32, h: u32, v: &Vitals, ticks: u64) -> Batch {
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
    let y = base - 17.0 * s;
    let flash = v.hurt > 0 && v.hurt / 3 % 2 == 1;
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

/// Rachaduras no bloco mirado; `k` = progresso 0..1 em 10 estágios.
pub fn crack(p: BlockPos, k: f32) -> Batch {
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
    let o = [p.x as f32, p.y as f32, p.z as f32];
    for a in 0..3 { for plane in [-0.002f32, 1.002] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        for i in (0..256).filter(|&i| px[i]) {
            let q = b.vertices.len() as u32;
            for (du, dv) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                let mut c = o; c[a] += plane; c[u] += (i % 16 + du) as f32 / 16.0; c[v] += (i / 16 + dv) as f32 / 16.0;
                b.vertices.push(Vertex { pos: c, uv: [0, 0], rgba: 0x00000090, tile: 0 });
            }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
        }
    } }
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
