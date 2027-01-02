use crate::mesh::shade;
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::Blocks;

pub(crate) fn empty_ui() -> Batch { Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 } }

pub(crate) fn quad(b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) {
    let i = b.vertices.len() as u32;
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba: c, tile: 0 }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

/// Cor provisória por id de bloco (RGBA) até existir atlas de texturas.
pub const PAL: [u32; 26] = [0, 0x808080FF, 0x5D9C3CFF, 0x866043FF, 0x7A7A7AFF, 0x9C7F4EFF, 0x333333FF, 0xDBCB8EFF, 0x7F7B77FF, 0x5A4421FF, 0x377F1FFF, 0xA84F3BFF, 0x3A3A3AFF, 0xC49A7CFF, 0xE6C93AFF, 0x3CC8D4FF, 0x5D9C3CFF, 0xF5D93AFF, 0xD33A2CFF, 0x9C7F4EFF, 0x9C7F4EFF, 0xFFB11EFF, 0xFFB11EFF, 0xFFB11EFF, 0xFFB11EFF, 0xFFB11EFF];

/// Quadrilátero qualquer (paralelogramo do cubo isométrico), cor RGBA.
pub(crate) fn pq(b: &mut Batch, p: [(f32, f32); 4], c: u32) {
    let i = b.vertices.len() as u32;
    for (x, y) in p { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba: c, tile: 0 }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}
pub(crate) fn ring(b: &mut Batch, x: f32, y: f32, w: f32, h: f32, t: f32, c: u32) {
    for (a, d, e, f) in [(x, y, x + w, y + t), (x, y + h - t, x + w, y + h), (x, y + t, x + t, y + h - t), (x + w - t, y + t, x + w, y + h - t)] { quad(b, a, d, e, f, c) }
}

/// Ícone de bloco 3D (cubo isométrico como no vanilla): topo, lado esquerdo e direito com a textura do atlas
/// (8x8 amostras por face) e brilho 1.0 / 0.8 / 0.65. `(x, y)` = canto da área 16x16 (em pixels), `s` = escala.
pub fn icon(b: &mut Batch, x: f32, y: f32, s: f32, id: u16, bl: &Blocks) {
    if id == 0 { return }
    use rc_world::block::{CAT_EGG, CAVY_EGG, CHICKEN_EGG, COW_EGG, DOG_EGG, DUCK_EGG, HORSE_EGG, BOAT_ITEM, PIG_EGG, SHEEP_EGG};
    if let Some(&(_, kind)) = [(CHICKEN_EGG, 0u8), (COW_EGG, 3), (PIG_EGG, 4), (SHEEP_EGG, 5), (CAVY_EGG, 6), (DUCK_EGG, 7), (DOG_EGG, 8), (CAT_EGG, 9), (HORSE_EGG, 10), (BOAT_ITEM, 11)].iter().find(|e| e.0 == id) {   // o bicho em 3D, no lugar do ovo
        let mut m = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        crate::chicken::Chicken::of(kind, [0.0; 3], 3).mesh(&mut m, 1.0, 1.0, true);
        crate::model::project(&m, b, 0.95, [x, y, 16.0 * s, 16.0 * s]);
        return;
    }
    if rc_world::block::is_corpse(id) && rc_core::settings::get().icons3d {
        use rc_world::block::{CORPSE0, DEAD_HEN, ROTTEN};
        let (kind, state) = if id == ROTTEN { (0, 3) } else if id >= CORPSE0 { ((id - CORPSE0) as u8 + 3, 1) } else { ((id - DEAD_HEN) as u8, 1) };
        let mut m = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        crate::chicken::Chicken::body(kind, state, [0.0; 3], 0.9).mesh(&mut m, 1.0, 1.0, true);
        crate::model::project(&m, b, 0.6, [x, y, 16.0 * s, 16.0 * s]);
        return;
    }
    if rc_core::settings::get().icons3d {   // ferramentas e graveto: o mesmo modelo 3D da mão
        let mut m = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        if rc_world::block::is_armor(id) {   // o mesmo modelo vestido no corpo
            crate::armor::icon(&mut m, id);
            crate::model::project(&m, b, 0.6, [x + 0.5 * s, y + 0.5 * s, 15.0 * s, 15.0 * s]);
            return;
        }
        if crate::items3d::draw(&mut m, &|v| v, id, &|i, _| match i { 3 => 0, 2 => 3, 0 | 1 => 1, _ => 2 }) {
            let pad = if crate::items3d::compact(id) { 1.5 * s } else { 0.0 };
            crate::model::project(&m, b, 0.6, [x + pad, y + pad, 16.0 * s - 2.0 * pad, 16.0 * s - 2.0 * pad]);
            return;
        }
    }
    if rc_world::block::is_item(id) || rc_world::block::is_torch(id) {
        for (k, c) in sprite(id).into_iter().enumerate() { if c != 0 { let (qx, qy) = (x + (k % 16) as f32 * s, y + (k / 16) as f32 * s); quad(b, qx, qy, qx + s, qy + s, c) } }
        return;
    }
    if rc_world::block::is_plant(id) || rc_world::block::is_pane(id) {   // item plano, como no vanilla
        let (tile, px) = (atlas::tile(bl.get(id).tex, 0) as usize, atlas::pixels());
        for j in 0..16 { for i in 0..16 {
            let c = px[(tile - 1) * atlas::STRIDE + j * 16 + i];
            if c >> 24 != 0 { let (qx, qy) = (x + i as f32 * s, y + j as f32 * s); quad(b, qx, qy, qx + s, qy + s, c << 8 | 255) }
        } }
        return;
    }
    if !rc_core::settings::get().icons3d { quad(b, x + s, y + s, x + 15.0 * s, y + 15.0 * s, PAL[(rc_world::block::like(id) as usize).min(PAL.len() - 1)]); return }   // modo plano
    let name = bl.get(id).tex;
    let (top, side) = match name { "grass_top" => ("grass_top", "grass_side"), n if n.starts_with("log_") || n.starts_with("crafting") || n.starts_with("furnace") || n == "chest" => (atlas::top_of(n), n), n => (n, n) };
    if rc_world::block::is_shaped(id) { return shaped_icon(b, x, y, s, id, name) }
    let fb = PAL[(rc_world::block::like(id) as usize).min(PAL.len() - 1)];
    let (l, m) = ((1.0, 4.0), (8.0, 8.0));
    for (nm, o, eu, ev, k) in [(top, l, (7.0, -4.0), (7.0, 4.0), 1.0), (side, l, (7.0, 4.0), (0.0, 8.0), 0.8), (side, m, (7.0, -4.0), (0.0, 8.0), 0.65)] {
        let (tile, px) = (atlas::tile(nm, 0) as usize, atlas::pixels());
        let p = |u: f32, v: f32| (x + (o.0 + eu.0 * u + ev.0 * v) * s, y + (o.1 + eu.1 * u + ev.1 * v) * s);
        const N: usize = 8;
        for j in 0..N { for i in 0..N {
            let c = match tile {
                0 => shade(fb, k),
                tl => {
                    let (mut r, mut g, mut bl_) = (0u32, 0u32, 0u32);
                    let mut n = 0;   // só os texels visíveis (vidro e folhas têm furos)
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let c = px[(tl - 1) * atlas::STRIDE + (j * 2 + dy) * 16 + i * 2 + dx]; if c >> 24 != 0 { n += 1; r += (c >> 16) & 255; g += (c >> 8) & 255; bl_ += c & 255 } }
                    if n == 0 { continue }
                    shade(r / n << 24 | g / n << 16 | bl_ / n << 8 | 255, k)
                }
            };
            let (u0, u1, v0, v1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32, j as f32 / N as f32, (j + 1) as f32 / N as f32);
            pq(b, [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)], c);
        } }
    }
}

/// Blocos com forma própria em isométrico: junta os pedaços das faces visíveis de todas as caixas e
/// desenha do fundo para a frente (senão uma caixa de trás cobre a da frente).
fn shaped_icon(b: &mut Batch, x: f32, y: f32, s: f32, id: u16, tex: &str) {
    let (bx, n) = rc_world::block::boxes(id);
    let px = atlas::pixels();
    let chest = id == rc_world::block::CHEST;
    let iso = |p: [f32; 3]| (x + (1.0 + 7.0 * p[0] + 7.0 * p[2]) * s, y + (4.0 + 4.0 * p[0] - 4.0 * p[2] + 8.0 * (1.0 - p[1])) * s);
    let fb = PAL[(rc_world::block::like(id) as usize).min(PAL.len() - 1)];
    let mut quads: Vec<(f32, [(f32, f32); 4], u32)> = Vec::new();
    for c in &bx[..n] {
        // faces visíveis: topo (+y), frente (-z) e direita (+x)
        for (face, a, pos, k) in [(0, 1, true, 1.0), (1, 2, false, 0.8), (2, 0, true, 0.65)] {
            let mut name = tex;
            if rc_world::block::is_piston(id) {
                let d = rc_world::block::DIRS[rc_world::block::piston_dir(id)][a];
                let s = if pos { 1 } else { -1 };
                if d == s { name = "piston_top" } else if d == -s { name = "piston_bottom" }
            }
            let (name, turned) = if chest || rc_world::block::is_branch(id) { crate::mesh::face_tex(id, name, a, pos) } else { (name, false) };
            let tile = atlas::tile(name, 0) as usize;
            const N: usize = 8;
            for j in 0..N { for i in 0..N {
                let at = |i: usize, j: usize| {
                    let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
                    let l = |a: usize, t: f32| c[a] + (c[a + 3] - c[a]) * t;
                    match face { 0 => [l(0, u), c[4], l(2, 1.0 - v)], 1 => [l(0, u), l(1, 1.0 - v), c[2]], _ => [c[3], l(1, 1.0 - v), l(2, u)] }
                };
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let m = [0, 1, 2].map(|a| (q[0][a] + q[2][a]) / 2.0);
                // o baú estica a textura inteira sobre a caixa menor
                let t: [f32; 3] = if chest { std::array::from_fn(|k| (m[k] - c[k]) / (c[k + 3] - c[k])) } else { m };
                let (mut tu, mut tv) = match face { 0 => (t[0], t[2]), 1 => (t[0], 1.0 - t[1]), _ => (t[2], 1.0 - t[1]) };
                if turned { std::mem::swap(&mut tu, &mut tv) }
                let color = if tile == 0 { shade(fb, k) } else {
                    let t = px[(tile - 1) * atlas::STRIDE + (tv.clamp(0.0, 1.0) * 15.99) as usize * 16 + (tu.clamp(0.0, 1.0) * 15.99) as usize];
                    if t >> 24 == 0 { continue }
                    shade(t << 8 | 255, k)
                };
                quads.push((m[0] + m[1] - m[2], q.map(iso), color));
            } }
        }
    }
    quads.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, q, c) in quads { pq(b, q, c) }
}

/// Véu azul com a cabeça dentro d'água.
pub(crate) fn underwater(w: u32, h: u32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x1A3C9C50);
    b
}

/// Origem da hotbar vanilla (182x22, colada embaixo): (escala, x0, y0).
fn bar(w: u32, h: u32) -> (f32, f32, f32) { let s = rc_core::settings::gui_scale(h); (s, w as f32 / 2.0 - 91.0 * s, h as f32 - 24.0 * s) }

/// Ícones 9x9 dos emotes, um bit por pixel (mesma ordem da lista).
const EMOTE_ICONS: [[u16; 9]; 7] = [
    [0x060, 0x060, 0x040, 0x040, 0x07C, 0x044, 0x044, 0x0C6, 0x000], // sentar
    [0x000, 0x000, 0x000, 0x00C, 0x00C, 0x0F8, 0x148, 0x124, 0x000], // rastejar
    [0x000, 0x000, 0x000, 0x000, 0x003, 0x1FB, 0x048, 0x000, 0x1FF], // deitar
    [0x01E, 0x004, 0x008, 0x01E, 0x000, 0x003, 0x1FB, 0x1FF, 0x101], // dormir
    [0x010, 0x038, 0x054, 0x010, 0x000, 0x038, 0x038, 0x028, 0x06C], // levantar
    [0x031, 0x031, 0x012, 0x07C, 0x0B0, 0x130, 0x030, 0x048, 0x084], // acenar
    [0x101, 0x0BA, 0x07C, 0x038, 0x010, 0x010, 0x028, 0x044, 0x082], // comemorar
];

/// Centro da fatia `i` da roda (direção unitária; a primeira fica no alto, sentido horário).
fn wheel_dir(i: usize, n: usize) -> (f32, f32) {
    let a = i as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    (a.cos(), a.sin())
}

/// Roda de emotes (tecla B): um cartão por emote em volta do centro; `off` = indisponível agora.
pub fn emotes(w: u32, h: u32, sel: Option<usize>, names: &[&str], off: &[bool]) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = rc_core::settings::gui_scale(h);
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0 - 16.0 * s);   // acima dos corações
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000060);
    let center = |b: &mut Batch, y: f32, t: &str, col: u32| put_text(b, cx - crate::font::width(t) * s / 2.0, y, s, t, col);
    for i in 0..names.len() {
        let (dx, dy) = wheel_dir(i, names.len());
        let (x, y) = ((cx + dx * 66.0 * s).round(), (cy + dy * 66.0 * s).round());
        let on = sel == Some(i);
        let g = if on { 22.0 } else { 19.0 } * s;
        if on { quad(&mut b, x - g - s, y - g - s, x + g + s, y + g + s, 0xFFD966FF) }
        quad(&mut b, x - g, y - g, x + g, y + g, if on { 0x3A3420F0 } else { 0x10141CD8 });
        let col = match (off[i], on) { (true, _) => 0x6A6E78FF, (_, true) => 0xFFE9A8FF, _ => 0xFFFFFFFF };
        for (r, bits) in EMOTE_ICONS[i % 7].iter().enumerate() {
            for c in 0..9 {
                if bits & (0x100 >> c) == 0 { continue }
                let (px, py) = (x + (c as f32 - 4.5) * 3.0 * s, y + (r as f32 - 3.8) * 3.0 * s);
                quad(&mut b, px, py, px + 3.0 * s, py + 3.0 * s, col);
            }
        }
        put_text(&mut b, x - g + 2.0 * s, y - g + 2.0 * s, s, &format!("{}", i + 1), 0xA0A8B8FF);
    }
    match sel {
        Some(i) => {
            center(&mut b, cy - 8.0 * s, names[i], if off[i] { 0x9A9EA8FF } else { 0xFFE9A8FF });
            if off[i] { center(&mut b, cy + 3.0 * s, "agora não", 0x9A9EA8FF) }
        }
        None => center(&mut b, cy - 4.0 * s, "EMOTES", 0xFFFFFFFF),
    }
    center(&mut b, cy + 86.0 * s, "Clique: usar   B: fechar", 0xC8CCD8FF);
    b
}

/// Cores dos quadrados da hotbar (a conversa usa as mesmas).
pub(crate) const SLOT: u32 = 0x00000090; pub(crate) const SELECTED: u32 = 0xC8C8C8FF;
/// HUD em pixels: mira + hotbar minimalista (9 quadrados 18x18, vão de 2, blocos em 3D).
/// Quadrado da segunda mão, à esquerda da barra (só aparece com algo nela).
pub fn off_slot(w: u32, h: u32, id: u16, n: u8, bl: &Blocks) -> Option<Batch> {
    if id == 0 { return None }
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, x0, y0) = bar(w, h);
    let (x, y) = (x0 - 22.0 * s, y0 + 2.0 * s);
    quad(&mut b, x, y, x + 18.0 * s, y + 18.0 * s, SLOT);
    icon(&mut b, x + s, y + s, s, id, bl);
    if n > 1 { let t = n.to_string(); put_text(&mut b, x + s * (17.0 - crate::font::width(&t)), y + 9.0 * s, s, &t, 0xFFFFFFFF) }
    Some(b)
}

pub fn hud(w: u32, h: u32, sel: usize, items: &[u16; 9], bl: &Blocks) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, x0, y0) = bar(w, h);
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    quad(&mut b, cx - 4.0 * s, cy - s / 2.0, cx + 4.0 * s, cy + s / 2.0, 0xFFFFFFC0);   // mira: horizontal
    quad(&mut b, cx - s / 2.0, cy - 4.0 * s, cx + s / 2.0, cy + 4.0 * s, 0xFFFFFFC0);   // mira: vertical
    // minimalista: só os 9 quadrados translúcidos, com vão entre eles; o escolhido ganha uma borda clara fina
    for i in 0..9 {
        let (sx, sy) = (x0 + s * (2.0 + 20.0 * i as f32), y0 + 2.0 * s);
        quad(&mut b, sx, sy, sx + 18.0 * s, sy + 18.0 * s, SLOT);
        if i == sel { ring(&mut b, sx, sy, 18.0 * s, 18.0 * s, s, SELECTED) }
    }
    for (i, &id) in items.iter().enumerate() { icon(&mut b, x0 + s * (3.0 + 20.0 * i as f32), y0 + 3.0 * s, s, id, bl) }
    b
}

/// Fonte 5x7 (só os caracteres usados no F3). Cada linha = 5 bits, MSB à esquerda.
pub(crate) fn glyph(c: char) -> [u8; 7] {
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
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = rc_core::settings::gui_scale(h);
    for (n, l) in lines.iter().enumerate() { put_text(&mut b, 2.0 * s, (2.0 + n as f32 * 10.0) * s, s, l, 0xFFFFFFFF) }
    b
}

/// Texto com a fonte proporcional (`font.rs`) e sombra; `s` = escala, (x, y) = canto superior esquerdo.
pub fn put_text(b: &mut Batch, x: f32, y: f32, s: f32, t: &str, col: u32) { crate::font::draw(b, x, y, s, t, col) }

/// Números das pilhas da hotbar (>1).
pub fn counts(w: u32, h: u32, n: &[u8; 9]) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = rc_core::settings::gui_scale(h);
    let (_, x0, y0) = bar(w, h);
    for (i, &k) in n.iter().enumerate() { if k > 1 { let t = k.to_string(); put_text(&mut b, x0 + s * (3.0 + 20.0 * i as f32 + 17.0 - crate::font::width(&t) - 1.0), y0 + 11.0 * s, s, &t, 0xFFFFFFFF) } }
    b
}

/// Barra de desgaste (verde → vermelha) sob o ícone em (x, y).
pub(crate) fn wear_bar(b: &mut Batch, x: f32, y: f32, s: f32, st: crate::inv::Stack) {
    let max = rc_world::block::max_wear(st.id);
    if st.wear == 0 || max == 0 { return }
    let left = 1.0 - (st.wear as f32 / max as f32).min(1.0);
    let c = (((1.0 - left) * 255.0) as u32) << 24 | ((left * 255.0) as u32) << 16 | 0xFF;
    quad(b, x + 2.0 * s, y + 13.0 * s, x + 15.0 * s, y + 15.0 * s, 0x000000FF);
    quad(b, x + 2.0 * s, y + 13.0 * s, x + (2.0 + 13.0 * left) * s, y + 14.0 * s, c);
}
/// Barras de desgaste da hotbar.
pub(crate) fn wear_bars(w: u32, h: u32, slots: &[crate::inv::Stack]) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = rc_core::settings::gui_scale(h);
    let (_, x0, y0) = bar(w, h);
    for (i, &st) in slots.iter().take(9).enumerate() { wear_bar(&mut b, x0 + s * (3.0 + 20.0 * i as f32), y0 + 3.0 * s, s, st) }
    b
}

/// Nomes das variações novas.
fn new_name(id: u16) -> &'static str {
    use rc_world::block::*;
    static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    &N.get_or_init(|| {
        let wood = ["Cerejeira", "Mangue", "Carvalho Pálido"];
        let rock = ["Granito", "Granito Polido", "Diorito", "Diorito Polido", "Andesito", "Andesito Polido", "Arenito", "Pedregulho Musgoso"];
        let mat = [rock[0], rock[1], rock[2], rock[3], rock[4], rock[5], rock[6], rock[7], "Tijolos Musgosos", "Tijolos de Pedregulho", wood[0], wood[1], wood[2]];
        (WOOD1..NEW_END).map(|id| if is_slab(id) { format!("Laje de {}", mat[((id - SLAB1) / 2) as usize]) }
            else if is_stair(id) { format!("Escada de {}", mat[((id - STAIR1) / 8) as usize]) }
            else if is_log(id) { format!("Tronco de {}", wood[((id - WOOD1) / 4) as usize]) }
            else if is_planks(id) { format!("Tábuas de {}", wood[((id - WOOD1) / 4) as usize]) }
            else if is_leaves(id) { format!("Folhas de {}", wood[(id - LEAF1) as usize + 1]) }
            else if id == MOSSY_BRICK { "Tijolos Musgosos".into() } else if id == CALCITE { "Calcita".into() }
            else { rock[(id - ROCK0) as usize].into() }).collect()
    })[(id - WOOD1) as usize]
}

/// Nome exibido do item (em português); "" para vazio.
pub fn item_name(id: u16) -> &'static str {
    use rc_world::block::*;
    if is_enchanted(id) {
        static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        return &N.get_or_init(|| (ENCH0..ENCH0 + 25).map(|e| format!("{} ({})", item_name(base_tool(e)), if (e - ENCH0) % 5 == 0 { "Afiação" } else { "Eficiência" })).collect())[(id - ENCH0) as usize];
    }
    if (CORPSE0..CORPSE0 + 8).contains(&id) { return ["Corpo de Boi", "Corpo de Porco", "Corpo de Ovelha", "Corpo de Porquinho-da-índia", "Corpo de Pato", "Corpo de Cachorro", "Corpo de Gato", "Corpo de Cavalo"][(id - CORPSE0) as usize] }
    if id == HORSE_MEAT { return "Carne de Cavalo Crua" }
    if id == COOKED_HORSE { return "Carne de Cavalo Assada" }
    if (FLOWER0..CHERRY_LEAVES).contains(&id) { return NEW_FLOWERS[(id - FLOWER0) as usize].2 }
    if id == CHERRY_LEAVES { return "Folhas de Cerejeira" }
    if id == TERRACOTTA { return "Terracota" }
    if id == rc_world::block::MOON_DUST { return "Poeira dos Cacos" }
    if id == rc_world::block::MOON_SHARD { return "Caco de Lua" }
    if (LEAF0..LEAF_END).contains(&id) { return ["Folhas de Abeto", "Folhas de Bétula", "Folhas da Selva", "Folhas de Acácia", "Folhas de Carvalho Escuro"][(id - LEAF0) as usize] }
    if (rc_world::block::GLASS0..rc_world::block::DECO_END).contains(&id) { return deco_name(id) }
    if rc_world::block::is_decor(id) {
        use rc_world::block::*;
        if (RUG0..STOVE0).contains(&id) { return ["Tapete Branco", "Tapete Laranja", "Tapete Magenta", "Tapete Azul-Claro", "Tapete Amarelo", "Tapete Verde-Limão", "Tapete Rosa", "Tapete Cinza", "Tapete Cinza-Claro", "Tapete Ciano", "Tapete Roxo", "Tapete Azul", "Tapete Marrom", "Tapete Verde", "Tapete Vermelho", "Tapete Preto"][(id - RUG0) as usize] }
        return match furniture_base(id) { POT => "Vaso com Planta", FLOOR_LAMP => "Abajur", TV0 => "Televisão", DRESSER0 => "Cômoda", STOVE0 => "Fogão", SINK0 => "Pia", PC0 => "Computador", FIREPLACE0 => "Lareira", TOILET0 => "Vaso Sanitário", BATH0 => "Banheira", CLOCK0 => "Relógio de Pé", WARDROBE0 => "Guarda-Roupa", _ => "Quadro" }
    }
    if rc_world::block::is_mobilia(id) { use rc_world::block::{COFFEE, STOOL, SHELF0}; return if id == COFFEE { "Mesa de Centro" } else if id == STOOL { "Banqueta" } else if id < SHELF0 { "Geladeira" } else { "Estante" } }
    if rc_world::block::is_lumi(id) { return ["Luz Branca", "Luz Laranja", "Luz Magenta", "Luz Azul-Claro", "Luz Amarela", "Luz Verde-Limão", "Luz Rosa", "Luz Cinza", "Luz Cinza-Claro", "Luz Ciano", "Luz Roxa", "Luz Azul", "Luz Marrom", "Luz Verde", "Luz Vermelha", "Luz Escura"][(id - rc_world::block::LUMI0) as usize] }
    if rc_world::block::is_urban(id) {
        use rc_world::block::{ASPHALT, is_bench, CONCRETE0};
        if is_bench(id) { return "Banco de Praça" }
        if id >= CONCRETE0 { return ["Concreto Branco", "Concreto Laranja", "Concreto Magenta", "Concreto Azul-Claro", "Concreto Amarelo", "Concreto Verde-Limão", "Concreto Rosa", "Concreto Cinza", "Concreto Cinza-Claro", "Concreto Ciano", "Concreto Roxo", "Concreto Azul", "Concreto Marrom", "Concreto Verde", "Concreto Vermelho", "Concreto Preto"][(id - CONCRETE0) as usize] }
        return ["Asfalto", "Asfalto com Faixa", "Asfalto com Faixa", "Tijolos de Calçada", "Poste de Rua", "Luminária de Rua"][(id - ASPHALT) as usize]
    }
    if id == rc_world::block::MAGMA { return "Bloco de Magma" }
    if id == rc_world::block::FIRE { return "Fogo" }
    if id == rc_world::block::TELAO { return "Telão" }
    if id == rc_world::block::GLOWSTONE { return "Pedra Luminosa" }
    if id == rc_world::block::LANTERN { return "Lanterna do Mar" }
    if id == SNOW { return "Bloco de Neve" }
    if id == SNOWBALL { return "Bola de Neve" }
    if id == CLAY_BALL { return "Argila" }
    if id == BRICK_ITEM { return "Tijolo" }
    if id == WHEAT { return "Trigo" }
    if id == BREAD { return "Pão" }
    if id == FLINT { return "Pederneira" }
    if rc_world::block::is_hammer(id) { return ["Martelo de Madeira", "Martelo de Pedra", "Martelo de Ferro", "Martelo de Ouro", "Martelo de Diamante"][(id - rc_world::block::HAMMER0) as usize] }
    if id == rc_world::block::REMOTE { return "Controle Remoto" }
    if id == rc_world::block::BONE_MEAL { return "Adubo" }
    if rc_world::block::is_sapling(id) { return ["Muda de Carvalho", "Muda de Salgueiro", "Muda de Palmeira", "Muda de Ipê", "Muda de Baobá"][(id - rc_world::block::SAPLING0) as usize] }
    if id == PAPER { return "Papel" }
    if id == SUGAR { return "Açúcar" }
    if id == FLINT_STEEL { return "Isqueiro" }
    if id == rc_world::block::BAZOOKA { return "Bazuca" }
    if id == rc_world::block::MEGA_BAZOOKA { return "Bazuca Nuclear" }
    if id == NUKE { return "Bomba Nuclear" }
    if rc_world::block::is_bomb(id) { return ["Dinamite", "Bomba de Fragmentação", "Perfuradora", "Bomba de Túnel", "Buraco Negro"][(id - rc_world::block::BOMB0) as usize] }
    if let Some(&(_, n)) = [(rc_world::block::DUCK_EGG, "Ovo de Pato (gerador)"), (rc_world::block::DOG_EGG, "Ovo de Cachorro (gerador)"), (rc_world::block::CAT_EGG, "Ovo de Gato (gerador)"), (rc_world::block::DUCK_MEAT, "Peito de Pato"), (rc_world::block::HORSE_EGG, "Ovo de Cavalo (gerador)"), (rc_world::block::SADDLE, "Sela"), (rc_world::block::BOAT_ITEM, "Bote"), (rc_world::block::FISHING_ROD, "Vara de Pesca"), (rc_world::block::RAW_FISH, "Peixe Cru"), (rc_world::block::COOKED_FISH, "Peixe Assado"), (rc_world::block::SEAWEED, "Alga Marinha"), (rc_world::block::COOKED_DUCK, "Pato Assado")].iter().find(|e| e.0 == id) { return n }
    if id == COAL { return "Carvão" }
    if id == DIAMOND { return "Diamante" }
    if id == XP_ORB { return "Orbe de XP" }
    if id == FARMLAND { return "Terra Arada" }
    if id == BEETROOT { return "Beterraba" }
    if id == CARROT { return "Cenoura" }
    if id == POTATO { return "Batata" }
    if (CARROT0..=CARROT_RIPE).contains(&id) { return "Plantação de Cenoura" }
    if (POTATO0..=POTATO_RIPE).contains(&id) { return "Plantação de Batata" }
    if id == CHEST { return "Baú" }
    if id == CANE { return "Cana-de-açúcar" }
    if is_hopper(id) { return "Funil" }
    if is_piston(id) || is_head(id) { return "Pistão" }
    if (BEET0..=BEET_RIPE).contains(&id) { return "Plantação de Beterraba" }
    if is_crop(id) { return "Plantação de Trigo" }
    if id == WATER { return "Água" }
    if id == rc_world::block::STONE_BRICK { return "Tijolos de Pedregulho" }
    if is_branch(id) { return ["Galho de Carvalho", "Galho de Pinheiro", "Galho de Bétula", "Galho de Selva", "Galho de Acácia", "Galho de Carvalho Escuro"][((id - rc_world::block::BRANCH0) / 6) as usize] }
    if id == CRAFT_TABLE { return "Bancada de Trabalho" }
    if id == FURNACE || id == FURNACE_LIT { return "Fornalha" }
    if id == LEATHER { return "Couro" }
    if is_armor(id) {
        return ["Capacete de Ferro", "Peitoral de Ferro", "Calças de Ferro", "Botas de Ferro", "Capacete de Ouro", "Peitoral de Ouro", "Calças de Ouro", "Botas de Ouro",
            "Capacete de Diamante", "Peitoral de Diamante", "Calças de Diamante", "Botas de Diamante", "Capacete de Couro", "Peitoral de Couro", "Calças de Couro", "Botas de Couro"][armor_of(id).map_or(0, |(m, p)| m * 4 + p)];
    }
    if is_item(id) {
        static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        return &N.get_or_init(|| ["Madeira", "Pedra", "Ferro", "Ouro", "Diamante"].iter().flat_map(|m| ["Espada", "Picareta", "Machado", "Pá", "Enxada"].iter().map(move |t| format!("{t} de {m}"))).chain(["Ovo de Galinha (gerador)", "Galinha Morta", "Galo Morto", "Pintinho Morto", "Corpo Podre", "Osso", "Frango Inteiro", "Pena", "Sementes de Trigo", "Sementes de Abóbora", "Sementes de Melancia", "Sementes de Beterraba", "Carvão Vegetal", "Lingote de Ferro", "Lingote de Ouro", "Frango Assado",
            "Picanha Crua", "Alcatra Crua", "Costela Crua", "Fraldinha Crua", "Lombo Cru", "Pernil Cru", "Bacon Cru",
            "Picanha Assada", "Alcatra Assada", "Costela Assada", "Fraldinha Assada", "Lombo Assado", "Pernil Assado", "Bacon Assado", "Ovo de Boi (gerador)", "Ovo de Porco (gerador)", "Ovo de Ovelha (gerador)", "Ovo de Porquinho-da-índia (gerador)", "Carneiro Cru", "Carneiro Assado", "Porquinho-da-índia Cru", "Porquinho-da-índia Assado", "Graveto"].map(String::from)).collect())[(id - ITEM0) as usize];
    }
    if is_torch(id) { return "Tocha" }
    if rc_world::block::is_furniture(id) { use rc_world::block::*; return match furniture_base(id) { TABLE => "Mesa", CHAIR0 => "Cadeira", SOFA0 => "Sofá", TRAP0 => "Alçapão de Carvalho", _ => "Porta de Carvalho" } }
    if id == LOG || id == LOG_X || id == LOG_Z { return "Tronco de Carvalho" }
    if (rc_world::block::WOOD1..rc_world::block::NEW_END).contains(&id) { return new_name(id) }
    if id >= WOOD0 && id < BLOCKS_END {
        static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        return &N.get_or_init(|| {
            let wood = ["Pinheiro", "Bétula", "Selva", "Acácia", "Carvalho Escuro"];
            let mat = ["Carvalho", "Pinheiro", "Bétula", "Selva", "Acácia", "Carvalho Escuro", "Pedregulho", "Pedra", "Tijolo"];
            (WOOD0..BLOCKS_END).map(|id| if is_slab(id) { format!("Laje de {}", mat[((id - SLAB0) / 2) as usize]) }
                else if is_stair(id) { let m = ((id - STAIR0) / 8) as usize; format!("Escada de {}", mat[if m == 7 { 8 } else { m }]) }
                else { format!("{} de {}", if is_planks(id) { "Tábuas" } else { "Tronco" }, wood[((id - WOOD0) / 4) as usize]) }).collect()
        })[(id - WOOD0) as usize];
    }
    ["", "Pedra", "Bloco de Grama", "Terra", "Pedregulho", "Tábuas de Carvalho", "Rocha Matriz", "Areia", "Cascalho", "Tronco de Carvalho", "Folhas de Carvalho",
        "Tijolos", "Minério de Carvão", "Minério de Ferro", "Minério de Ouro", "Minério de Diamante", "Capim", "Dente-de-leão", "Papoula"].get(id as usize).copied().unwrap_or("")
}

/// Desenho 16x16 próprio das ferramentas e da tocha (RGBA; 0 = vazio).
const SWORD: &str = concat!(
    ".............kkk",
    "............kHhk",
    "...........kHhmk",
    "..........kHhmk.",
    ".........kHhmk..",
    "........kHhmk...",
    ".......kHhmk....",
    "..kk..kHhmk.....",
    "..khkkHhmk......",
    "...khhhmk.......",
    "....kmmk........",
    "...qsdqmk.......",
    "..qsdq.kk.......",
    ".ksdq...........",
    "khmq............",
    "kkk.............",
);
const PICK: &str = concat!(
    "................",
    ".....kkkkk......",
    "....khHHHhkkk...",
    ".....kkmmmhhHk..",
    "........kkqmhHk.",
    ".........qsdmHk.",
    "........qsdqkmhk",
    ".......qsdq.kmhk",
    ".....qsdq...kmhk",
    "....qsdq....kmmk",
    "...qsdq......kk.",
    "..qsdq..........",
    ".qsdq...........",
    "qsdq............",
    "qdq.............",
    "q...............",
);
const AXE: &str = concat!(
    "................",
    "........kkk.....",
    ".......kHHhk....",
    "......kHhhmmqq..",
    ".....kHhhmmmsdq.",
    ".....khmmmmsdmhk",
    "......kkkmsdmmhk",
    "......qsdsdqmhk.",
    ".....qsdq...kk..",
    "....qsdq........",
    "...qsdq.........",
    "..qsdq..........",
    ".qsdq...........",
    "qsdq............",
    "qdq.............",
    "q...............",
);
const SHOVEL: &str = concat!(
    "................",
    "..........kkk...",
    ".........kHHhk..",
    "........kHhhmmk.",
    ".......kHhhmmmk.",
    "........khmsmmk.",
    ".........ksdmk..",
    "........qsdqk...",
    ".....qsdq.......",
    "....qsdq........",
    "...qsdq.........",
    "..qsdq..........",
    ".qsdq...........",
    "qsdq............",
    "qdq.............",
    "q...............",
);
const HOE: &str = concat!(
    "................",
    "......kkkk......",
    ".....kHHHhkk....",
    "......kkmmhhqq..",
    "........kkkmsdq.",
    "..........qsdmq.",
    ".........qsdqhk.",
    "........qsdq.k..",
    ".....qsdq.......",
    "....qsdq........",
    "...qsdq.........",
    "..qsdq..........",
    ".qsdq...........",
    "qsdq............",
    "qdq.............",
    "q...............",
);
const ART_TORCH: &str = ".......................................y..............yhy.............ywwy............oyyo.............oo..............sd..............sd..............sd..............sd..............sd..............sd..............sd.......................................";
/// Ícones dos cortes (formato por corte; assado = tostado) e dos ovos geradores de boi e porco.
fn meat(id: u16) -> [u32; 256] {
    use rc_world::block::{COW_EGG, CUTS_N, MEAT0};
    std::array::from_fn(|k| {
        let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
        if id >= COW_EGG {
            if (x / 5.0).powi(2) + (y / 6.5).powi(2) > 1.0 { return 0 }
            let spot = (k * 7 + k / 16 * 3) % 11 < 3;
            return if id == COW_EGG { if spot { 0xEDEDEDFF } else { 0x4A3222FF } } else if spot { 0xB86470FF } else { 0xF0A0A8FF };
        }
        let (cut, done) = ((id - MEAT0) % CUTS_N, id - MEAT0 >= CUTS_N);
        let (rx, ry) = [(6.5, 4.5), (5.0, 5.0), (7.0, 3.5), (7.0, 2.5), (5.5, 3.5), (5.0, 6.0), (7.0, 3.0)][cut as usize];
        let d = (x / rx).powi(2) + (y / ry).powi(2);
        if d > 1.0 { return 0 }
        let fat = (cut == 0 && y < -2.0) || (cut == 2 && (x as i32).rem_euclid(4) == 0) || (cut == 6 && (y + x * 0.3).rem_euclid(2.5) < 1.0);
        if d > 0.7 { if done { 0x4A2812FF } else { 0x7A2028FF } } else if fat { if done { 0xE0B060FF } else { 0xF4E0D0FF } }
        else if done { 0x8A4A22FF } else if cut >= 4 { 0xE88890FF } else { 0xC03A40FF }
    })
}
pub fn sprite(id: u16) -> [u32; 256] {
    {
        use rc_world::block::*;
        let tint = |c: u32, t: u32| if c == 0 { 0 } else { ((c >> 1 & 0x7F7F_7F00) + (t >> 1 & 0x7F7F_7F00)) | 0xFF };
        if is_enchanted(id) { return sprite(base_tool(id)).map(|c| tint(c, 0xB060FFFF)) }
        if id == HORSE_MEAT || id == COOKED_HORSE { return sprite(if id == HORSE_MEAT { MEAT0 } else { MEAT0 + CUTS_N }) }
        if (CORPSE0..CORPSE0 + 8).contains(&id) { let t = [0x6A4028FF, 0xE8A0A0FF, 0xE8E4DCFF, 0xB8743AFF, 0x8A6A44FF, 0xC8893CFF, 0x8C8C94FF, 0x7A4A2AFF][(id - CORPSE0) as usize]; return sprite(DEAD_HEN).map(|c| tint(c, t)) }
    }
    use rc_world::block::*;
    if is_hammer(id) {   // cabeça larga sobre o cabo, na diagonal (modo de ícones planos)
        let c = [0x987849FF, 0x858585FF, 0xC8C8C8FF, 0xFCD23BFF, 0x4AEDD9FF][(id - HAMMER0) as usize];
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as i32, (k / 16) as i32);
            let (along, across) = (x - y, x + y - 15);
            if (2..=10).contains(&along) && across.abs() <= 7 { c } else if (-13..2).contains(&along) && across.abs() <= 1 { 0x8A6432FF } else { 0 } });
    }
    if id == rc_world::block::REMOTE { return std::array::from_fn(|k| {   // corpo preto, botão vermelho e setas
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if !(5..=10).contains(&x) || !(1..=14).contains(&y) { 0 } else if x == 5 || x == 10 || y == 1 || y == 14 { 0x101014FF }
        else if y == 3 && (7..=8).contains(&x) { 0xE03030FF } else if (6..=8).contains(&y) && (x == 7 || x == 8 || y == 7) { 0xC8C8D0FF }
        else if y >= 10 && y % 2 == 0 && x % 2 == 0 { 0x8890A0FF } else { 0x30303AFF } }) }
    if id == rc_world::block::BONE_MEAL { return std::array::from_fn(|k| {   // saquinho amarrado com um broto
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if y <= 3 && (x - 8).abs() == 4 - y && y >= 1 || x == 8 && (2..=4).contains(&y) { 0x4FA83AFF }
        else if y == 5 && (6..=10).contains(&x) { 0x5A3A22FF }
        else if y >= 6 && y <= 14 && (x - 8).abs() <= (y - 4).min(5) { if (x * 7 + y * 3) % 11 == 0 { 0xF4F0E0FF } else { 0xC9A86AFF } } else { 0 } }) }
    if id == PAPER { return std::array::from_fn(|k| {   // folha com o canto dobrado
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if !(3..=12).contains(&x) || !(2..=13).contains(&y) || x - y > 7 { 0 } else if x - y == 7 || x == 3 || y == 13 || x == 12 { 0xB8B8B0FF } else if y % 3 == 0 && (5..=10).contains(&x) { 0xD4D4CCFF } else { 0xF6F6F0FF } }) }
    if id == SUGAR { return std::array::from_fn(|k| {   // montinho branco
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if !(5..=13).contains(&y) || (2 * x - 15).abs() > (y - 4) * 2 { 0 } else if (x * 5 + y * 3) % 7 == 0 { 0xC8D0D8FF } else { 0xFAFCFFFF } }) }
    if id == FLINT { return std::array::from_fn(|k| {
        let (x, y) = ((k % 16) as i32 - 8, (k / 16) as i32 - 8);
        let d = x.abs() * 3 + y.abs() * 2 + (x * y).signum();
        if d > 15 { 0 } else if x + y < -3 { 0x8A8A94FF } else if x > y { 0x4A4A52FF } else { 0x2A2A30FF } }) }
    if id == rc_world::block::MEGA_BAZOOKA { return std::array::from_fn(|k| {   // tubo grosso com ogiva amarela
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        let (across, along) = ((x + y - 15).abs(), x - y);
        if across <= 3 && (-11..=13).contains(&along) { if along > 7 { if (x + y) % 2 == 0 { 0xFFD820FF } else { 0x202020FF } } else if across == 3 { 0x202428FF } else { 0x606870FF } }
        else if (8..=10).contains(&x) && (10..=14).contains(&y) { 0x2A2A30FF } else { 0 } }) }
    if id == rc_world::block::BAZOOKA { return std::array::from_fn(|k| {   // tubo na diagonal, boca laranja e cabo
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        let (across, along) = ((x + y - 15).abs(), x - y);
        if across <= 2 && (-11..=12).contains(&along) { if along > 8 { 0xFF7010FF } else if across == 2 { 0x2C3A22FF } else { 0x56703CFF } }
        else if (8..=10).contains(&x) && (9..=13).contains(&y) { 0x2A2A30FF } else { 0 } }) }
    if id == FLINT_STEEL { return std::array::from_fn(|k| {
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        let r = (x - 6).pow(2) + (y - 6).pow(2);
        if (9..=22).contains(&r) && !(x > 7 && y > 7) { if x + y < 11 { 0xF0F0F4FF } else { 0x9A9AA4FF } }
        else if x >= 8 && y >= 8 && (x - y).abs() <= 2 && x + y < 27 { if x > y { 0x55555EFF } else { 0x2A2A30FF } } else { 0 } }) }
    if id == BEETROOT { return std::array::from_fn(|k| {   // raiz roxa com talo
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if (x - 8).pow(2) + (y - 10).pow(2) <= 18 { 0x8A2040FF } else if (2..6).contains(&y) && (x - 8).abs() <= 5 - y / 2 { 0x3C7A28FF } else { 0 } }) }
    if id == CARROT { return std::array::from_fn(|k| {   // raiz laranja afunilada
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if (6..15).contains(&y) && (x - 8).abs() <= (15 - y) / 3 { 0xE07818FF } else if (2..6).contains(&y) && (x - 8).abs() <= 5 - y / 2 { 0x3C7A28FF } else { 0 } }) }
    if id == POTATO { return std::array::from_fn(|k| {   // tubérculo oval
        let (x, y) = ((k % 16) as i32 - 8, (k / 16) as i32 - 9);
        let d = x * x * 2 + y * y * 4;
        if d > 72 { 0 } else if d > 48 { 0x8A6428FF } else { 0xC89C50FF } }) }
    if id == WHEAT { return std::array::from_fn(|k| {   // feixe de espigas
        let (x, y) = ((k % 16) as i32, (k / 16) as i32);
        if (x + y - 15).abs() <= 2 && (2..14).contains(&x) { if x > 7 { if (x + y) % 2 == 0 { 0xE8C850FF } else { 0xC8A030FF } } else { 0x9A8A30FF } } else { 0 }
    }); }
    if id == BREAD { return std::array::from_fn(|k| {   // pão alongado
        let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 8.0);
        let d = x * x / 49.0 + y * y / 14.0;
        if d > 1.0 { 0 } else if d > 0.7 { 0x7A4A18FF } else if y < -1.0 { 0xD89C48FF } else { 0xB87828FF }
    }); }
    if id == CHICKEN_EGG {   // ovo branco com pintas vermelhas
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 8.0);
            let d = (x / if y < 0.0 { 5.0 + y * 0.2 } else { 5.0 }).powi(2) + (y / 6.5).powi(2);
            if d > 1.0 { 0 } else if d > 0.72 { 0x8A8A8AFF } else if (k * 7 + k / 16 * 3) % 11 < 2 { 0xC8302AFF } else { 0xF0F0F0FF }
        });
    }
    // ovelha e porquinho reaproveitam o desenho de um corte (pernil/alcatra)
    if id == rc_world::block::LEATHER {   // pele esticada
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            let d = x.abs().max(y.abs()) + if x.abs() > 4.0 && y.abs() > 4.0 { 0.0 } else { 1.5 };
            if d > 7.5 { 0 } else if d > 6.0 { 0x5A3418FF } else { 0xA0622CFF } });
    }
    if let Some((mat, piece)) = rc_world::block::armor_of(id) {
        let (light, dark) = [(0xD8D8D8FF, 0x6E6E6EFF), (0xF6D83CFF, 0x9A7A10FF), (0x5CE0D8FF, 0x1C807AFF), (0xA0622CFF, 0x5A3418FF)][mat];
        let art: [&str; 8] = match piece {
            0 => ["        ", " ###### ", "########", "##    ##", "##    ##", "        ", "        ", "        "],
            1 => ["##    ##", "########", "########", " ###### ", " ###### ", " ###### ", " ###### ", "        "],
            2 => ["########", "########", "###  ###", "##    ##", "##    ##", "##    ##", "##    ##", "        "],
            _ => ["        ", "        ", " ##  ## ", " ##  ## ", " ##  ## ", "###  ###", "###  ###", "        "],
        };
        let on = |x: usize, y: usize| art[y / 2].as_bytes()[x / 2] == b'#';
        return std::array::from_fn(|k| { let (x, y) = (k % 16, k / 16); if !on(x, y) { 0 } else if x == 0 || x == 15 || y == 0 || y == 15 || !on(x - 1, y) || !on(x + 1, y) || !on(x, y - 1) || !on(x, y + 1) { dark } else { light } });
    }
    if (rc_world::block::COAL..=rc_world::block::XP_ORB).contains(&id) {   // carvão, diamante e orbe
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            match id {
                rc_world::block::COAL => { let d = x.abs() * 0.8 + y.abs() + (x - y).abs() * 0.2; if d > 7.0 { 0 } else if x + y < -3.0 { 0x55555CFF } else { 0x1C1C20FF } }
                rc_world::block::DIAMOND => { let w = if y < -2.0 { 4.0 - (y + 2.0) * -0.8 + 1.5 } else { 7.0 - (y + 2.0) * 0.95 }; if !(-5.0..=5.5).contains(&y) || x.abs() > w { 0 } else if x.abs() > w - 1.0 || y < -4.0 || y > 4.5 { 0x1B7F8CFF } else if x < 0.0 && y < 0.0 { 0xD8FFFBFF } else { 0x4FE3D6FF } }
                _ => { let d = x * x + y * y; if d > 20.0 { 0 } else if d > 11.0 { 0x4E9A1EFF } else if d > 3.0 { 0x9BE82AFF } else { 0xF2FF9AFF } }
            }
        });
    }
    if (rc_world::block::SNOWBALL..rc_world::block::COAL).contains(&id) {   // bolas e tijolo
        let brick = id == rc_world::block::BRICK_ITEM;
        let (light, dark) = [(0xF4F8FFFF, 0x9AAAC0FF), (0xA4AAB8FF, 0x5C6270FF), (0xB8583AFF, 0x6E2E1CFF)][(id - rc_world::block::SNOWBALL) as usize];
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            let d = if brick { (x.abs() / 7.0).max(y.abs() / 4.0) } else { (x * x + y * y).sqrt() / 5.5 };
            if d > 1.0 { 0 } else if d > 0.75 { dark } else { light }
        });
    }
    if id == rc_world::block::STICK {   // graveto na diagonal
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as i32, (k / 16) as i32); if (3..13).contains(&x) && (x + y - 15).abs() <= 1 { if x + y > 15 { 0x4A3418FF } else { 0x8B6A35FF } } else { 0 } });
    }
    if id == rc_world::block::DUCK_MEAT || id == rc_world::block::COOKED_DUCK {   // peito com a capa de gordura
        let cooked = id == rc_world::block::COOKED_DUCK;
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            let d = (x / 7.0).powi(2) + (y / 5.0).powi(2);
            if d > 1.0 { 0 } else if y < -1.5 { if cooked { 0xC8782AFF } else { 0xF2DCA8FF } } else if d > 0.7 { if cooked { 0x5A2A18FF } else { 0x7A2030FF } } else if cooked { 0x8A4424FF } else { 0xA83244FF } });
    }
    if id == rc_world::block::RAW_FISH || id == rc_world::block::COOKED_FISH {
        let (body, dark) = if id == rc_world::block::RAW_FISH { (0x8FB8D0FF, 0x4A6E8AFF) } else { (0xC8863CFF, 0x7A4420FF) };
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            let d = ((x + 1.5) / 5.5).powi(2) + (y / 3.4).powi(2);
            if (x + 4.5).abs() < 0.6 && (y + 0.5).abs() < 0.6 { 0x101010FF } else if d <= 1.0 { if y < -1.0 { dark } else { body } } else if x > 3.0 && x < 8.0 && y.abs() <= x - 3.0 { dark } else { 0 } });
    }
    if id == rc_world::block::SEAWEED {
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as i32, (k / 16) as i32);
            let w = ((y as f32 * 0.8).sin() * 1.6).round() as i32;
            if y < 2 { 0 } else if x == 5 + w || x == 6 + w { 0x2E7A3CFF } else if y > 5 && (x == 10 - w || x == 11 - w) { 0x46A050FF } else { 0 } });
    }
    if id == rc_world::block::FISHING_ROD {   // cabo de cortiça, molinete, haste azul, linha e boia
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as i32, (k / 16) as i32);
            let (on, under) = (x + y == 15 && x < 15, x + y == 16);
            if (on || under) && x < 5 { if x == 2 { 0x8A5A30FF } else { 0xC9955CFF } }
            else if on { if x == 5 || x == 9 || x == 12 { 0xFCD23BFF } else if x == 14 { 0xE0303AFF } else { 0x2F74C0FF } }
            else if (5..9).contains(&x) && (11..14).contains(&y) && under == false { if x == 6 && y == 12 { 0xE0303AFF } else { 0xB8C0CCFF } }
            else if x == 14 && (2..9).contains(&y) { 0xD8E4ECFF } else if (13..16).contains(&x) && (9..11).contains(&y) { 0xE0303AFF }
            else if (13..16).contains(&x) && y == 11 { 0xF4F4F4FF } else { 0 } });
    }
    if id == rc_world::block::SADDLE {
        return std::array::from_fn(|k| { let (x, y) = ((k % 16) as i32, (k / 16) as i32);
            if (4..7).contains(&y) && (2..14).contains(&x) && !(y == 4 && (5..11).contains(&x)) { 0x6A3C1CFF } else if (7..10).contains(&y) && (3..13).contains(&x) { 0xB8303AFF }
            else if (10..13).contains(&y) && (x == 5 || x == 10) { 0x3A2414FF } else if (13..15).contains(&y) && ((4..7).contains(&x) || (9..12).contains(&x)) { 0xC8CCD4FF } else { 0 } });
    }
    if (MUTTON..=COOKED_CAVY).contains(&id) {
        let base = MEAT0 + if id < CAVY_MEAT { 5 } else { 1 };
        return meat(base + if (id - MUTTON) % 2 == 1 { CUTS_N } else { 0 });
    }
    if id >= rc_world::block::MEAT0 { return meat(id) }
    if id >= rc_world::block::CHARCOAL {   // carvão vegetal, lingotes e frango assado
        use rc_world::block::{CHARCOAL, COOKED_CHICKEN, GOLD_INGOT};
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
            let e = |cx: f32, cy: f32, rx: f32, ry: f32| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0;
            match id {
                CHARCOAL => if e(0.0, 0.0, 5.5, 4.5) { if (k * 7 + k / 16) % 5 == 0 { 0x5A4A3AFF } else { 0x26211CFF } } else { 0 },
                COOKED_CHICKEN => if e(0.0, 1.0, 5.5, 4.5) { if y > 3.0 { 0x7A4218FF } else { 0xB5702CFF } } else if e(-4.5, -3.5, 2.5, 2.0) || e(4.5, -3.5, 2.5, 2.0) { 0x965620FF } else { 0 },
                _ => if y.abs() < 3.5 && (x + y * 0.8).abs() < 6.0 { let g = id == GOLD_INGOT; if y < -1.0 { if g { 0xFFF5A0FF } else { 0xFFFFFFFF } } else if g { 0xE8B420FF } else { 0xB8B8B8FF } } else { 0 },
            }
        });
    }
    if id >= rc_world::block::SEEDS[0] {   // punhado de sementes, cor conforme a planta
        let c = [0x9BBF3AFF, 0xE8D9A0FF, 0x3A2A1AFF, 0xA8704AFF][(id - rc_world::block::SEEDS[0]) as usize % 4];
        return std::array::from_fn(|k| {
            let (x, y) = ((k % 16) as i32, (k / 16) as i32);
            if [(4, 5), (9, 3), (11, 8), (6, 9), (3, 12), (10, 12)].iter().any(|&(a, b)| (x - a) * (x - a) + (y - b) * (y - b) <= 2 && (x - a) + (y - b) < 2) { c } else { 0 }
        });
    }
    if id > CHICKEN_EGG { return std::array::from_fn(|k| {
        let (x, y) = ((k % 16) as f32 - 7.5, (k / 16) as f32 - 7.5);
        let e = |cx: f32, cy: f32, rx: f32, ry: f32| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0;
        let (u, v) = ((x - y) * 0.707, (x + y) * 0.707);   // eixo diagonal
        match id {
            BONE => if (u.abs() < 5.0 && v.abs() < 1.2) || [(-5.0f32, -1.4f32), (-5.0, 1.4), (5.0, -1.4), (5.0, 1.4)].iter().any(|p| (u - p.0).hypot(v - p.1) < 1.9) { 0xE8E2CCFF } else { 0 },
            FEATHER => if v.abs() < 0.6 && u.abs() < 7.0 { 0x9A9A9AFF } else if (u - 1.0).powi(2) / 30.0 + v * v / 6.0 <= 1.0 { 0xF4F4F4FF } else { 0 },
            RAW_CHICKEN => if e(0.0, 1.0, 5.5, 4.5) { if y > 3.0 { 0xD29579FF } else { 0xF0B8A0FF } } else if e(-4.5, -3.5, 2.5, 2.0) || e(4.5, -3.5, 2.5, 2.0) { 0xE3A68CFF } else if e(-6.0, -5.5, 1.2, 1.2) || e(6.0, -5.5, 1.2, 1.2) { 0xF4EEDCFF } else { 0 },
            _ => {
                let body = match id { DEAD_ROOSTER => 0x8A3A1EFF, DEAD_CHICK => 0xF7D84AFF, ROTTEN => 0x6E7A48FF, _ => 0xEDEDEDFF };
                if e(-4.5, 0.0, 2.6, 2.6) { if e(-5.0, -0.5, 0.8, 0.8) { 0x303030FF } else { body } } else if e(1.0, 2.0, 5.5, 3.8) { body }
                else if e(-7.0, 1.0, 1.4, 1.0) || ((3.0..7.0).contains(&x) && (y + 2.0).abs() < 2.6 && (x as i32) % 2 == 0) { 0xE8A33DFF } else { 0 }
            }
        }
    }) }
    let (art, m) = if is_torch(id) { (ART_TORCH, 0) } else { ([SWORD, PICK, AXE, SHOVEL, HOE][((id - ITEM0) % 5) as usize], ((id - ITEM0) / 5) as usize) };
    // (brilho, claro, médio, contorno) por material: madeira, pedra, ferro, ouro, diamante
    let [hi, light, mid, edge] = [[0xB8945FFF, 0x987849FF, 0x6B5130FF, 0x35260FFF], [0xB5B5B5FF, 0x8F8F8FFF, 0x6B6B6BFF, 0x303030FF], [0xFFFFFFFF, 0xD6D6D6FF, 0x969696FF, 0x383838FF], [0xFFFFB0FF, 0xFCDB3DFF, 0xE09A14FF, 0x5C3A05FF], [0xC8FFF6FF, 0x4AEDD9FF, 0x21A596FF, 0x0C3D38FF]][m];
    let mut p = [0u32; 256];
    for (i, c) in art.bytes().enumerate() {
        p[i] = match c { b'H' => hi, b'h' => if is_torch(id) { 0xC9A266FF } else { light }, b'm' => mid, b'k' => edge, b's' => 0x8A6432FF, b'd' => 0x684E1EFF, b'q' => 0x281E0BFF, b'w' => 0xFFFFE8FF, b'y' => 0xFFD33AFF, b'o' => 0xF27A12FF, _ => 0 };
    }
    p
}

/// Nome do item selecionado, centralizado acima da hotbar (como no vanilla): 40 ticks, sumindo nos últimos 10.
/// `age` = ticks desde a troca. None quando não há o que mostrar.
pub fn selected_name(w: u32, h: u32, id: u16, age: u64) -> Option<Batch> {
    let t = item_name(id);
    if t.is_empty() || age >= 40 { return None }
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let (s, _, _) = bar(w, h);
    put_text(&mut b, ((w as f32 - crate::font::width(t) * s) / 2.0).round(), h as f32 - 36.0 * s, s, t, 0xFFFFFFFF);
    let a = (40 - age).min(10) as u32;
    for v in &mut b.vertices { v.rgba = v.rgba & 0xFFFF_FF00 | (v.rgba & 255) * a / 10 }
    Some(b)
}

/// Caixa de tooltip vanilla (fundo escuro, borda roxa) ao lado do cursor, sem sair da tela de largura `w`.
pub(crate) fn tooltip(b: &mut Batch, w: f32, s: f32, cur: (f32, f32), t: &str) {
    if t.is_empty() { return }
    let tw = crate::font::width(t) * s;
    let mut x = (cur.0 + 12.0 * s).round();
    if x + tw + 4.0 * s > w { x = (cur.0 - 16.0 * s - tw).round() }
    let (x, y) = (x.max(4.0 * s), (cur.1 - 12.0 * s).round().max(4.0 * s));
    let (x0, y0, x1, y1) = (x - 3.0 * s, y - 3.0 * s, x + tw + 3.0 * s, y + 11.0 * s);
    quad(b, x0, y0 - s, x1, y1 + s, 0x100010F0);
    quad(b, x0 - s, y0, x0, y1, 0x100010F0);
    quad(b, x1, y0, x1 + s, y1, 0x100010F0);
    ring(b, x0, y0, x1 - x0, y1 - y0, s, 0x50 << 24 | 0xFF << 8 | 0x50);
    put_text(b, x, y, s, t, 0xFFFFFFFF);
}

/// Cruz usada onde o SO não desenha ponteiro (fbdev, Android, ffi).
pub(crate) fn cursor(h: u32, c: (f32, f32)) -> Batch {
    let (mut b, s) = (Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 }, crate::menu::scale(h));
    quad(&mut b, c.0 - 3.0 * s, c.1 - s / 2.0, c.0 + 3.0 * s, c.1 + s / 2.0, 0xFFFFFFFF); quad(&mut b, c.0 - s / 2.0, c.1 - 3.0 * s, c.0 + s / 2.0, c.1 + 3.0 * s, 0xFFFFFFFF);
    b
}

fn deco_name(id: u16) -> &'static str {
    use rc_world::block::*;
    static N: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    &N.get_or_init(|| {
        const C: [&str; 16] = ["Branco", "Laranja", "Magenta", "Azul-Claro", "Amarelo", "Verde-Limão", "Rosa", "Cinza", "Cinza-Claro", "Ciano", "Roxo", "Azul", "Marrom", "Verde", "Vermelho", "Preto"];
        let mut v = vec!["Vidro".to_string()];
        v.extend(C.map(|c| format!("Vidro {c}")));
        v.push("Painel de Vidro".into());
        v.extend(C.map(|c| format!("Painel de Vidro {c}")));
        v.extend(["Lâmpada".into(), "Lâmpada Acesa".into()]);
        v.extend(C.map(|c| format!("Lã {c}")));
        v.extend(C.map(|c| format!("Terracota {c}")));
        v
    })[(id - GLASS0) as usize]
}
