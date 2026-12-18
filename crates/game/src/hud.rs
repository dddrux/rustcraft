use rc_gfx::{Batch, Pipeline, Vertex};

fn quad(b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) {
    let i = b.vertices.len() as u32;
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] { b.vertices.push(Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba: c }) }
    b.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

/// Cor provisória por id de bloco (RGBA) até existir atlas de texturas.
const PAL: [u32; 7] = [0, 0x808080FF, 0x5D9C3CFF, 0x866043FF, 0x7A7A7AFF, 0x9C7F4EFF, 0x333333FF];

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
        if id != 0 { quad(&mut b, sx + 2.0 * s, y0 + 5.0 * s, sx + 14.0 * s, y0 + 17.0 * s, PAL[(id as usize).min(6)]) }
        if i == sel { // moldura branca de 4 lados
            let (a, c, t) = (sx - 2.0 * s, sx + 18.0 * s, s);
            for (x0, y0, x1, y1) in [(a, y0 + s, c, y0 + s + t), (a, y1 - s - t, c, y1 - s), (a, y0 + s, a + t, y1 - s), (c - t, y0 + s, c, y1 - s)] {
                quad(&mut b, x0, y0, x1, y1, 0xFFFFFFFF)
            }
        }
    }
    b
}
