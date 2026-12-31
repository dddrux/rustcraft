//! Fonte pixel proporcional (estilo vanilla): minúsculas com descendentes, acentos (á à â ã ä é è ê ë í ì î ï ó ò ô õ ö ú ù û ü ç ñ) e largura por letra.
//! Célula de 5 colunas × 10 linhas: 0 = acento, 1..7 = corpo (maiúscula = 7 linhas), 8..9 = descendente. Desenhada 1 linha acima de `y`.
use crate::hud::{glyph, quad};
use rc_gfx::Batch;

const ACC: &str = "áàâãäéèêëíìîïóòôõöúùûüçñ";
const BASE: &str = "aaaaaeeeeiiiiooooouuuucn";
const MARK: [u8; 24] = [1, 2, 3, 4, 5, 1, 2, 3, 5, 1, 2, 3, 5, 1, 2, 3, 4, 5, 1, 2, 3, 5, 6, 4];   // 1 agudo 2 grave 3 circunflexo 4 til 5 trema 6 cedilha

/// Minúsculas: 2 linhas de haste, 5 de corpo, 2 de descendente (linhas 1..9).
fn lower(c: char) -> Option<[u8; 9]> {
    Some(match c {
        'a' => [0, 0, 14, 1, 15, 17, 15, 0, 0], 'b' => [16, 16, 30, 17, 17, 17, 30, 0, 0], 'c' => [0, 0, 14, 17, 16, 17, 14, 0, 0],
        'd' => [1, 1, 15, 17, 17, 17, 15, 0, 0], 'e' => [0, 0, 14, 17, 31, 16, 14, 0, 0], 'f' => [6, 8, 28, 8, 8, 8, 8, 0, 0],
        'g' => [0, 0, 15, 17, 17, 17, 15, 1, 14], 'h' => [16, 16, 22, 25, 17, 17, 17, 0, 0], 'i' => [16, 0, 16, 16, 16, 16, 16, 0, 0],
        'ı' => [0, 0, 16, 16, 16, 16, 16, 0, 0], 'j' => [2, 0, 2, 2, 2, 2, 2, 2, 12], 'k' => [16, 16, 18, 20, 24, 20, 18, 0, 0],
        'l' => [16, 16, 16, 16, 16, 16, 16, 0, 0], 'm' => [0, 0, 26, 21, 21, 21, 21, 0, 0], 'n' => [0, 0, 22, 25, 17, 17, 17, 0, 0],
        'o' => [0, 0, 14, 17, 17, 17, 14, 0, 0], 'p' => [0, 0, 30, 17, 17, 17, 30, 16, 16], 'q' => [0, 0, 15, 17, 17, 17, 15, 1, 1],
        'r' => [0, 0, 22, 25, 16, 16, 16, 0, 0], 's' => [0, 0, 15, 16, 14, 1, 30, 0, 0], 't' => [8, 8, 28, 8, 8, 8, 6, 0, 0],
        'u' => [0, 0, 17, 17, 17, 19, 13, 0, 0], 'v' => [0, 0, 17, 17, 17, 10, 4, 0, 0], 'w' => [0, 0, 17, 17, 21, 21, 10, 0, 0],
        'x' => [0, 0, 17, 10, 4, 10, 17, 0, 0], 'y' => [0, 0, 17, 17, 17, 17, 15, 1, 14], 'z' => [0, 0, 31, 2, 4, 8, 31, 0, 0],
        _ => return None,
    })
}
/// Pontuação que a fonte antiga não tinha (7 linhas).
fn extra(c: char) -> Option<[u8; 7]> {
    Some(match c {
        '+' => [0, 4, 4, 31, 4, 4, 0], '!' => [4, 4, 4, 4, 4, 0, 4], '?' => [14, 17, 1, 2, 4, 0, 4], ',' => [0, 0, 0, 0, 0, 4, 8],
        '\'' => [4, 4, 8, 0, 0, 0, 0], '_' => [0, 0, 0, 0, 0, 0, 31], '=' => [0, 0, 31, 0, 31, 0, 0], '>' => [8, 4, 2, 1, 2, 4, 8],
        '<' => [1, 2, 4, 8, 4, 2, 1], '[' => [14, 8, 8, 8, 8, 8, 14], ']' => [14, 2, 2, 2, 2, 2, 14], '"' => [10, 10, 0, 0, 0, 0, 0],
        ';' => [0, 4, 0, 0, 0, 4, 8], '|' => [4, 4, 4, 4, 4, 4, 4], '#' => [10, 31, 10, 10, 31, 10, 0],
        _ => return None,
    })
}
fn ext(r: &[u8; 10]) -> u32 { r.iter().filter(|&&b| b != 0).map(|b| 5 - b.trailing_zeros()).max().unwrap_or(0) }

/// Linhas e largura (colunas) do caractere, já encostado à esquerda (dígitos e espaço têm largura fixa).
fn cell(c: char) -> ([u8; 10], u32) {
    let lc = c.to_lowercase().next().unwrap_or(c);
    if let Some(p) = ACC.chars().position(|a| a == lc) {
        let (up, b) = (c.is_uppercase(), BASE.as_bytes()[p] as char);
        let (mut r, w) = cell(if up { b.to_ascii_uppercase() } else if b == 'i' { 'ı' } else { b });
        let (k, cx) = (MARK[p], (w.max(1) as i32 - 1) / 2);
        let put = |row: &mut u8, pat: u8| for d in 0..3i32 { let col = cx - 1 + d; if (0..5).contains(&col) && pat >> (2 - d) & 1 == 1 { *row |= 1u8 << (4 - col) as u32 } };
        let (a, bb) = match k { 1 => (0b001, 0b010), 2 => (0b100, 0b010), 3 => (0b010, 0b101), 4 => (0b011, 0b110), _ => (0b101, 0) };
        match k { 6 => r[8] |= 1u8 << (4 - cx) as u32, 5 if !up => put(&mut r[1], a), _ => { put(&mut r[0], a); if !up { put(&mut r[1], bb) } } }   // maiúscula: só a linha de cima
        return (r, ext(&r));
    }
    let mut r = [0u8; 10];
    if let Some(l) = lower(c) { r[1..].copy_from_slice(&l) } else if let Some(g) = extra(c) { r[1..8].copy_from_slice(&g) } else { r[1..8].copy_from_slice(&glyph(c)) }
    if c == ' ' { return (r, 3) }
    if c.is_ascii_digit() { return (r, 5) }
    let lead = r.iter().filter(|&&b| b != 0).map(|b| b.leading_zeros() - 3).min().unwrap_or(0);
    for b in r.iter_mut() { *b <<= lead }
    let w = ext(&r); (r, if w == 0 { 5 } else { w })
}
/// Texto como retângulos `[x, y, largura, altura]` em pixels, para quem desenha fora do jogo (moldura da janela).
/// `y = 0` é o topo das maiúsculas.
pub fn rects(t: &str, s: i32) -> Vec<[i32; 4]> {
    let (mut out, mut cx) = (vec![], 0);
    for ch in t.chars() {
        let (r, w) = cell(ch);
        for (i, bits) in r.iter().enumerate() { for k in 0..5 {
            if bits >> (4 - k) & 1 == 1 { out.push([(cx + k) * s, (i as i32 - 1) * s, s, s]) }
        } }
        cx += w as i32 + 1;
    }
    out
}
/// Largura do texto em unidades (multiplique pela escala).
pub fn width(t: &str) -> f32 { (t.chars().map(|c| cell(c).1 + 1).sum::<u32>() as f32 - 1.0).max(0.0) }
/// Texto com sombra; `s` = escala, (x, y) = canto superior esquerdo da linha das maiúsculas.
pub fn draw(b: &mut Batch, x: f32, y: f32, s: f32, t: &str, col: u32) { draw_ex(b, x, y, s, t, col, true) }
/// Igual a `draw`, com a sombra opcional (rótulos de painel vanilla não têm).
pub fn draw_ex(b: &mut Batch, x: f32, y: f32, s: f32, t: &str, col: u32, shadow: bool) {
    for (pass, c) in [(1.0, (col >> 1) & 0x7F7F7F00 | 0x000000A0), (0.0, col)].into_iter().skip(!shadow as usize) {
        let mut cx = 0.0;
        for ch in t.chars() {
            let (r, w) = cell(ch);
            for (i, bits) in r.iter().enumerate() { for k in 0..5 {
                if bits >> (4 - k) & 1 == 1 { let (px, py) = (x + (cx + k as f32 + pass) * s, y + (i as f32 - 1.0 + pass) * s); quad(b, px, py, px + s, py + s, c) }
            } }
            cx += w as f32 + 1.0;
        }
    }
}
