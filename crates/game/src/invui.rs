//! Extras do inventário: painéis, livro de receitas (sobrevivência/bancada), organizar e estado do catálogo criativo.
use crate::hud::{put_text, quad, ring};
use crate::inv::{max_of, recipe_out, Inventory, Stack, CRAFT};
use rc_gfx::Batch;
use rc_world::block::*;

/// Rolagem e busca do catálogo criativo; rolagem do livro de receitas.
#[derive(Default)]
pub struct Cat { pub scroll: usize, pub query: crate::edit::Field, pub book: usize }
pub static CAT: std::sync::Mutex<Cat> = std::sync::Mutex::new(Cat { scroll: 0, query: crate::edit::Field::new(), book: 0 });

/// Fundo de grupo no estilo da hotbar: só um véu translúcido, sem bordas.
pub fn panel(b: &mut Batch, x: f32, y: f32, w: f32, h: f32, s: f32) {
    quad(b, x + s, y, x + w - s, y + h, 0x00000060);   // cantos cortados em 1 px
    quad(b, x, y + s, x + s, y + h - s, 0x00000060);
    quad(b, x + w - s, y + s, x + w, y + h - s, 0x00000060);
}

/// Sem acentos e em minúsculas, para a busca.
pub fn plain(t: &str) -> String {
    t.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', c => c }).collect()
}

/// Uma receita possível: saída e o que consome (id, quantidade).
pub struct Craft { pub out: Stack, need: Vec<(u16, u32)> }

fn count(inv: &Inventory, id: u16) -> u32 { inv.s[..36].iter().filter(|s| s.id == id).map(|s| s.n as u32).sum() }

/// Receitas que o inventário consegue fazer agora (`wide` = bancada 3x3).
pub fn craftable(inv: &Inventory, wide: bool) -> Vec<Craft> {
    // m = material da vez, s = graveto; as demais letras são ingredientes fixos
    const P: [&str; 33] = ["m", "m../m..", "ss./ss.", "mm./mm.", "mmm", "mm.", "mmm/mm.", "mmm/mmm", "mmm/mmm/m..", "mmm/mmm/mm.", "mmm/m.m/mmm",
        "mmm/.s./.s.", "m../m../s..", "mm./ms./.s.", "m../s../s..", "mm./.s./.s.", "mmm/msm/.s.", "mmm/m.m", "m.m/mmm/mmm", "mmm/m.m/m.m", "m.m/m.m",
        "mmm/...", "m../mm./mmm", "c../s..", "c../m..", "mmm/ms./s..", "fi.", "iii/.F.", "ti.", "bN.", "iii/.f.", "iii/idi/iii", "mmm/ss."];
    let mats: Vec<u16> = { let mut v: Vec<u16> = inv.s[..36].iter().filter(|s| !s.is_empty()).map(|s| s.id).collect(); v.sort(); v.dedup(); v };
    let mut out: Vec<Craft> = Vec::new();
    for &m in &mats {
        for p in P {
            let mut cells = [0u16; 9];
            for (y, row) in p.split('/').enumerate() {
                for (x, c) in row.chars().enumerate() {
                    cells[y * 3 + x] = match c { 'm' => m, 's' => STICK, 'c' => COAL, 'f' => FLINT, 'F' => FLINT_STEEL, 'i' => IRON_INGOT, 't' => TORCH, 'b' => BAZOOKA, 'N' => NUKE, 'd' => DIAMOND, _ => 0 };
                }
            }
            let small = (0..9).all(|k| cells[k] == 0 || (k % 3 < 2 && k < 6));
            if !small && !wide { continue }
            let r = recipe_out(&cells);
            if r.is_empty() || out.iter().any(|c| c.out.id == r.id) { continue }
            let mut need: Vec<(u16, u32)> = Vec::new();
            for &id in cells.iter().filter(|&&i| i != 0) {
                match need.iter_mut().find(|n| n.0 == id) { Some(n) => n.1 += 1, None => need.push((id, 1)) }
            }
            if need.iter().all(|&(id, n)| count(inv, id) >= n) { out.push(Craft { out: r, need }) }
        }
    }
    for (need, id, n) in crate::urban_recipes::table() {
        let need: Vec<(u16, u32)> = need.iter().map(|&(i, q)| (i, q as u32)).collect();
        if (wide || need.iter().map(|x| x.1).sum::<u32>() <= 4) && !out.iter().any(|c| c.out.id == *id) && need.iter().all(|&(i, q)| count(inv, i) >= q) {
            out.push(Craft { out: Stack { id: *id, n: *n, wear: 0 }, need });
        }
    }
    out.sort_by_key(|c| c.out.id);
    out
}

/// Fabrica direto do inventário. `false` = sem espaço (nada muda).
pub fn craft(inv: &mut Inventory, c: &Craft) -> bool {
    let mut t = inv.clone();
    for &(id, mut n) in &c.need {
        for s in t.s[..36].iter_mut().rev() {
            if s.id != id || n == 0 { continue }
            let k = n.min(s.n as u32); s.n -= k as u8; n -= k;
            if s.n == 0 { *s = Stack::default() }
        }
        if n > 0 { return false }
    }
    for _ in 0..c.out.n { if !t.give(c.out.id) { return false } }
    t.refresh();
    *inv = t;
    true
}

/// Junta pilhas e ordena a mochila (a barra rápida não muda).
pub fn sort(inv: &mut Inventory) {
    let mut all: Vec<Stack> = inv.s[9..36].iter().copied().filter(|s| !s.is_empty()).collect();
    all.sort_by_key(|s| s.id);
    let mut out: Vec<Stack> = Vec::new();
    for mut s in all {
        if let Some(l) = out.last_mut().filter(|l| l.id == s.id) { let k = max_of(s.id).saturating_sub(l.n).min(s.n); l.n += k; s.n -= k }
        if s.n > 0 { out.push(s) }
    }
    for k in 9..36 { inv.s[k] = out.get(k - 9).copied().unwrap_or_default() }
    const _: () = assert!(CRAFT > 36);
}

// ---- painel lateral (coordenadas do painel 176x166): 4 colunas x 6 linhas + botão Organizar ----
pub const COLS: usize = 4; pub const LINES: usize = 6;
pub enum Side { Recipe(usize), Sort, Panel }
fn cell(k: usize) -> (f32, f32) { (-94.0 + 19.0 * (k % COLS) as f32, 16.0 + 19.0 * (k / COLS) as f32) }

/// O que há sob o cursor no painel lateral (`None` = fora dele).
pub fn side_at((ox, oy): (f32, f32), s: f32, (x, y): (f32, f32)) -> Option<Side> {
    let (px, py) = ((x - ox) / s, (y - oy) / s);
    if (98.0..176.0).contains(&px) && (62.0..78.0).contains(&py) { return Some(Side::Sort) }
    if !(-100.0..-14.0).contains(&px) || !(-6.0..172.0).contains(&py) { return None }
    let first = CAT.lock().unwrap().book * COLS;
    Some((0..COLS * LINES).find(|&k| { let (a, b) = cell(k); px >= a && px < a + 18.0 && py >= b && py < b + 18.0 }).map_or(Side::Panel, |k| Side::Recipe(first + k)))
}

pub fn side(b: &mut Batch, (ox, oy): (f32, f32), s: f32, inv: &Inventory, wide: bool, cur: (f32, f32), w: f32, bl: &rc_world::Blocks) {
    let list = craftable(inv, wide);
    panel(b, ox - 100.0 * s, oy - 6.0 * s, 86.0 * s, 178.0 * s, s);
    put_text(b, ox - 94.0 * s, oy + 2.0 * s, s, "Receitas", 0xFFFFFFFF);
    let first = { let mut c = CAT.lock().unwrap(); c.book = c.book.min(list.len().div_ceil(COLS).saturating_sub(LINES)); c.book * COLS };
    let over = side_at((ox, oy), s, cur);
    for k in 0..COLS * LINES {
        let (x, y) = cell(k);
        let (x, y) = (ox + x * s, oy + y * s);
        quad(b, x, y, x + 18.0 * s, y + 18.0 * s, crate::hud::SLOT);
        if matches!(over, Some(Side::Recipe(i)) if i == first + k) { ring(b, x, y, 18.0 * s, 18.0 * s, s, crate::hud::SELECTED) }
        if let Some(c) = list.get(first + k) {
            crate::hud::icon(b, x + s, y + s, s, c.out.id, bl);
            if c.out.n > 1 { put_text(b, x + 10.0 * s, y + 9.0 * s, s, &c.out.n.to_string(), 0xFFFFFFFF) }
        }
    }
    let y = oy + 62.0 * s;
    quad(b, ox + 98.0 * s, y, ox + 176.0 * s, y + 16.0 * s, crate::hud::SLOT);
    if matches!(over, Some(Side::Sort)) { ring(b, ox + 98.0 * s, y, 78.0 * s, 16.0 * s, s, crate::hud::SELECTED) }
    put_text(b, ox + 103.0 * s, y + 4.0 * s, s, "Organizar (R)", 0xFFFFFFFF);
    if list.is_empty() { put_text(b, ox - 94.0 * s, oy + 152.0 * s, s, "Junte itens", 0x9098B0FF) }
    if let Some(Side::Recipe(i)) = over {
        if let Some(c) = list.get(i) { crate::hud::tooltip(b, w, s, cur, crate::hud::item_name(c.out.id)) }
    }
}
