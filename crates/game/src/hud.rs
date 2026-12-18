use rc_gfx::{Batch, Pipeline, Vertex};

pub(crate) fn quad(b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) {
    let i = b.vertices.len() as u32;
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba: c, tile: 0 }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

/// Cor provisória por id de bloco (RGBA) até existir atlas de texturas.
pub const PAL: [u32; 16] = [0, 0x808080FF, 0x5D9C3CFF, 0x866043FF, 0x7A7A7AFF, 0x9C7F4EFF, 0x333333FF, 0xDBCB8EFF, 0x7F7B77FF, 0x5A4421FF, 0x377F1FFF, 0xA84F3BFF, 0x3A3A3AFF, 0xC49A7CFF, 0xE6C93AFF, 0x3CC8D4FF];

/// HUD em pixels: mira + hotbar (182x22 como no vanilla, escala inteira).
pub fn hud(w: u32, h: u32, sel: usize, items: &[u16; 9]) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![] };
    let s = (h / 240).max(1) as f32;
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    quad(&mut b, cx - 4.0 * s, cy - s / 2.0, cx + 4.0 * s, cy + s / 2.0, 0xFFFFFFC0);   // mira: horizontal
    quad(&mut b, cx - s / 2.0, cy - 4.0 * s, cx + s / 2.0, cy + 4.0 * s, 0xFFFFFFC0);   // mira: vertical
    let (x0, y1) = (cx - 91.0 * s, h as f32 - s);
    let y0 = y1 - 22.0 * s;
    quad(&mut b, x0, y0, x0 + 182.0 * s, y1, 0x000000A0);
    for (i, &id) in items.iter().enumerate() {
        let sx = x0 + s * (3.0 + 20.0 * i as f32);
        quad(&mut b, sx, y0 + 3.0 * s, sx + 16.0 * s, y0 + 19.0 * s, 0x8B8B8B60);
        if id != 0 { quad(&mut b, sx + 2.0 * s, y0 + 5.0 * s, sx + 14.0 * s, y0 + 17.0 * s, PAL[(id as usize).min(PAL.len() - 1)]) }
        if i == sel { // moldura branca de 4 lados
            let (a, c, t) = (sx - 2.0 * s, sx + 18.0 * s, s);
            for (x0, y0, x1, y1) in [(a, y0 + s, c, y0 + s + t), (a, y1 - s - t, c, y1 - s), (a, y0 + s, a + t, y1 - s), (c - t, y0 + s, c, y1 - s)] {
                quad(&mut b, x0, y0, x1, y1, 0xFFFFFFFF)
            }
        }
    }
    b
}

/// Fonte 5x7 (só os caracteres usados no F3). Cada linha = 5 bits, MSB à esquerda.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [14, 17, 19, 21, 25, 17, 14], '1' => [4, 12, 4, 4, 4, 4, 14], '2' => [14, 17, 1, 2, 4, 8, 31], '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2], '5' => [31, 16, 30, 1, 1, 17, 14], '6' => [6, 8, 16, 30, 17, 17, 14], '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14], '9' => [14, 17, 17, 15, 1, 2, 12],
        'A' => [14, 17, 17, 31, 17, 17, 17], 'C' => [14, 17, 16, 16, 16, 17, 14], 'B' => [30, 17, 17, 30, 17, 17, 30], 'J' => [7, 2, 2, 2, 2, 18, 12], 'M' => [17, 27, 21, 21, 17, 17, 17], 'Q' => [14, 17, 17, 17, 21, 18, 13],
        '*' => [0, 21, 14, 31, 14, 21, 0], '%' => [25, 25, 2, 4, 8, 19, 19], '(' => [2, 4, 8, 8, 8, 4, 2], ')' => [8, 4, 2, 2, 2, 4, 8],
        'E' => [31, 16, 16, 30, 16, 16, 31], 'V' => [17, 17, 17, 17, 10, 10, 4], 'D' => [30, 17, 17, 17, 17, 17, 30], 'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15], 'H' => [17, 17, 17, 31, 17, 17, 17], 'I' => [14, 4, 4, 4, 4, 4, 14], 'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31], 'N' => [17, 25, 21, 19, 17, 17, 17], 'O' => [14, 17, 17, 17, 17, 17, 14], 'P' => [30, 17, 17, 30, 16, 16, 16],
        'R' => [30, 17, 17, 30, 20, 18, 17], 'S' => [15, 16, 16, 14, 1, 1, 30], 'T' => [31, 4, 4, 4, 4, 4, 4], 'U' => [17, 17, 17, 17, 17, 17, 14],
        'W' => [17, 17, 17, 21, 21, 27, 17], 'X' => [17, 17, 10, 4, 10, 17, 17], 'Y' => [17, 17, 10, 4, 4, 4, 4], 'Z' => [31, 1, 2, 4, 8, 16, 31],
        ':' => [0, 4, 0, 0, 0, 4, 0], '.' => [0, 0, 0, 0, 0, 0, 4], '-' => [0, 0, 0, 31, 0, 0, 0], '/' => [1, 1, 2, 4, 8, 16, 16],
        _ => [0; 7],
    }
}

/// Tela de debug (F3): linhas de texto no canto superior esquerdo, com sombra.
pub fn debug(h: u32, lines: &[String]) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![] };
    let s = (h / 240).max(1) as f32;
    for (n, l) in lines.iter().enumerate() {
        let y0 = (2.0 + n as f32 * 10.0) * s;
        for (pass, col) in [(1.0, 0x000000C0u32), (0.0, 0xFFFFFFFF)] {
            for (i, c) in l.chars().enumerate() {
                let x0 = (2.0 + i as f32 * 6.0) * s;
                for (r, bits) in glyph(c.to_ascii_uppercase()).iter().enumerate() { for k in 0..5 {
                    if bits >> (4 - k) & 1 == 1 { let (x, y) = (x0 + k as f32 * s + pass * s, y0 + r as f32 * s + pass * s); quad(&mut b, x, y, x + s, y + s, col) }
                } }
            }
        }
    }
    b
}

/// Texto 5x7 com sombra; `s` = escala, (x, y) = canto superior esquerdo em pixels.
pub fn put_text(b: &mut Batch, x: f32, y: f32, s: f32, t: &str, col: u32) {
    for (pass, c) in [(1.0, (col >> 1) & 0x7F7F7F00 | 0x000000A0), (0.0, col)] {
        for (i, ch) in t.chars().enumerate() { for (r, bits) in glyph(ch.to_ascii_uppercase()).iter().enumerate() { for k in 0..5 {
            if bits >> (4 - k) & 1 == 1 { let (px, py) = (x + (i as f32 * 6.0 + k as f32 + pass) * s, y + (r as f32 + pass) * s); quad(b, px, py, px + s, py + s, c) }
        } } }
    }
}

/// Números das pilhas da hotbar (>1).
pub fn counts(w: u32, h: u32, n: &[u8; 9]) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![] };
    let s = (h / 240).max(1) as f32;
    let (x0, y0) = (w as f32 / 2.0 - 91.0 * s, h as f32 - s - 22.0 * s);
    for (i, &k) in n.iter().enumerate() { if k > 1 { let t = k.to_string(); put_text(&mut b, x0 + s * (3.0 + 20.0 * i as f32 + 17.0 - 6.0 * t.len() as f32), y0 + 11.0 * s, s, &t, 0xFFFFFFFF) } }
    b
}
