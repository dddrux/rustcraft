//! Inventário 1.12.2: 36 slots (0-8 hotbar), 4 armaduras, mão secundária, grade de criação 2x2 + saída, item no cursor.
//! Cliques como no vanilla: esq = pega/coloca/junta/troca · dir = metade/1 · shift = move · número = troca com a hotbar · duplo = reúne.
use rc_world::block::*;

pub const MAX: u8 = 64;
/// Pilha máxima do item (ferramentas não empilham).
pub fn max_of(id: u16) -> u8 { if is_item(id) && id < CHICKEN_EGG { 1 } else { MAX } }
pub const ARMOR: usize = 36; pub const OFF: usize = 40; pub const CRAFT: usize = 41; pub const OUT: usize = 45; pub const N: usize = 46;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stack { pub id: u16, pub n: u8 }
impl Stack { pub fn is_empty(&self) -> bool { self.n == 0 || self.id == 0 } }

/// Receita sem forma da grade 2x2 (`g` = ids ordenados): tronco → 4 tábuas; carvão + tábua → 4 tochas;
/// 2 iguais → 4 lajes; 3 iguais → 4 escadas (a grade ainda não tem o formato 3x3 do vanilla).
fn recipe(g: &[u16]) -> Stack {
    if let [a] = *g { if is_log(a) { return Stack { id: if log_base(a) == LOG { PLANKS } else { log_base(a) + 3 }, n: 4 } } }
    if let [a, b] = *g { if a == COAL_ORE && is_planks(b) || b == COAL_ORE && is_planks(a) { return Stack { id: TORCH, n: 4 } } }
    if g.len() >= 2 && g.iter().all(|&i| i == g[0]) {
        if g.len() == 2 { if let Some(m) = SLAB_MATS.iter().position(|&x| x == g[0]) { return Stack { id: SLAB0 + m as u16 * 2, n: 4 } } }
        if g.len() == 3 { if let Some(m) = STAIR_MATS.iter().position(|&x| x == g[0]) { return Stack { id: STAIR0 + m as u16 * 8 + 2, n: 4 } } }
    }
    Stack::default()
}
/// O que quebrar um bloco entrega (None = nada).
pub fn drop_of(id: u16) -> Option<u16> { match id { AIR | LEAVES | BEDROCK => None, STONE => Some(COBBLE), GRASS => Some(DIRT), i if is_log(i) => Some(log_base(i)), i if is_slab(i) => Some(i - (i - SLAB0) % 2), i if is_stair(i) => Some(i - (i - STAIR0) % 8 + 2), i if is_torch(i) => Some(TORCH), i => Some(i) } }

#[derive(Clone, Debug, PartialEq)]
pub struct Inventory { pub s: [Stack; N], pub cursor: Stack }

impl Default for Inventory {
    /// Sobrevivência começa sem nada (como no vanilla).
    fn default() -> Self { Self { s: [Stack::default(); N], cursor: Stack::default() } }
}

impl Inventory {
    /// Inventário cheio de blocos (testes e depuração).
    pub fn filled() -> Self {
        let mut i = Self::default();
        for (k, id) in [STONE, DIRT, GRASS, COBBLE, PLANKS, SAND, LOG, LEAVES, BRICK, GRAVEL, COAL_ORE].into_iter().enumerate() { i.s[k] = Stack { id, n: MAX } }
        i
    }
    /// `inv.txt`: uma linha "slot id quantidade" por pilha.
    pub fn to_text(&self) -> String { self.s.iter().enumerate().filter(|(i, s)| *i < CRAFT && !s.is_empty()).map(|(i, s)| format!("{i} {} {}\n", s.id, s.n)).collect() }
    pub fn from_text(t: &str, valid: impl Fn(u16) -> bool) -> Self {
        let mut v = Self::default();
        for l in t.lines() {
            let mut w = l.split(' ').map(|x| x.parse::<u16>().ok());
            if let (Some(Some(i)), Some(Some(id)), Some(Some(n))) = (w.next(), w.next(), w.next()) { if (i as usize) < CRAFT && valid(id) { v.s[i as usize] = Stack { id, n: n.min(max_of(id) as u16) as u8 } } }
        }
        v
    }
    fn fix(&mut self) { for s in self.s.iter_mut().chain([&mut self.cursor]) { if s.is_empty() { *s = Stack::default() } } }
    fn accepts(i: usize, id: u16) -> bool { id == 0 || !((ARMOR..OFF).contains(&i) || i == OUT) }   // sem itens de armadura ainda; saída não recebe
    /// Recalcula a saída da grade de criação.
    pub fn refresh(&mut self) {
        self.fix();
        let mut g: Vec<u16> = self.s[CRAFT..OUT].iter().filter(|s| !s.is_empty()).map(|s| s.id).collect(); g.sort();
        self.s[OUT] = recipe(&g);
    }
    /// Espaço livre p/ `id` no inventário principal (0..36).
    fn room(&self, id: u16) -> u32 { self.s[..36].iter().map(|s| if s.is_empty() { max_of(id) as u32 } else if s.id == id { max_of(id).saturating_sub(s.n) as u32 } else { 0 }).sum() }
    /// Junta `st` nos slots `order` (primeiro completa pilhas iguais, depois vazios); devolve o que sobrou.
    fn merge(&mut self, mut st: Stack, order: &[usize]) -> Stack {
        for pass in 0..2 { for &k in order {
            if st.is_empty() { return Stack::default() }
            let t = &mut self.s[k];
            if (pass == 0 && !t.is_empty() && t.id == st.id) || (pass == 1 && t.is_empty()) {
                if t.is_empty() { t.id = st.id }
                let m = max_of(st.id).saturating_sub(t.n).min(st.n); t.n += m; st.n -= m;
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
            else if self.cursor.id == o.id && self.cursor.n + o.n <= max_of(o.id) { self.cursor.n += o.n }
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
            else { let m = max_of(s.id).saturating_sub(s.n).min(c.n); self.s[i].n += m; self.cursor.n -= m }
        } else if c.is_empty() {
            let h = (s.n + 1) / 2; if !s.is_empty() { self.cursor = Stack { id: s.id, n: h }; self.s[i].n -= h }
        } else if s.is_empty() { self.s[i] = Stack { id: c.id, n: 1 }; self.cursor.n -= 1 }
        else if s.id == c.id { if s.n < max_of(s.id) { self.s[i].n += 1; self.cursor.n -= 1 } }
        else { self.cursor = s; self.s[i] = c }
        self.refresh();
    }
    /// Clique num item do catálogo criativo: pega 1 (shift = pilha na hotbar); outro item no cursor é descartado.
    pub fn pick(&mut self, id: u16, shift: bool) {
        if shift { let k = (0..9).find(|&k| self.s[k].is_empty()); if let Some(k) = k { self.s[k] = Stack { id, n: max_of(id) } } }
        else if self.cursor.is_empty() { self.cursor = Stack { id, n: 1 } }
        else if self.cursor.id == id { self.cursor.n = (self.cursor.n + 1).min(max_of(id)) }
        else { self.cursor = Stack::default() }
    }
    /// Duplo clique: reúne no cursor todas as pilhas do mesmo item.
    pub fn collect(&mut self) {
        if self.cursor.is_empty() { return }
        for k in (0..36).chain(CRAFT..OUT) {
            if self.s[k].id == self.cursor.id { let m = max_of(self.cursor.id).saturating_sub(self.cursor.n).min(self.s[k].n); self.s[k].n -= m; self.cursor.n += m }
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
pub fn gui(w: u32, h: u32, inv: &Inventory, cur: (f32, f32), bl: &rc_world::Blocks, creative: bool) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000090);
    let r = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32| quad(b, ox + x0 * s, oy + y0 * s, ox + x1 * s, oy + y1 * s, c);
    // painel vanilla: contorno preto, luz 2 px em cima/esquerda, sombra 2 px embaixo/direita, cantos cortados
    r(&mut b, 1.0, 0.0, 175.0, 166.0, 0x000000FF); r(&mut b, 0.0, 1.0, 176.0, 165.0, 0x000000FF); r(&mut b, 1.0, 1.0, 175.0, 165.0, 0xFFFFFFFF); r(&mut b, 3.0, 3.0, 175.0, 165.0, 0x555555FF); r(&mut b, 3.0, 3.0, 173.0, 163.0, 0xC6C6C6FF);
    crate::hud::grain(&mut b, ox + 3.0 * s, oy + 3.0 * s, ox + 173.0 * s, oy + 163.0 * s, s, 0x0A);
    let inset = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32| { r(b, x0, y0, x1, y1, 0x373737FF); r(b, x0 + 1.0, y0 + 1.0, x1, y1, 0xFFFFFFFF); r(b, x0 + 1.0, y0 + 1.0, x1 - 1.0, y1 - 1.0, 0x8B8B8BFF) };
    inset(&mut b, 25.0, 7.0, 76.0, 79.0);   // moldura da prévia do jogador (51x72)
    for (x0, y0, x1, y1, c) in [   // Steve de frente, pixel-art (16x32 px, dobrado)
        (4, 0, 12, 8, 0xBD8F6BFF), (4, 0, 12, 2, 0x3B2A1AFF), (4, 2, 5, 3, 0x3B2A1AFF), (11, 2, 12, 3, 0x3B2A1AFF), (5, 4, 7, 5, 0xFFFFFFFF), (9, 4, 11, 5, 0xFFFFFFFF),
        (6, 4, 7, 5, 0x4B3E8FFF), (9, 4, 10, 5, 0x4B3E8FFF), (6, 6, 10, 7, 0x8A5A44FF), (4, 8, 12, 20, 0x00A8A8FF), (0, 8, 4, 12, 0x00A8A8FF), (12, 8, 16, 12, 0x00A8A8FF),
        (0, 12, 4, 20, 0xBD8F6BFF), (12, 12, 16, 20, 0xBD8F6BFF), (4, 20, 12, 30, 0x3C3F99FF), (4, 30, 12, 32, 0x4A4A4AFF), (8, 20, 8, 32, 0x2A2D78FF),
    ] { r(&mut b, 34.0 + 2.0 * x0 as f32, 11.0 + 2.0 * y0 as f32, 34.0 + 2.0 * x1 as f32, 11.0 + 2.0 * y1 as f32, c) }
    r(&mut b, 133.0, 31.0, 146.0, 35.0, 0x8B8B8BFF); for (a, y0, y1) in [(146.0, 27.0, 39.0), (148.0, 29.0, 37.0), (150.0, 31.0, 35.0)] { r(&mut b, a, y0, a + 2.0, y1, 0x8B8B8BFF) }   // seta da receita
    for i in 0..N { let (x, y) = slot_xy(i); inset(&mut b, x as f32, y as f32, x as f32 + 18.0, y as f32 + 18.0) }
    const ARMOR_ART: [&[(u8, u8, u8, u8)]; 4] = [
        &[(3, 2, 11, 5), (3, 5, 5, 10), (9, 5, 11, 10)],                  // capacete
        &[(2, 2, 5, 6), (9, 2, 12, 6), (4, 4, 10, 12)],                   // peitoral
        &[(4, 2, 10, 5), (4, 5, 6, 12), (8, 5, 10, 12)],                  // calça
        &[(3, 4, 6, 11), (8, 4, 11, 11), (2, 8, 3, 11), (11, 8, 12, 11)], // botas
    ];
    for (k, art) in ARMOR_ART.iter().enumerate() {
        if inv.s[ARMOR + k].is_empty() { let (x, y) = slot_xy(ARMOR + k); for &(a, c, d, e) in *art { r(&mut b, (x + 2 + a as i32) as f32, (y + 2 + c as i32) as f32, (x + 2 + d as i32) as f32, (y + 2 + e as i32) as f32, 0x6A6A6AFF) } }
    }
    if creative { tabs(&mut b, (ox, oy), s, 176, 166, SURVIVAL, bl) }
    crate::font::draw_ex(&mut b, ox + 97.0 * s, oy + 8.0 * s, s, "Crafting", 0x404040FF, false);
    for i in 0..N { let (x, y) = slot_xy(i); item(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, inv.s[i], bl) }
    if let Some(i) = slot_at(w, h, cur.0, cur.1) { let (x, y) = slot_xy(i); r(&mut b, x as f32 + 1.0, y as f32 + 1.0, x as f32 + 17.0, y as f32 + 17.0, 0xFFFFFF80) }
    item(&mut b, cur.0 - 9.0 * s, cur.1 - 9.0 * s, s, inv.cursor, bl);
    if inv.cursor.is_empty() { if let Some(i) = slot_at(w, h, cur.0, cur.1) { if !inv.s[i].is_empty() { crate::hud::tooltip(&mut b, w as f32, s, cur, crate::hud::item_name(inv.s[i].id)) } } }
    b
}

// ---------- Criativo (195x136): catálogo 9x5, hotbar e abas ----------
pub const SURVIVAL: usize = 4;
/// (nome, ícone, itens). A aba `SURVIVAL` mostra o inventário comum.
const TOOL_IDS: [u16; 25] = { let mut a = [0; 25]; let mut i = 0; while i < 25 { a[i] = ITEM0 + i as u16; i += 1 } a };
const WOOD_IDS: [u16; 27] = [29, 33, 37, 41, 45, 26, 30, 34, 38, 42, 46, 48, 50, 52, 54, 56, 58, 60, 62, 66, 74, 82, 90, 98, 106, 114, 122];
const TABS: [(&str, u16, &[u16]); 6] = [
    ("Building Blocks", BRICK, &[STONE, GRASS, DIRT, COBBLE, PLANKS, BEDROCK, SAND, GRAVEL, LOG, BRICK, rc_world::block::SNOW, rc_world::block::WATER]),
    ("Tools", ITEM0 + 21, &TOOL_IDS),
    ("Decorations", POPPY, &[TORCH, LEAVES, TALL_GRASS, DANDELION, POPPY]),
    ("Materials", DIAMOND_ORE, &[COAL_ORE, IRON_ORE, GOLD_ORE, DIAMOND_ORE, rc_world::block::CHICKEN_EGG, ITEM0 + 26, ITEM0 + 27, ITEM0 + 28, ITEM0 + 29, ITEM0 + 30, ITEM0 + 31, ITEM0 + 32]),
    ("Survival Inventory", PLANKS, &[]),
    ("Wood, Slabs & Stairs", STAIR0 + 2, &WOOD_IDS),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick { Tab(usize), Item(u16), Slot(usize), Panel, Outside }

/// Retângulo da aba `i` relativo a um painel `pw`x`ph`: três em cima e o inventário embaixo à direita.
fn tab_xy(i: usize, pw: i32, ph: i32) -> (i32, i32) { if i == SURVIVAL { (pw - 28, ph - 3) } else { (29 * (i - (i > SURVIVAL) as usize) as i32, -27) } }
fn cell(k: usize) -> (i32, i32) { if k < 45 { (8 + 18 * (k % 9) as i32, 17 + 18 * (k / 9) as i32) } else { (8 + 18 * (k - 45) as i32, 111) } }

pub fn creative_at(w: u32, h: u32, tab: usize, x: f32, y: f32) -> Pick {
    let (pw, ph) = if tab == SURVIVAL { (176, 166) } else { (195, 136) };
    let s = scale(h);
    let (px, py) = (((x - (w as f32 - pw as f32 * s) / 2.0) / s).floor() as i32, ((y - (h as f32 - ph as f32 * s) / 2.0) / s).floor() as i32);
    let inside = |(a, b): (i32, i32), cw: i32, ch: i32| px >= a && px < a + cw && py >= b && py < b + ch;
    if let Some(i) = (0..TABS.len()).find(|&i| inside(tab_xy(i, pw, ph), 28, 30)) { return Pick::Tab(i) }
    if !inside((0, 0), pw, ph) { return Pick::Outside }
    if tab == SURVIVAL { return slot_at(w, h, x, y).map_or(Pick::Panel, Pick::Slot) }
    match (0..54).find(|&k| inside(cell(k), 18, 18)) {
        Some(k) if k >= 45 => Pick::Slot(k - 45),
        Some(k) => TABS[tab].2.get(k).map_or(Pick::Panel, |&id| Pick::Item(id)),
        None => Pick::Panel,
    }
}
fn tabs(b: &mut Batch, (ox, oy): (f32, f32), s: f32, pw: i32, ph: i32, sel: usize, bl: &rc_world::Blocks) {
    for (i, t) in TABS.iter().enumerate() {
        let (x, y) = tab_xy(i, pw, ph);
        let (x, y) = (ox + x as f32 * s, oy + y as f32 * s);
        let c = if i == sel { 0xC6C6C6FF } else { 0x8B8B8BFF };
        quad(b, x, y, x + 28.0 * s, y + 30.0 * s, 0x000000FF);
        quad(b, x + s, y + s, x + 27.0 * s, y + 29.0 * s, c);
        // a aba escolhida se funde ao painel
        if i == sel { let j = if i == SURVIVAL { y } else { y + 27.0 * s }; quad(b, x + s, j, x + 27.0 * s, j + 3.0 * s, c) }
        crate::hud::icon(b, x + 6.0 * s, y + 7.0 * s, s, t.1, bl);
    }
}
pub fn creative_gui(w: u32, h: u32, tab: usize, inv: &Inventory, cur: (f32, f32), bl: &rc_world::Blocks) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = scale(h);
    let (ox, oy) = ((w as f32 - 195.0 * s) / 2.0, (h as f32 - 136.0 * s) / 2.0);
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000090);
    let r = |b: &mut Batch, x0: i32, y0: i32, x1: i32, y1: i32, c: u32| quad(b, ox + x0 as f32 * s, oy + y0 as f32 * s, ox + x1 as f32 * s, oy + y1 as f32 * s, c);
    r(&mut b, 0, 0, 195, 136, 0x000000FF); r(&mut b, 1, 1, 194, 135, 0xFFFFFFFF); r(&mut b, 3, 3, 194, 135, 0x555555FF); r(&mut b, 3, 3, 192, 133, 0xC6C6C6FF);
    tabs(&mut b, (ox, oy), s, 195, 136, tab, bl);
    crate::font::draw_ex(&mut b, ox + 8.0 * s, oy + 6.0 * s, s, TABS[tab].0, 0x404040FF, false);
    let inset = |b: &mut Batch, x: i32, y: i32, cw: i32, ch: i32| { r(b, x, y, x + cw, y + ch, 0x373737FF); r(b, x + 1, y + 1, x + cw, y + ch, 0xFFFFFFFF); r(b, x + 1, y + 1, x + cw - 1, y + ch - 1, 0x8B8B8BFF) };
    for k in 0..54 { let (x, y) = cell(k); inset(&mut b, x, y, 18, 18) }
    inset(&mut b, 174, 17, 14, 90); r(&mut b, 175, 18, 187, 33, 0xC6C6C6FF);   // barra de rolagem (catálogo cabe numa página)
    for k in 0..54 {
        let st = if k >= 45 { inv.s[k - 45] } else { TABS[tab].2.get(k).map_or(Stack::default(), |&id| Stack { id, n: 1 }) };
        let (x, y) = cell(k); item(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, st, bl);
    }
    let over = creative_at(w, h, tab, cur.0, cur.1);
    let hover = match over { Pick::Item(id) => TABS[tab].2.iter().position(|&i| i == id), Pick::Slot(i) => Some(45 + i), _ => None };
    if let Some(k) = hover { let (x, y) = cell(k); r(&mut b, x + 1, y + 1, x + 17, y + 17, 0xFFFFFF80) }
    item(&mut b, cur.0 - 9.0 * s, cur.1 - 9.0 * s, s, inv.cursor, bl);
    if inv.cursor.is_empty() {
        let name = match over { Pick::Item(id) => Some(crate::hud::item_name(id)), Pick::Slot(i) if !inv.s[i].is_empty() => Some(crate::hud::item_name(inv.s[i].id)), Pick::Tab(i) => Some(TABS[i].0), _ => None };
        if let Some(n) = name { crate::hud::tooltip(&mut b, w as f32, s, cur, n) }
    }
    b
}
