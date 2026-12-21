//! Inventário 1.12.2: 36 slots (0-8 hotbar), 4 armaduras, mão secundária, grade de criação 2x2 + saída, item no cursor.
//! Cliques como no vanilla: esq = pega/coloca/junta/troca · dir = metade/1 · shift = move · número = troca com a hotbar · duplo = reúne.
use rc_world::block::*;

pub const MAX: u8 = 64;
pub const ARMOR: usize = 36; pub const OFF: usize = 40; pub const CRAFT: usize = 41; pub const OUT: usize = 45; pub const N: usize = 46;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stack { pub id: u16, pub n: u8 }
impl Stack { pub fn is_empty(&self) -> bool { self.n == 0 || self.id == 0 } }

/// Receitas sem forma (ingredientes → resultado). Dados puros: mods/patches só acrescentam linhas.
const RECIPES: &[(&[u16], Stack)] = &[(&[LOG], Stack { id: PLANKS, n: 4 })];
/// O que quebrar um bloco entrega (None = nada).
pub fn drop_of(id: u16) -> Option<u16> { match id { AIR | LEAVES | BEDROCK => None, STONE => Some(COBBLE), GRASS => Some(DIRT), i => Some(i) } }

#[derive(Clone, Debug, PartialEq)]
pub struct Inventory { pub s: [Stack; N], pub cursor: Stack }

impl Default for Inventory {
    /// Começa com uma pilha de cada bloco colocável (os 9 da hotbar + cascalho e carvão no inventário).
    fn default() -> Self {
        let mut i = Self { s: [Stack::default(); N], cursor: Stack::default() };
        for (k, id) in [STONE, DIRT, GRASS, COBBLE, PLANKS, SAND, LOG, LEAVES, BRICK, GRAVEL, COAL_ORE].into_iter().enumerate() { i.s[k] = Stack { id, n: MAX } }
        i
    }
}

impl Inventory {
    fn fix(&mut self) { for s in self.s.iter_mut().chain([&mut self.cursor]) { if s.is_empty() { *s = Stack::default() } } }
    fn accepts(i: usize, id: u16) -> bool { id == 0 || !((ARMOR..OFF).contains(&i) || i == OUT) }   // sem itens de armadura ainda; saída não recebe
    /// Recalcula a saída da grade de criação.
    pub fn refresh(&mut self) {
        self.fix();
        let mut g: Vec<u16> = self.s[CRAFT..OUT].iter().filter(|s| !s.is_empty()).map(|s| s.id).collect(); g.sort();
        self.s[OUT] = RECIPES.iter().find(|(r, _)| { let mut r = r.to_vec(); r.sort(); r == g }).map_or(Stack::default(), |r| r.1);
    }
    /// Espaço livre p/ `id` no inventário principal (0..36).
    fn room(&self, id: u16) -> u32 { self.s[..36].iter().map(|s| if s.is_empty() { MAX as u32 } else if s.id == id { (MAX - s.n) as u32 } else { 0 }).sum() }
    /// Junta `st` nos slots `order` (primeiro completa pilhas iguais, depois vazios); devolve o que sobrou.
    fn merge(&mut self, mut st: Stack, order: &[usize]) -> Stack {
        for pass in 0..2 { for &k in order {
            if st.is_empty() { return Stack::default() }
            let t = &mut self.s[k];
            if (pass == 0 && !t.is_empty() && t.id == st.id) || (pass == 1 && t.is_empty()) {
                if t.is_empty() { t.id = st.id }
                let m = (MAX - t.n).min(st.n); t.n += m; st.n -= m;
            }
        } }
        if st.is_empty() { Stack::default() } else { st }
    }
    /// Pega item (drop de bloco): hotbar primeiro. false = não coube.
    pub fn give(&mut self, id: u16) -> bool {
        if self.room(id) == 0 { return false }
        let order: Vec<usize> = (0..36).collect(); self.merge(Stack { id, n: 1 }, &order); true
    }
    /// Consome 1 item do slot da hotbar `h`.
    pub fn take_one(&mut self, h: usize) { self.s[h].n = self.s[h].n.saturating_sub(1); self.refresh() }

    fn take_out(&mut self, shift: bool) {
        loop {
            let o = self.s[OUT];
            if o.is_empty() { break }
            if shift { if self.room(o.id) < o.n as u32 { break } let order: Vec<usize> = (0..36).collect(); self.merge(o, &order); }
            else if self.cursor.is_empty() { self.cursor = o }
            else if self.cursor.id == o.id && self.cursor.n + o.n <= MAX { self.cursor.n += o.n }
            else { break }
            for c in &mut self.s[CRAFT..OUT] { c.n = c.n.saturating_sub(1) }
            self.refresh();
            if !shift { break }
        }
    }
    fn quick(&mut self, i: usize) {
        let st = self.s[i];
        if st.is_empty() { return }
        let order: Vec<usize> = if i < 9 { (9..36).collect() } else if i < 36 { (0..9).collect() } else { (9..36).chain(0..9).collect() };
        self.s[i] = self.merge(st, &order);
    }
    /// Clique do mouse no slot `i`.
    pub fn click(&mut self, i: usize, right: bool, shift: bool) {
        let (c, s) = (self.cursor, self.s[i]);
        if i == OUT { self.take_out(shift) }
        else if shift { self.quick(i) }
        else if !c.is_empty() && !Self::accepts(i, c.id) {}
        else if !right {
            if c.is_empty() || s.is_empty() || s.id != c.id { self.cursor = s; self.s[i] = c }
            else { let m = (MAX - s.n).min(c.n); self.s[i].n += m; self.cursor.n -= m }
        } else if c.is_empty() {
            let h = (s.n + 1) / 2; if !s.is_empty() { self.cursor = Stack { id: s.id, n: h }; self.s[i].n -= h }
        } else if s.is_empty() { self.s[i] = Stack { id: c.id, n: 1 }; self.cursor.n -= 1 }
        else if s.id == c.id { if s.n < MAX { self.s[i].n += 1; self.cursor.n -= 1 } }
        else { self.cursor = s; self.s[i] = c }
        self.refresh();
    }
    /// Duplo clique: reúne no cursor todas as pilhas do mesmo item.
    pub fn collect(&mut self) {
        if self.cursor.is_empty() { return }
        for k in (0..36).chain(CRAFT..OUT) {
            if self.s[k].id == self.cursor.id { let m = (MAX - self.cursor.n).min(self.s[k].n); self.s[k].n -= m; self.cursor.n += m }
        }
        self.refresh();
    }
    /// Tecla 1-9 sobre o slot `i`: troca com o slot `h` da hotbar.
    pub fn swap_hotbar(&mut self, i: usize, h: usize) {
        if i == OUT || i == h || !Self::accepts(i, self.s[h].id) { return }
        self.s.swap(i, h); self.refresh();
    }
    /// Fechar: grade e cursor voltam ao inventário (o que não couber se perde: sem itens soltos no mundo ainda).
    pub fn close(&mut self) {
        let order: Vec<usize> = (0..36).collect();
        for k in CRAFT..OUT { let st = std::mem::take(&mut self.s[k]); self.merge(st, &order); }
        let c = std::mem::take(&mut self.cursor); self.merge(c, &order);
        self.refresh();
    }
}

// ---------- GUI (layout 176x166 do vanilla, escala inteira) ----------
use crate::hud::{put_text, quad};
use rc_gfx::{Batch, Pipeline};

/// Canto (x, y) da caixa 18x18 de cada slot no painel de 176x166 (o item vanilla fica 1 px dentro).
pub fn slot_xy(i: usize) -> (i32, i32) {
    match i {
        0..=8 => (7 + 18 * i as i32, 141),
        9..=35 => (7 + 18 * ((i - 9) % 9) as i32, 83 + 18 * ((i - 9) / 9) as i32),
        ARMOR..=39 => (7, 7 + 18 * (i - ARMOR) as i32),
        OFF => (76, 61),
        CRAFT..=44 => (97 + 18 * ((i - CRAFT) % 2) as i32, 17 + 18 * ((i - CRAFT) / 2) as i32),
        _ => (153, 27),
    }
}
pub fn scale(h: u32) -> f32 { (h / 240).max(1) as f32 }   // mesma escala dos menus
fn origin(w: u32, h: u32) -> (f32, f32) { let s = scale(h); ((w as f32 - 176.0 * s) / 2.0, (h as f32 - 166.0 * s) / 2.0) }
/// Slot sob o ponto (x, y) em pixels.
pub fn slot_at(w: u32, h: u32, x: f32, y: f32) -> Option<usize> {
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    (0..N).find(|&i| { let (sx, sy) = slot_xy(i); let (a, b) = (ox + sx as f32 * s, oy + sy as f32 * s); x >= a && x < a + 18.0 * s && y >= b && y < b + 18.0 * s })
}
fn item(b: &mut Batch, x: f32, y: f32, s: f32, st: Stack, bl: &rc_world::Blocks) {
    if st.is_empty() { return }
    crate::hud::icon(b, x + s, y + s, s, st.id, bl);
    if st.n > 1 { let t = st.n.to_string(); put_text(b, x + (17.0 - crate::font::width(&t) - 1.0) * s, y + 9.0 * s, s, &t, 0xFFFFFFFF) }
}
/// Tela do inventário: escurece o mundo, painel, slots, itens, destaque e item do cursor.
pub fn gui(w: u32, h: u32, inv: &Inventory, cur: (f32, f32), bl: &rc_world::Blocks) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000090);
    let r = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32| quad(b, ox + x0 * s, oy + y0 * s, ox + x1 * s, oy + y1 * s, c);
    // painel vanilla: contorno preto, luz 2 px em cima/esquerda, sombra 2 px embaixo/direita, cantos cortados
    r(&mut b, 1.0, 0.0, 175.0, 166.0, 0x000000FF); r(&mut b, 0.0, 1.0, 176.0, 165.0, 0x000000FF); r(&mut b, 1.0, 1.0, 175.0, 165.0, 0xFFFFFFFF); r(&mut b, 3.0, 3.0, 175.0, 165.0, 0x555555FF); r(&mut b, 3.0, 3.0, 173.0, 163.0, 0xC6C6C6FF);
    let inset = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32| { r(b, x0, y0, x1, y1, 0x373737FF); r(b, x0 + 1.0, y0 + 1.0, x1, y1, 0xFFFFFFFF); r(b, x0 + 1.0, y0 + 1.0, x1 - 1.0, y1 - 1.0, 0x8B8B8BFF) };
    inset(&mut b, 25.0, 7.0, 76.0, 79.0);   // moldura da prévia do jogador (51x72)
    for (x0, y0, x1, y1, c) in [   // Steve de frente, pixel-art (16x32 px, dobrado)
        (4, 0, 12, 8, 0xBD8F6BFF), (4, 0, 12, 2, 0x3B2A1AFF), (4, 2, 5, 3, 0x3B2A1AFF), (11, 2, 12, 3, 0x3B2A1AFF), (5, 4, 7, 5, 0xFFFFFFFF), (9, 4, 11, 5, 0xFFFFFFFF),
        (6, 4, 7, 5, 0x4B3E8FFF), (9, 4, 10, 5, 0x4B3E8FFF), (6, 6, 10, 7, 0x8A5A44FF), (4, 8, 12, 20, 0x00A8A8FF), (0, 8, 4, 12, 0x00A8A8FF), (12, 8, 16, 12, 0x00A8A8FF),
        (0, 12, 4, 20, 0xBD8F6BFF), (12, 12, 16, 20, 0xBD8F6BFF), (4, 20, 12, 30, 0x3C3F99FF), (4, 30, 12, 32, 0x4A4A4AFF), (8, 20, 8, 32, 0x2A2D78FF),
    ] { r(&mut b, 34.0 + 2.0 * x0 as f32, 11.0 + 2.0 * y0 as f32, 34.0 + 2.0 * x1 as f32, 11.0 + 2.0 * y1 as f32, c) }
    r(&mut b, 133.0, 31.0, 146.0, 35.0, 0x8B8B8BFF); for (a, y0, y1) in [(146.0, 27.0, 39.0), (148.0, 29.0, 37.0), (150.0, 31.0, 35.0)] { r(&mut b, a, y0, a + 2.0, y1, 0x8B8B8BFF) }   // seta da receita
    for i in 0..N { let (x, y) = slot_xy(i); inset(&mut b, x as f32, y as f32, x as f32 + 18.0, y as f32 + 18.0) }
    crate::font::draw_ex(&mut b, ox + 97.0 * s, oy + 8.0 * s, s, "Crafting", 0x404040FF, false);
    for i in 0..N { let (x, y) = slot_xy(i); item(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, inv.s[i], bl) }
    if let Some(i) = slot_at(w, h, cur.0, cur.1) { let (x, y) = slot_xy(i); r(&mut b, x as f32 + 1.0, y as f32 + 1.0, x as f32 + 17.0, y as f32 + 17.0, 0xFFFFFF80) }
    item(&mut b, cur.0 - 9.0 * s, cur.1 - 9.0 * s, s, inv.cursor, bl);
    quad(&mut b, cur.0 - 3.0 * s, cur.1 - s / 2.0, cur.0 + 3.0 * s, cur.1 + s / 2.0, 0xFFFFFFFF); quad(&mut b, cur.0 - s / 2.0, cur.1 - 3.0 * s, cur.0 + s / 2.0, cur.1 + 3.0 * s, 0xFFFFFFFF);
    if inv.cursor.is_empty() { if let Some(i) = slot_at(w, h, cur.0, cur.1) { if !inv.s[i].is_empty() { crate::hud::tooltip(&mut b, w as f32, s, cur, crate::hud::item_name(inv.s[i].id)) } } }
    b
}
