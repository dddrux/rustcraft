//! Inventário 1.12.2: 36 slots (0-8 hotbar), 4 armaduras, mão secundária, grade de criação 2x2 + saída, item no cursor.
//! Cliques como no vanilla: esq = pega/coloca/junta/troca · dir = metade/1 · shift = move · número = troca com a hotbar · duplo = reúne.
use rc_world::block::*;

pub const MAX: u8 = 64;
/// Pilha máxima do item (ferramentas não empilham).
pub fn max_of(id: u16) -> u8 { if id == rc_world::block::REMOTE || id == rc_world::block::FLINT_STEEL || id == rc_world::block::FISHING_ROD || id == rc_world::block::BAZOOKA || id == rc_world::block::MEGA_BAZOOKA || is_item(id) && id < CHICKEN_EGG || rc_world::block::is_enchanted(id) || rc_world::block::is_armor(id) || rc_world::block::is_hammer(id) { 1 } else { MAX } }
pub const ARMOR: usize = 36; pub const OFF: usize = 40; pub const CRAFT: usize = 41; pub const OUT: usize = 50; pub const FIN: usize = 51; pub const FFUEL: usize = 52; pub const FOUT: usize = 53; pub const CH: usize = 54; pub const CHN: usize = 27; pub const N: usize = CH + 2 * CHN;   // grade: 9 slots (o inventário usa 4)

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stack { pub id: u16, pub n: u8, /// usos gastos (ferramentas e armaduras)
    pub wear: u16 }
impl Stack { pub fn is_empty(&self) -> bool { self.n == 0 || self.id == 0 } }

/// Receitas com formato: graveto e ferramentas. `c` = grade, `w` = largura (2 no inventário, 3 na bancada).
fn shaped(c: &[u16], w: usize) -> Stack {
    use rc_world::block::{is_planks, DIAMOND_ORE, GOLD_INGOT, IRON_INGOT, ITEM0, STICK};
    let used: Vec<(usize, usize, u16)> = c.iter().enumerate().filter(|(_, &id)| id != 0).map(|(k, &id)| (k % w, k / w, id)).collect();
    let (Some(x0), Some(y0)) = (used.iter().map(|u| u.0).min(), used.iter().map(|u| u.1).min()) else { return Stack::default() };
    let mut g = [[0u16; 3]; 3];
    for (x, y, id) in used { g[y - y0][x - x0] = id }
    let m = g[0].iter().copied().find(|&i| i != 0).unwrap_or(0); // material: sempre na linha de cima
    // baú (anel de 8 tábuas), funil e pistão (sem redstone: pedregulho no lugar)
    if w == 3 {
        use rc_world::block::{CHEST, HOPPER0, PISTON};
        let at = |k: usize| c[k];
        let p = |k: usize| is_planks(at(k));
        if at(4) == 0 && [0, 1, 2, 3, 5, 6, 7, 8].iter().all(|&k| p(k)) { return Stack { id: CHEST, n: 1, wear: 0 } }
        if at(4) == CHEST && [0, 2, 3, 5, 7].iter().all(|&k| at(k) == IRON_INGOT) && [1, 6, 8].iter().all(|&k| at(k) == 0) { return Stack { id: HOPPER0, n: 1, wear: 0 } }
        if (0..3).all(p) && at(4) == IRON_INGOT && [3, 5, 6, 7, 8].iter().all(|&k| at(k) == COBBLE) { return Stack { id: PISTON, n: 1, wear: 0 } }
    }
    // bancada: 3 iguais em linha → 6 lajes; formato de escada (e espelhado) → 4 escadas
    if w == 3 && c.iter().all(|&i| i == 0 || i == m) {
        let rows: [u8; 3] = std::array::from_fn(|y| (0..3).fold(0, |a, x| a << 1 | (g[y][x] == m) as u8));
        if rows == [7, 0, 0] { if let Some(id) = rc_world::block::slab_for(m) { return Stack { id, n: 6, wear: 0 } } }
        if rows == [4, 6, 7] || rows == [1, 3, 7] { if let Some(id) = rc_world::block::stair_for(m) { return Stack { id, n: 4, wear: 0 } } }
    }
    let is = |rows: [&str; 3], m: u16| (0..3).all(|y| rows[y].bytes().enumerate().all(|(x, p)| match p {
        b'm' => if is_planks(m) { is_planks(g[y][x]) } else { g[y][x] == m }, b's' => g[y][x] == STICK, _ => g[y][x] == 0 }));
    if is(["m  ", "m  ", "   "], m) && is_planks(m) { return Stack { id: STICK, n: 4, wear: 0 } }
    const PIECES: [[&str; 3]; 4] = [["mmm", "m m", "   "], ["m m", "mmm", "mmm"], ["mmm", "m m", "m m"], ["m m", "m m", "   "]];
    if m == rc_world::block::LEATHER { if let Some(p) = PIECES.iter().position(|&r| is(r, m)) { return Stack { id: rc_world::block::LEATHER_ARMOR0 + p as u16, n: 1, wear: 0 } } }
    let mat = if is_planks(m) { 0 } else { match m { COBBLE => 1, IRON_INGOT => 2, GOLD_INGOT => 3, DIAMOND_ORE | rc_world::block::DIAMOND => 4, _ => return Stack::default() } };
    // ordem de `TOOLS`: espada, picareta, machado, pá, enxada (machado e enxada também espelhados)
    if is(["mmm", "msm", " s "], m) { return Stack { id: rc_world::block::HAMMER0 + mat, n: 1, wear: 0 } }
    let shapes: [&[[&str; 3]]; 5] = [&[["m  ", "m  ", "s  "]], &[["mmm", " s ", " s "]], &[["mm ", "ms ", " s "], ["mm ", "sm ", "s  "]],
        &[["m  ", "s  ", "s  "]], &[["mm ", " s ", " s "], ["mm ", "s  ", "s  "]]];
    if mat >= 2 {   // armaduras (ferro, ouro, diamante), só na bancada
        if let Some(p) = PIECES.iter().position(|&r| is(r, m)) { return Stack { id: rc_world::block::ARMOR0 + (mat - 2) * 4 + p as u16, n: 1, wear: 0 } }
    }
    match shapes.iter().position(|v| v.iter().any(|&r| is(r, m))) { Some(t) => Stack { id: ITEM0 + mat * 5 + t as u16, n: 1, wear: 0 }, None => Stack::default() }
}
/// Receita sem forma da grade 2x2 (`g` = ids ordenados): tronco → 4 tábuas; carvão + tábua → 4 tochas;
/// 2 iguais → 4 lajes; 3 iguais → 4 escadas (a grade ainda não tem o formato 3x3 do vanilla).
fn recipe(g: &[u16]) -> Stack {
    use rc_world::block::{FLINT, FLINT_STEEL, IRON_INGOT, DIAMOND, NUKE, BAZOOKA};
    if g.len() == 2 && g.contains(&BAZOOKA) && g.contains(&NUKE) { return Stack { id: rc_world::block::MEGA_BAZOOKA, n: 1, wear: 0 } }
    if g.len() == 4 && g.contains(&FLINT_STEEL) && g.iter().filter(|&&i| i == IRON_INGOT).count() == 3 { return Stack { id: BAZOOKA, n: 1, wear: 0 } }
    if g.len() == 4 && g.iter().all(|&i| i == rc_world::block::TORCH) { return Stack { id: rc_world::block::GLOWSTONE, n: 1, wear: 0 } }
    if g.len() == 2 && g.contains(&rc_world::block::GLOWSTONE) && g.contains(&IRON_INGOT) { return Stack { id: rc_world::block::TELAO, n: 4, wear: 0 } }
    if g.len() == 2 && g.contains(&rc_world::block::TELAO) && g.contains(&IRON_INGOT) { return Stack { id: rc_world::block::REMOTE, n: 1, wear: 0 } }
    if g.len() == 2 && g.contains(&rc_world::block::TORCH) && g.contains(&IRON_INGOT) { return Stack { id: rc_world::block::LANTERN, n: 1, wear: 0 } }
    if g.len() == 1 && g[0] == rc_world::block::BONE { return Stack { id: rc_world::block::BONE_MEAL, n: 3, wear: 0 } }
    if g.len() == 3 && g.iter().all(|&i| i == GRAVEL) { return Stack { id: FLINT, n: 1, wear: 0 } }
    if g.len() == 2 && g.contains(&FLINT) && g.contains(&IRON_INGOT) { return Stack { id: FLINT_STEEL, n: 1, wear: 0 } }
    if g.len() == 9 && g.iter().filter(|&&i| i == IRON_INGOT).count() == 8 && g.contains(&DIAMOND) { return Stack { id: NUKE, n: 1, wear: 0 } }
    // vara de pesca: 3 gravetos + 1 ferro
    if g.len() == 4 && g.iter().filter(|&&i| i == rc_world::block::STICK).count() == 3 && g.contains(&IRON_INGOT) { return Stack { id: rc_world::block::FISHING_ROD, n: 1, wear: 0 } }
    // bote: 4 tábuas + 1 graveto; sela: 3 ferros + 2 tábuas
    if g.len() == 5 && g.iter().filter(|&&i| is_planks(i)).count() == 4 && g.contains(&rc_world::block::STICK) { return Stack { id: rc_world::block::BOAT_ITEM, n: 1, wear: 0 } }
    if g.len() == 5 && g.iter().filter(|&&i| is_planks(i)).count() == 2 && g.iter().filter(|&&i| i == IRON_INGOT).count() == 3 { return Stack { id: rc_world::block::SADDLE, n: 1, wear: 0 } }
    if g.len() == 3 && g.iter().all(|&i| i == rc_world::block::WHEAT) { return Stack { id: rc_world::block::BREAD, n: 1, wear: 0 } }
    if g.len() == 3 && g.iter().all(|&i| i == rc_world::block::CANE) { return Stack { id: rc_world::block::PAPER, n: 3, wear: 0 } }
    if g == [rc_world::block::CANE] { return Stack { id: rc_world::block::SUGAR, n: 1, wear: 0 } }
    if g.len() == 8 && g.iter().all(|&i| i == COBBLE) { return Stack { id: FURNACE, n: 1, wear: 0 } }
    if g.len() == 4 && g.iter().all(|&i| i == COBBLE) { return Stack { id: rc_world::block::STONE_BRICK, n: 4, wear: 0 } }
    // polidas (2x2), arenito (2x2 de areia) e musgosas (pedra + folha)
    { use rc_world::block::*;
        if g.len() == 4 && g.iter().all(|&i| i == g[0]) { if let Some(b) = match g[0] { GRANITE | DIORITE | ANDESITE => Some(g[0] + 1), SAND => Some(SANDSTONE), _ => None } { return Stack { id: b, n: if b == SANDSTONE { 1 } else { 4 }, wear: 0 } } }
        if g.len() == 2 && g.iter().any(|&i| is_leaves(i)) { for (a, b) in [(COBBLE, MOSSY_COBBLE), (STONE_BRICK, MOSSY_BRICK)] { if g.contains(&a) { return Stack { id: b, n: 1, wear: 0 } } } }
    }
    for (item, block) in [(rc_world::block::SNOWBALL, rc_world::block::SNOW), (rc_world::block::BRICK_ITEM, BRICK)] {
        if g.len() == 4 && g.iter().all(|&i| i == item) { return Stack { id: block, n: 1, wear: 0 } }
    }
    if g.len() == 4 && g.iter().all(|&i| is_planks(i)) { return Stack { id: CRAFT_TABLE, n: 1, wear: 0 } }
    // móveis: 5 tábuas → cadeira, 6 → porta, 7 → sofá; 3 tábuas + 2 gravetos → mesa
    if g.len() >= 5 && g.iter().all(|&i| is_planks(i)) {
        use rc_world::block::{CHAIR0, DOOR0, SOFA0, TRAP0};
        match g.len() { 5 => return Stack { id: CHAIR0, n: 2, wear: 0 }, 6 => return Stack { id: DOOR0, n: 1, wear: 0 }, 7 => return Stack { id: SOFA0, n: 1, wear: 0 }, 8 => return Stack { id: TRAP0, n: 2, wear: 0 }, _ => {} }
    }
    if g.len() == 5 && g.iter().filter(|&&i| is_planks(i)).count() == 3 && g.iter().filter(|&&i| i == STICK).count() == 2 { return Stack { id: rc_world::block::TABLE, n: 1, wear: 0 } }
    if let [a] = *g { if is_log(a) { return Stack { id: if log_base(a) == LOG { PLANKS } else { log_base(a) + 3 }, n: 4, wear: 0 } } }
    let fuel = |i| i == COAL_ORE || i == CHARCOAL || i == rc_world::block::COAL;
    let base = |i| is_planks(i) || i == STICK;   // graveto como no vanilla; tábua continua valendo
    if let [a, b] = *g { if fuel(a) && base(b) || fuel(b) && base(a) { return Stack { id: TORCH, n: 4, wear: 0 } } }
    if g.len() >= 2 && g.iter().all(|&i| i == g[0]) {
        if g.len() == 2 { if let Some(id) = rc_world::block::slab_for(g[0]) { return Stack { id, n: 4, wear: 0 } } }
        if g.len() == 3 { if let Some(id) = rc_world::block::stair_for(g[0]) { return Stack { id, n: 4, wear: 0 } } }
    }
    Stack::default()
}
/// Saída de uma grade 3x3 (livro de receitas usa as mesmas regras da fabricação manual).
pub(crate) fn recipe_out(c: &[u16; 9]) -> Stack {
    let out = shaped(c, 3);
    if !out.is_empty() { return out }
    let mut g: Vec<u16> = c.iter().copied().filter(|&i| i != 0).collect(); g.sort();
    recipe(&g)
}
/// XP (em décimos) por item retirado da fornalha, como no 1.12.2.
fn smelt_xp(id: u16) -> u32 {
    use rc_world::block::{CHARCOAL, GOLD_INGOT, IRON_INGOT};
    match id { GOLD_INGOT => 10, IRON_INGOT => 7, STONE => 1, CHARCOAL => 2, i if crate::survival::food_value(i).is_some() => 3, _ => 0 }
}
/// O que quebrar um bloco entrega (None = nada).
pub fn drop_of(id: u16) -> Option<u16> { match id { AIR | BEDROCK | rc_world::block::FIRE => None, i if rc_world::block::is_leaves(i) => None, STONE => Some(COBBLE), rc_world::block::COAL_ORE => Some(rc_world::block::COAL), rc_world::block::DIAMOND_ORE => Some(rc_world::block::DIAMOND), rc_world::block::SNOW => Some(rc_world::block::SNOWBALL), GRASS => Some(DIRT), rc_world::block::FARMLAND => Some(DIRT), i if is_log(i) => Some(log_base(i)), i if is_slab(i) => Some(i - (i - SLAB0) % 2), i if is_stair(i) => Some(i - (i - STAIR0) % 8 + 2), i if is_torch(i) => Some(TORCH), i if rc_world::block::is_bench(i) => Some(rc_world::block::BENCH0), rc_world::block::LAMP_ON => Some(rc_world::block::LAMP_OFF), i if (rc_world::block::FRIDGE0..rc_world::block::SHELF0).contains(&i) => Some(rc_world::block::FRIDGE0), i if (rc_world::block::SHELF0..rc_world::block::EXTRA_END).contains(&i) => Some(rc_world::block::SHELF0), rc_world::block::LINE_Z => Some(rc_world::block::LINE_X), i if rc_world::block::is_furniture(i) => Some(rc_world::block::furniture_base(i)), FURNACE_LIT => Some(FURNACE), i if rc_world::block::is_hopper(i) => Some(rc_world::block::HOPPER0), i if rc_world::block::is_piston(i) => Some(rc_world::block::PISTON), i if rc_world::block::is_head(i) => None, i => Some(i) } }

#[derive(Clone, Debug, PartialEq)]
pub struct Inventory { pub s: [Stack; N], /// segunda mão
    pub off: Stack, pub cursor: Stack, pub furnace: bool, pub wide: bool, /// XP da fornalha ainda não entregue, em décimos de ponto
    pub xp_tenths: u32, /// slots abertos em `CH..` (0 = nenhum baú/funil)
    pub open: usize }

impl Default for Inventory {
    /// Sobrevivência começa sem nada (como no vanilla).
    fn default() -> Self { Self { s: [Stack::default(); N], off: Stack::default(), cursor: Stack::default(), furnace: false, wide: false, xp_tenths: 0, open: 0 } }
}

impl Inventory {
    /// Inventário cheio de blocos (testes e depuração).
    pub fn filled() -> Self {
        let mut i = Self::default();
        for (k, id) in [STONE, DIRT, GRASS, COBBLE, PLANKS, SAND, LOG, LEAVES, BRICK, GRAVEL, COAL_ORE].into_iter().enumerate() { i.s[k] = Stack { id, n: MAX, wear: 0 } }
        i
    }
    /// `inv.txt`: uma linha "slot id quantidade" por pilha.
    pub fn to_text(&self) -> String { let o = self.off; let off = if o.is_empty() { String::new() } else { format!("off {} {} {}\n", o.id, o.n, o.wear) }; off + &self.s.iter().enumerate().filter(|(i, s)| *i < CRAFT && !s.is_empty()).map(|(i, s)| if s.wear > 0 { format!("{i} {} {} {}\n", s.id, s.n, s.wear) } else { format!("{i} {} {}\n", s.id, s.n) }).collect::<String>() }
    pub fn from_text(t: &str, valid: impl Fn(u16) -> bool) -> Self {
        let mut v = Self::default();
        for l in t.lines() {
            if let Some(r) = l.strip_prefix("off ") {
                let mut w = r.split(' ').map(|x| x.parse::<u16>().ok().unwrap_or(0));
                let (id, n, wear) = (w.next().unwrap_or(0), w.next().unwrap_or(0), w.next().unwrap_or(0));
                if n > 0 && valid(id) { v.off = Stack { id, n: n.min(max_of(id) as u16) as u8, wear } }
                continue
            }
            let mut w = l.split(' ').map(|x| x.parse::<u16>().ok());
            if let (Some(Some(i)), Some(Some(id)), Some(Some(n))) = (w.next(), w.next(), w.next()) { if (i as usize) < CRAFT && valid(id) { v.s[i as usize] = Stack { id, n: n.min(max_of(id) as u16) as u8, wear: w.next().flatten().unwrap_or(0) } } }
        }
        v
    }
    fn fix(&mut self) { for s in self.s.iter_mut().chain([&mut self.cursor]) { if s.is_empty() { *s = Stack::default() } } }
    fn accepts(i: usize, id: u16) -> bool {   // cada slot de armadura só recebe a sua peça; saída não recebe
        use rc_world::block::armor_of;
        if (ARMOR..OFF).contains(&i) { return id == 0 || armor_of(id).is_some_and(|a| a.1 == i - ARMOR) }
        id == 0 || !(i == OUT || i == FOUT)
    }
    /// Recalcula a saída da grade de criação.
    pub fn refresh(&mut self) {
        self.fix();
        let mut g: Vec<u16> = self.s[CRAFT..OUT].iter().filter(|s| !s.is_empty()).map(|s| s.id).collect(); g.sort();
        let w = if self.wide { 3 } else { 2 };
        let cells: Vec<u16> = self.s[CRAFT..CRAFT + w * w].iter().map(|s| if s.is_empty() { 0 } else { s.id }).collect();
        let out = shaped(&cells, w);
        self.s[OUT] = if out.is_empty() { recipe(&g) } else { out };
    }
    /// Espaço livre p/ `id` no inventário principal (0..36).
    fn room(&self, id: u16) -> u32 { self.s[..36].iter().map(|s| if s.is_empty() { max_of(id) as u32 } else if s.id == id { max_of(id).saturating_sub(s.n) as u32 } else { 0 }).sum() }
    /// Junta `st` nos slots `order` (primeiro completa pilhas iguais, depois vazios); devolve o que sobrou.
    fn merge(&mut self, mut st: Stack, order: &[usize]) -> Stack {
        for pass in 0..2 { for &k in order {
            if st.is_empty() { return Stack::default() }
            let t = &mut self.s[k];
            if (pass == 0 && !t.is_empty() && t.id == st.id) || (pass == 1 && t.is_empty()) {
                if t.is_empty() { t.id = st.id; t.wear = st.wear; t.n = 0 }
                let m = max_of(st.id).saturating_sub(t.n).min(st.n); t.n += m; st.n -= m;
            }
        } }
        if st.is_empty() { Stack::default() } else { st }
    }
    /// Pega item (drop de bloco): hotbar primeiro. false = não coube.
    pub fn give(&mut self, id: u16) -> bool {
        if self.room(id) == 0 { return false }
        let order: Vec<usize> = (0..36).collect(); self.merge(Stack { id, n: 1, wear: 0 }, &order); true
    }
    /// Como `give`, mas mantém o desgaste.
    pub fn give_stack(&mut self, st: Stack) -> bool {
        if self.room(st.id) == 0 { return false }
        let order: Vec<usize> = (0..36).collect(); self.merge(Stack { n: 1, ..st }, &order); true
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
        if self.open > 0 {   // baú/funil: shift passa de um lado para o outro
            let order: Vec<usize> = if i < 36 { (CH..CH + self.open).collect() } else { (0..36).collect() };
            self.s[i] = self.merge(st, &order); return
        }
        // fornalha aberta: shift manda para a entrada ou o combustível
        if self.furnace && i < 36 {
            let to = if crate::furnace::result(st.id).is_some() { Some(FIN) } else if crate::furnace::fuel(st.id) > 0 { Some(FFUEL) } else { None };
            if let Some(to) = to { self.s[i] = self.merge(st, &[to]); return }
        }
        // shift numa armadura: veste se o slot da peça estiver livre
        if i < 36 && rc_world::block::is_armor(st.id) {
            let to = ARMOR + rc_world::block::armor_of(st.id).map_or(0, |a| a.1);
            if self.s[to].is_empty() { self.s[to] = st; self.s[i] = Stack::default(); return }
        }
        let order: Vec<usize> = if i < 9 { (9..36).collect() } else if i < 36 { (0..9).collect() } else { (9..36).chain(0..9).collect() };
        self.s[i] = self.merge(st, &order);
    }
    /// Clique do mouse no slot `i`. Retirar da saída da fornalha rende XP.
    pub fn click(&mut self, i: usize, right: bool, shift: bool) {
        let out = self.s[FOUT];
        self.click_slot(i, right, shift);
        if i == FOUT { self.xp_tenths += smelt_xp(out.id) * out.n.saturating_sub(self.s[FOUT].n) as u32 }
    }
    fn click_slot(&mut self, i: usize, right: bool, shift: bool) {
        let (c, s) = (self.cursor, self.s[i]);
        if i == OUT { self.take_out(shift) }
        else if i == FOUT && !shift {   // saída da fornalha: só retira
            if c.is_empty() { self.cursor = s; self.s[i] = Stack::default() }
            else if c.id == s.id && c.n + s.n <= max_of(c.id) { self.cursor.n += s.n; self.s[i] = Stack::default() }
        }
        else if shift { self.quick(i) }
        else if !c.is_empty() && !Self::accepts(i, c.id) {}
        else if !right {
            if c.is_empty() || s.is_empty() || s.id != c.id { self.cursor = s; self.s[i] = c }
            else { let m = max_of(s.id).saturating_sub(s.n).min(c.n); self.s[i].n += m; self.cursor.n -= m }
        } else if c.is_empty() {
            let h = (s.n + 1) / 2; if !s.is_empty() { self.cursor = Stack { id: s.id, n: h, wear: s.wear }; self.s[i].n -= h }
        } else if s.is_empty() { self.s[i] = Stack { id: c.id, n: 1, wear: c.wear }; self.cursor.n -= 1 }
        else if s.id == c.id { if s.n < max_of(s.id) { self.s[i].n += 1; self.cursor.n -= 1 } }
        else { self.cursor = s; self.s[i] = c }
        self.refresh();
    }
    /// Arrastar segurando: divide o cursor entre os slots (direito = 1 em cada).
    pub fn spread(&mut self, slots: &[usize], right: bool) {
        let id = self.cursor.id;
        let each = if right { 1 } else { self.cursor.n / slots.len().max(1) as u8 };
        for &i in slots {
            let m = each.min(self.cursor.n).min(max_of(id).saturating_sub(self.s[i].n));
            if m > 0 { self.s[i] = Stack { id, n: self.s[i].n + m, wear: self.cursor.wear }; self.cursor.n -= m }
        }
        if self.cursor.n == 0 { self.cursor = Stack::default() }
        self.refresh();
    }
    /// O slot `i` aceita entrar no arrasto do item `id`?
    pub fn paintable(&self, i: usize, id: u16) -> bool { i != OUT && i != FOUT && Self::accepts(i, id) && (self.s[i].is_empty() || self.s[i].id == id) }
    /// Clique num item do catálogo criativo: pega 1 (shift = pilha na hotbar); outro item no cursor é descartado.
    pub fn pick(&mut self, id: u16, shift: bool) {
        if shift { let k = (0..9).find(|&k| self.s[k].is_empty()); if let Some(k) = k { self.s[k] = Stack { id, n: max_of(id), wear: 0 } } }
        else if self.cursor.is_empty() { self.cursor = Stack { id, n: 1, wear: 0 } }
        else if self.cursor.id == id { self.cursor.n = (self.cursor.n + 1).min(max_of(id)) }
        else { self.cursor = Stack::default() }
    }
    /// Duplo clique: reúne no cursor todas as pilhas do mesmo item.
    pub fn collect(&mut self) {
        if self.cursor.is_empty() { return }
        for k in (0..36).chain(CRAFT..OUT).chain(CH..CH + self.open) {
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
/// `table`: 0 inventário, 1 bancada, 2 fornalha, 3 baú, 4 funil.
pub fn slot_xy(i: usize, table: u8) -> Option<(i32, i32)> {
    let k = i.wrapping_sub(CRAFT) as i32;
    if table == 5 {   // baú duplo: 6 linhas; o inventário desce 30 px
        return match i {
            0..=35 => slot_xy(i, 3).map(|(x, y)| (x, y + 30)),
            CH.. if i < N => Some((-2 + 20 * ((i - CH) % 9) as i32, -16 + 20 * ((i - CH) / 9) as i32)),
            _ => None,
        };
    }
    Some(match i {
        0..=8 => (-2 + 20 * i as i32, 148),
        9..=35 => (-2 + 20 * ((i - 9) % 9) as i32, 84 + 20 * ((i - 9) / 9) as i32),
        ARMOR..=OFF if table != 0 => return None,
        ARMOR..=39 => (-2, 20 * (i - ARMOR) as i32),
        OFF => (76, 60),
        CRAFT..OUT if table == 1 => (30 + 20 * (k % 3), 14 + 20 * (k / 3)),
        CRAFT..=44 if table == 0 => (100 + 20 * (k % 2), 20 + 20 * (k / 2)),
        OUT if table < 2 => if table == 1 { (130, 34) } else { (158, 30) },
        FIN if table == 2 => (50, 14),
        FFUEL if table == 2 => (50, 58),
        FOUT if table == 2 => (118, 36),
        CH.. if table == 3 && i < CH + CHN => (-2 + 20 * ((i - CH) % 9) as i32, 14 + 20 * ((i - CH) / 9) as i32),
        CH.. if table == 4 && i < CH + 5 => (38 + 20 * (i - CH) as i32, 36),
        _ => return None,
    })
}
pub fn scale(h: u32) -> f32 { rc_core::settings::gui_scale(h) }   // mesma escala dos menus
pub(crate) fn origin(w: u32, h: u32) -> (f32, f32) { let s = scale(h); ((w as f32 - 176.0 * s) / 2.0, (h as f32 - 166.0 * s) / 2.0) }
/// Slot sob o ponto (x, y) em pixels.
pub fn slot_at(w: u32, h: u32, x: f32, y: f32, table: u8) -> Option<usize> {
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    (0..N).find(|&i| { let Some((sx, sy)) = slot_xy(i, table) else { return false }; let (a, b) = (ox + sx as f32 * s, oy + sy as f32 * s); x >= a && x < a + 18.0 * s && y >= b && y < b + 18.0 * s })
}
fn item(b: &mut Batch, x: f32, y: f32, s: f32, st: Stack, bl: &rc_world::Blocks) {
    if st.is_empty() { return }
    crate::hud::icon(b, x + s, y + s, s, st.id, bl);
    if st.n > 1 { let t = st.n.to_string(); put_text(b, x + (17.0 - crate::font::width(&t) - 1.0) * s, y + 9.0 * s, s, &t, 0xFFFFFFFF) }
}
// mesmo estilo da hotbar (`hud.rs`): quadrado translúcido; o apontado ganha a borda clara fina
use crate::hud::{ring, SELECTED, SLOT};
const TEXT: u32 = 0x404040FF;
/// Moldura cinza do 1.12.2: contorno preto, luz em cima/esquerda e sombra embaixo/direita.
fn window(b: &mut Batch, x: f32, y: f32, w: f32, h: f32, s: f32) {
    quad(b, x + s, y, x + w - s, y + h, 0x000000FF);
    quad(b, x, y + s, x + w, y + h - s, 0x000000FF);
    bevel(b, x + s, y + s, w - 2.0 * s, h - 2.0 * s, s, [0xFFFFFFFF, 0x555555FF, 0xC6C6C6FF]);
}
/// Retângulo em relevo: [borda de cima/esquerda, borda de baixo/direita, miolo].
fn bevel(b: &mut Batch, x: f32, y: f32, w: f32, h: f32, s: f32, [light, dark, fill]: [u32; 3]) {
    quad(b, x, y, x + w, y + h, fill);
    quad(b, x, y, x + w - s, y + s, light);
    quad(b, x, y, x + s, y + h - s, light);
    quad(b, x + s, y + h - s, x + w, y + h, dark);
    quad(b, x + w - s, y + s, x + w, y + h, dark);
}
/// Slot 18x18; `sel` = borda clara, como o item escolhido na hotbar.
fn slot(b: &mut Batch, x: f32, y: f32, s: f32, sel: bool) {
    bevel(b, x, y, 18.0 * s, 18.0 * s, s, [0x373737FF, 0xFFFFFFFF, 0x8B8B8BFF]);
    if sel { quad(b, x + s, y + s, x + 17.0 * s, y + 17.0 * s, 0xFFFFFF60) }
}
/// Tela do inventário: escurece o mundo, painel, slots, itens, destaque e item do cursor.
pub fn gui(w: u32, h: u32, inv: &Inventory, cur: (f32, f32), bl: &rc_world::Blocks, creative: bool, table: u8, (fire, cook): (f32, f32)) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000090);
    let r = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32| quad(b, ox + x0 * s, oy + y0 * s, ox + x1 * s, oy + y1 * s, c);
    let (up, down) = if table == 5 { (28.0, 30.0) } else { (0.0, 0.0) };
    window(&mut b, ox - 8.0 * s, oy - (6.0 + up) * s, 192.0 * s, (178.0 + up + down) * s, s);
    quad(&mut b, ox - 2.0 * s, oy + (145.0 + down) * s, ox + 178.0 * s, oy + (146.0 + down) * s, 0x555555FF);   // separa a barra rápida
    if table == 0 {
    r(&mut b, 20.0, 0.0, 73.0, 78.0, 0x000000FF);   // prévia do jogador
    }
    if table < 3 {
    let (ax, ay) = match table { 0 => (0.0, 0.0), 1 => (-40.0, 4.0), _ => (-55.0, 6.0) };   // seta
    r(&mut b, 141.0 + ax, 37.0 + ay, 148.0 + ax, 41.0 + ay, 0x8B8B8BFF); for (a, y0, y1) in [(148.0, 33.0, 45.0), (150.0, 35.0, 43.0), (152.0, 37.0, 41.0)] { r(&mut b, a + ax, y0 + ay, a + ax + 2.0, y1 + ay, 0x8B8B8BFF) }   // seta da receita
    }
    if table == 2 {
        r(&mut b, 52.0, 36.0, 66.0, 54.0, SLOT); r(&mut b, 54.0, 54.0 - 16.0 * fire, 64.0, 54.0, 0xF28A1BFF);   // chama
        r(&mut b, 86.0, 43.0, 86.0 + 24.0 * cook, 47.0, 0x6FCF7AFF);   // progresso
    }
    let hot = slot_at(w, h, cur.0, cur.1, table);
    for i in 0..N { let Some((x, y)) = slot_xy(i, table) else { continue }; slot(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, hot == Some(i)) }
    const ARMOR_ART: [&[(u8, u8, u8, u8)]; 4] = [
        &[(3, 2, 11, 5), (3, 5, 5, 10), (9, 5, 11, 10)],                  // capacete
        &[(2, 2, 5, 6), (9, 2, 12, 6), (4, 4, 10, 12)],                   // peitoral
        &[(4, 2, 10, 5), (4, 5, 6, 12), (8, 5, 10, 12)],                  // calça
        &[(3, 4, 6, 11), (8, 4, 11, 11), (2, 8, 3, 11), (11, 8, 12, 11)], // botas
    ];
    for (k, art) in ARMOR_ART.iter().enumerate() {
        if table == 0 && inv.s[ARMOR + k].is_empty() { let Some((x, y)) = slot_xy(ARMOR + k, 0) else { continue }; for &(a, c, d, e) in *art { r(&mut b, (x + 2 + a as i32) as f32, (y + 2 + c as i32) as f32, (x + 2 + d as i32) as f32, (y + 2 + e as i32) as f32, 0xFFFFFF38) } }
    }
    if table < 2 && !creative { crate::invui::side(&mut b, (ox, oy), s, inv, table == 1, cur, w as f32, bl) }
    if creative { tabs(&mut b, (ox, oy), s, SURVIVAL, bl) }
    let over_trash = creative && creative_at(w, h, SURVIVAL, cur.0, cur.1) == Pick::Trash;
    if creative { trash(&mut b, ox + TRASH_BAG.0 as f32 * s, oy + TRASH_BAG.1 as f32 * s, s, over_trash) }
    crate::font::draw_ex(&mut b, ox + match table { 0 => 100.0, 1 => 30.0, 3 => 0.0, 4 => 38.0, 5 => -2.0, _ => 50.0 } * s, oy + match table { 0 => 8.0, 5 => -28.0, _ => 2.0 } * s, s, ["Fabricar", "Bancada", "Fornalha", "Baú", "Funil", "Baú grande"][table as usize], TEXT, false);
    for i in 0..N { let Some((x, y)) = slot_xy(i, table) else { continue }; item(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, inv.s[i], bl) }
    item(&mut b, cur.0 - 9.0 * s, cur.1 - 9.0 * s, s, inv.cursor, bl);
    if inv.cursor.is_empty() && over_trash { crate::hud::tooltip(&mut b, w as f32, s, cur, "Lixeira (Shift: limpa tudo)") }
    if inv.cursor.is_empty() { if let Some(i) = slot_at(w, h, cur.0, cur.1, table) { if !inv.s[i].is_empty() { crate::hud::tooltip(&mut b, w as f32, s, cur, crate::hud::item_name(inv.s[i].id)) } } }
    b
}

// ---------- Criativo (178x154): abas em cima, catálogo 9x5, hotbar embaixo ----------
pub const SURVIVAL: usize = 4;
/// (nome, ícone, itens). A aba `SURVIVAL` mostra o inventário comum.
/// Cada grupo começa numa linha nova do catálogo (0 = casa vazia).
fn rows(groups: &[&[u16]]) -> Vec<u16> {
    let mut v = Vec::new();
    for g in groups { v.extend_from_slice(g); v.resize(v.len().next_multiple_of(9), 0); }
    v
}
/// (nome, ícone). A aba `SURVIVAL` mostra o inventário comum.
const TABS: [(&str, u16); 8] = [("Blocos", 2), ("Ferramentas e armaduras", ITEM0 + 21), ("Natureza", POPPY), ("Comida e materiais", ITEM0 + 82), ("Mochila", PLANKS),
    ("Madeira e pedra", STAIR0 + 2), ("Ovos de spawn", rc_world::block::COW_EGG), ("Móveis e máquinas", rc_world::block::TABLE)];
static ITEMS: std::sync::LazyLock<[Vec<u16>; 8]> = std::sync::LazyLock::new(|| [
    // Blocos: terreno, minérios, luz e outros
    {
        use rc_world::block::{ASPHALT, BENCH0, CONCRETE0, LINE_X, SIDEWALK, STREET_LAMP, STREET_POST};
        let deco = |a: u16, n: u16| (a..a + n).collect::<Vec<u16>>();
        let concrete: Vec<u16> = (CONCRETE0..CONCRETE0 + 16).collect();
        rows(&[&[2, 3, 179, 7, 8, 129, 128, 6], &[12, 13, 14, 15, 327, 275], &[175, 262, 263, 277, 276], &[ASPHALT, LINE_X, SIDEWALK, STREET_POST, STREET_LAMP, BENCH0], &concrete[..8], &concrete[8..], &deco(rc_world::block::SAPLING0, 5), &[rc_world::block::BONE_MEAL, rc_world::block::LAMP_OFF], &deco(rc_world::block::GLASS0, 17), &deco(rc_world::block::PANE0, 17), &deco(rc_world::block::WOOL0, 16), &deco(rc_world::block::CLAY0, 16), &deco(rc_world::block::LUMI0, 16), &[rc_world::block::COFFEE, rc_world::block::STOOL, rc_world::block::FRIDGE0, rc_world::block::SHELF0]])
    },
    // Ferramentas: um material por linha (espada, picareta, machado, pá, enxada, martelo)
    {
        let mut v = Vec::new();
        for m in 0..5 { let t = ITEM0 + m * 5; v.extend(rows(&[&[t, t + 1, t + 2, t + 3, t + 4, 1093 + m]])); }
        for m in 0..5 { let t = 1120 + m * 5; v.extend(rows(&[&[t, t + 1, t + 2, t + 3, t + 4]])); }   // encantadas
        v.extend(rows(&[&[1146, 1147, 1148, 1149, 0, 1064, 1065, 1066, 1067], &[1068, 1069, 1070, 1071, 0, 1072, 1073, 1074, 1075], &[1088, 1089, 1090, 1150, 1104, 1105, 1106]]));
        v
    },
    // Natureza: flores, plantas, sementes e plantações
    rows(&[&[17, 18, 264, 265, 266, 267, 268, 269, 270], &[271, 272, 273, 16, 232], &[1033, 1034, 1035, 1036], &[178, 182, 186, 189]]),
    // Comida (cru em cima do assado) e materiais
    rows(&[&[1031, 1041, 1042, 1043, 1044, 1045, 1046, 1047, 1059], &[1040, 1048, 1049, 1050, 1051, 1052, 1053, 1054, 1060],
        &[1061, 1101, 1107, 1118, 1079, 1084, 1085, 1086, 1109], &[1062, 1102, 1108, 1119, 1080],
        &[1063, 1081, 1037, 1038, 1039, 1082, 1087, 1091, 1092], &[1077, 1078, 1076, 1145, 1030, 1032, 1029], &[1026, 1027, 1028]]),
    Vec::new(),
    // Uma espécie por linha: tronco, tábuas, laje, escada, folhas, galho. Depois as pedras: bloco, laje, escada.
    rows(&[&[9, 5, 46, 66, 10, 139], &[26, 29, 48, 74, 133, 145], &[30, 33, 50, 82, 134, 151], &[34, 37, 52, 90, 135, 157], &[38, 41, 54, 98, 136, 163],
        &[42, 45, 56, 106, 137, 169], &[278, 281, 320, 410, 274], &[282, 285, 322, 418, 290], &[286, 289, 324, 426, 291],
        &[1, 60], &[4, 58, 114, 0, 0, 299, 314, 386], &[138, 318, 402, 0, 0, 326, 316, 394], &[11, 62, 122],
        &[292, 300, 330, 0, 0, 293, 302, 338], &[294, 304, 346, 0, 0, 295, 306, 354], &[296, 308, 362, 0, 0, 297, 310, 370], &[298, 312, 378]]),
    rows(&[&[1025, 1055, 1056, 1057, 1058, 1098, 1099, 1100, 1103]]),
    // Móveis, máquinas e explosivos
    rows(&[&[191, 192, 196, 200, 216, 21], &[130, 131, 183, 233, 239, 432], &[190, 256, 257, 258, 259, 260]]),
]);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick { Tab(usize), Item(u16), Slot(usize), Trash, Panel, Outside }
/// Aba de busca (todos os itens).
pub const SEARCH: usize = TABS.len();
/// Itens da aba (na busca: todos, filtrados pelo texto).
pub fn tab_items(tab: usize) -> Vec<u16> {
    if tab != SEARCH { return ITEMS[tab].clone() }
    let q = crate::invui::plain(&crate::invui::CAT.lock().unwrap().query);
    let mut out: Vec<u16> = Vec::new();
    for &id in ITEMS.iter().flatten() {
        if id != 0 && !out.contains(&id) && crate::invui::plain(crate::hud::item_name(id)).contains(&q) { out.push(id) }
    }
    out
}
/// Itens visíveis (9x5) conforme a rolagem.
fn page(tab: usize) -> Vec<u16> {
    let all = tab_items(tab);
    let row = { let mut c = crate::invui::CAT.lock().unwrap(); c.scroll = c.scroll.min(all.len().div_ceil(9).saturating_sub(5)); c.scroll };
    all.into_iter().skip(row * 9).take(PAGE).collect()
}

/// Abas: coluna à esquerda (Mochila no topo, Busca embaixo).
/// Como no 1.12.2: uma fileira de abas em cima e outra embaixo (que acompanha a altura da janela).
fn tab_xy(i: usize, sel: usize) -> (i32, i32) {
    const TOP: [usize; 5] = [0, 5, 2, 7, SEARCH];
    const BOTTOM: [usize; 4] = [1, 3, 6, SURVIVAL];
    let x = |k: usize, n: usize| if k + 1 == n { 164 } else { -9 + 24 * k as i32 };
    match TOP.iter().position(|&t| t == i) {
        Some(k) => (x(k, 5), -28),
        None => (x(BOTTOM.iter().position(|&t| t == i).unwrap_or(0), 4), if sel == SURVIVAL { 172 } else { 130 }),
    }
}
/// Catálogo 9x6 e, na mesma altura do sobrevivência, a barra rápida.
fn cell(k: usize) -> (i32, i32) { if k < PAGE { (18 * (k % 9) as i32, 12 + 18 * (k / 9) as i32) } else { (18 * (k - PAGE) as i32, 108) } }
const PAGE: usize = 45;
const TRASH: (i32, i32) = (166, 108);
/// Na aba Mochila a barra rápida ocupa a largura toda: a lixeira fica abaixo da saída da fabricação.
const TRASH_BAG: (i32, i32) = (158, 60);
fn trash(b: &mut Batch, x: f32, y: f32, s: f32, sel: bool) {
    slot(b, x, y, s, sel);
    for (a, c, d, e) in [(5.0, 6.0, 13.0, 15.0), (4.0, 4.0, 14.0, 5.0), (7.0, 3.0, 11.0, 4.0)] { quad(b, x + a * s, y + c * s, x + d * s, y + e * s, 0xC85050FF) }
}

pub fn creative_at(w: u32, h: u32, tab: usize, x: f32, y: f32) -> Pick {
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    let (px, py) = (((x - ox) / s).floor() as i32, ((y - oy) / s).floor() as i32);
    let inside = |(a, b): (i32, i32), cw: i32, ch: i32| px >= a && px < a + cw && py >= b && py < b + ch;
    if let Some(i) = (0..=SEARCH).find(|&i| inside(tab_xy(i, tab), 22, 22)) { return Pick::Tab(i) }
    if tab == SURVIVAL && inside(TRASH_BAG, 18, 18) { return Pick::Trash }
    if tab == SURVIVAL { if let Some(i) = slot_at(w, h, x, y, 0) { return Pick::Slot(i) } }
    if tab == SURVIVAL { return if inside((-8, -6), 192, 178) { Pick::Panel } else { Pick::Outside } }
    if inside(TRASH, 18, 18) { return Pick::Trash }
    if !inside((-9, -6), 195, 136) { return Pick::Outside }
    match (0..PAGE + 9).find(|&k| inside(cell(k), 18, 18)) {
        Some(k) if k >= PAGE => Pick::Slot(k - PAGE),
        Some(k) => page(tab).get(k).filter(|&&id| id != 0).map_or(Pick::Panel, |&id| Pick::Item(id)),
        None => Pick::Panel,
    }
}
/// Botão de categoria: um slot da hotbar; o escolhido fica claro e com borda.
fn tabs(b: &mut Batch, (ox, oy): (f32, f32), s: f32, sel: usize, bl: &rc_world::Blocks) {
    for (i, t) in TABS.iter().copied().chain([("Busca", rc_world::block::PAPER)]).enumerate() {
        let (x, y) = tab_xy(i, sel);
        let (x, y) = (ox + x as f32 * s, oy + y as f32 * s);
        window(b, x, y, 22.0 * s, 22.0 * s, s);
        if i != sel { quad(b, x + 2.0 * s, y + 2.0 * s, x + 20.0 * s, y + 20.0 * s, 0x00000050) }
        crate::hud::icon(b, x + 3.0 * s, y + 3.0 * s, s, t.1, bl);
    }
}
pub fn creative_gui(w: u32, h: u32, tab: usize, inv: &Inventory, cur: (f32, f32), bl: &rc_world::Blocks) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = scale(h);
    let (ox, oy) = origin(w, h);
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000090);
    window(&mut b, ox - 9.0 * s, oy - 6.0 * s, 195.0 * s, 136.0 * s, s);
    tabs(&mut b, (ox, oy), s, tab, bl);
    let items = page(tab);
    let all = tab_items(tab);
    let total = all.len();
    let count = all.iter().filter(|&&id| id != 0).count();
    let title = if tab == SEARCH { "Busca: ".into() } else { TABS[tab].0.to_string() };
    crate::font::draw_ex(&mut b, ox - 2.0 * s, oy + 2.0 * s, s, &title, TEXT, false);
    if tab == SEARCH {
        let q = crate::invui::CAT.lock().unwrap().query.clone();
        let x = ox - 2.0 * s + (crate::font::width(&title) + 1.0) * s;
        q.draw(&mut b, x, oy + 2.0 * s, s, 110.0 * s, TEXT, false);
        crate::font::draw_ex(&mut b, x + (crate::font::width(&q).min(110.0) + 8.0) * s, oy + 2.0 * s, s, &format!("({count})"), TEXT, false);
    }
    // barra de rolagem
    let rows = total.div_ceil(9).max(5) as f32;
    let at = crate::invui::CAT.lock().unwrap().scroll as f32;
    bevel(&mut b, ox + 168.0 * s, oy + 12.0 * s, 12.0 * s, 90.0 * s, s, [0x373737FF, 0xFFFFFFFF, 0x8B8B8BFF]);
    bevel(&mut b, ox + 169.0 * s, oy + (13.0 + 88.0 * at / rows) * s, 10.0 * s, 88.0 * 5.0 / rows * s, s, [0xFFFFFFFF, 0x555555FF, 0xC6C6C6FF]);
    // lixeira
    let (tx, ty) = (ox + TRASH.0 as f32 * s, oy + TRASH.1 as f32 * s);
    trash(&mut b, tx, ty, s, creative_at(w, h, tab, cur.0, cur.1) == Pick::Trash);
    let over = creative_at(w, h, tab, cur.0, cur.1);
    let hover = match over { Pick::Item(id) => items.iter().position(|&i| i == id), Pick::Slot(i) => Some(PAGE + i), _ => None };
    for k in 0..PAGE + 9 { let (x, y) = cell(k); slot(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, hover == Some(k)) }
    for k in 0..PAGE + 9 {
        let st = if k >= PAGE { inv.s[k - PAGE] } else { items.get(k).filter(|&&id| id != 0).map_or(Stack::default(), |&id| Stack { id, n: 1, wear: 0 }) };
        let (x, y) = cell(k); item(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, st, bl);
        crate::hud::wear_bar(&mut b, ox + x as f32 * s, oy + y as f32 * s, s, st);
    }
    item(&mut b, cur.0 - 9.0 * s, cur.1 - 9.0 * s, s, inv.cursor, bl);
    if inv.cursor.is_empty() {
        let name = match over { Pick::Item(id) => Some(crate::hud::item_name(id)), Pick::Slot(i) if !inv.s[i].is_empty() => Some(crate::hud::item_name(inv.s[i].id)), Pick::Tab(i) => Some(TABS.get(i).map_or("Busca", |t| t.0)), Pick::Trash => Some("Lixeira (Shift: limpa a barra)"), _ => None };
        if let Some(n) = name { crate::hud::tooltip(&mut b, w as f32, s, cur, n) }
    }
    b
}

/// Boneco 3D (a skin do jogador) na caixa de prévia do inventário; vira para o lado do cursor.
pub fn doll(b: &mut Batch, w: u32, h: u32, cur: (f32, f32)) {
    let (s, (ox, oy)) = (scale(h), origin(w, h));
    let mut p0 = crate::player::Player::default();
    (p0.pos, p0.prev, p0.cam) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    (p0.yaw, p0.pitch) = (0.0, 0.0);
    let m = crate::model::player(&p0, &crate::anim::Anim::new(&p0).at(1.0), false);
    let yaw = ((cur.0 - (ox + 46.0 * s)) / (90.0 * s)).atan() * 0.8;
    crate::model::project(&m, b, yaw, [ox + 24.0 * s, oy + 5.0 * s, 45.0 * s, 68.0 * s]);
}

#[cfg(test)]
mod shape_tests {
    use super::*;
    #[test] fn bench_slabs_and_stairs() {
        let m = SLAB_MATS[0];
        assert_eq!(shaped(&[0, 0, 0, m, m, m, 0, 0, 0], 3), Stack { id: SLAB0, n: 6, wear: 0 });
        let m = STAIR_MATS[0];
        for g in [[m, 0, 0, m, m, 0, m, m, m], [0, 0, m, 0, m, m, m, m, m]] { assert_eq!(shaped(&g, 3), Stack { id: STAIR0 + 2, n: 4, wear: 0 }) }
    }
}

#[cfg(test)]
mod smelt_tests {
    use super::*;
    #[test] fn furnace_output_gives_xp() {
        let mut v = Inventory::default();
        v.s[FOUT] = Stack { id: rc_world::block::IRON_INGOT, n: 3, wear: 0 };
        v.click(FOUT, false, false);
        assert_eq!(v.xp_tenths, 21);
        v.click(FOUT, false, false);
        assert_eq!(v.xp_tenths, 21);
    }
}
