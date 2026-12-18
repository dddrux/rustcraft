//! Atlas de texturas 16x16 pixel-art, geradas por código (clean-room, sem PNG nem libs). Compartilhado por jogo, rasterizador e `rc-texgen`.
//! Cada textura vem pré-sombreada em 4 níveis de luz de face e com mipmaps (16,8,4,2,1): o rasterizador só faz 1 leitura por pixel.
use std::sync::OnceLock;

/// Nomes = `Block::tex` (textures/blocks/<nome>.png). `grass_side` é escolhido pelo mesher nas laterais da grama.
pub const NAMES: [&str; 17] = ["stone", "dirt", "grass_top", "grass_side", "cobblestone", "planks_oak", "bedrock",
    "sand", "gravel", "log_oak", "log_oak_top", "leaves_oak", "brick", "coal_ore", "iron_ore", "gold_ore", "diamond_ore"];
/// Brilho por nível de face: 0 topo, 1 leste/oeste, 2 norte/sul, 3 base.
pub const LEVELS: [f32; 4] = [1.0, 0.8, 0.65, 0.5];
/// Pixels por (textura, nível): 256+64+16+4+1, e onde começa cada mip dentro dele.
pub const STRIDE: usize = 341;
pub const MIP: [usize; 5] = [0, 256, 320, 336, 340];

fn hh(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ s.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
/// Ruído suave que repete a cada 16 px (cada textura emenda com ela mesma): 0..1.
fn blot(x: i32, y: i32, s: u32, cell: i32) -> f32 {
    let n = 16 / cell;
    let (gx, gy, fx, fy) = (x.div_euclid(cell), y.div_euclid(cell), (x.rem_euclid(cell)) as f32 / cell as f32, (y.rem_euclid(cell)) as f32 / cell as f32);
    let g = |i: i32, j: i32| (hh(i.rem_euclid(n), j.rem_euclid(n), s) & 1023) as f32 / 1023.0;
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b) = (g(gx, gy) + (g(gx + 1, gy) - g(gx, gy)) * sx, g(gx, gy + 1) + (g(gx + 1, gy + 1) - g(gx, gy + 1)) * sx);
    a + (b - a) * sy
}
/// Escolhe da paleta (escura→clara) por "nível" 0..1.
fn tone(p: &[u32], v: f32) -> u32 { p[((v.clamp(0.0, 0.999)) * p.len() as f32) as usize] | 0xFF00_0000 }
/// Nível de tom = manchas grandes + granulado por pixel.
fn lvl(x: i32, y: i32, s: u32, cell: i32, grain: f32) -> f32 { blot(x, y, s, cell) * (1.0 - grain) + (hh(x, y, s ^ 0x55) & 255) as f32 / 255.0 * grain }

const DIRT: [u32; 5] = [0x4A3322, 0x593D29, 0x6B4A32, 0x7C5A3C, 0x8B6B48];
const GRASS: [u32; 5] = [0x3F7A25, 0x4C8A2B, 0x5A9E34, 0x68B03F, 0x7BC24D];

fn dirt(x: i32, y: i32) -> u32 {
    let v = lvl(x, y, 11, 4, 0.45);
    if hh(x, y, 12) % 23 == 0 { 0xFF9A7A55 } else if hh(x, y, 13) % 19 == 0 { 0xFF3B2819 } else { tone(&DIRT, v) }
}
fn grass_top(x: i32, y: i32) -> u32 { tone(&GRASS, lvl(x, y, 21, 4, 0.5)) }
fn grass_side(x: i32, y: i32) -> u32 {
    let edge = 3 + (hh(x, 0, 31) % 3) as i32;   // borda irregular da grama: 3 a 5 linhas
    if y < edge { let g = tone(&GRASS, lvl(x, y, 21, 4, 0.5)); if y == edge - 1 { shade(g, 0.8) } else { g } } else { dirt(x, y) }
}
fn stone(x: i32, y: i32) -> u32 {
    let v = lvl(x, y, 41, 4, 0.4);
    if hh(x, y, 42) % 29 == 0 { 0xFF5C5C5C } else { tone(&[0x6A6A6A, 0x777777, 0x848484, 0x909090, 0x9C9C9C], v) }
}
fn bedrock(x: i32, y: i32) -> u32 {
    let v = lvl(x, y, 51, 2, 0.6);
    tone(&[0x151515, 0x262626, 0x383838, 0x4B4B4B, 0x606060, 0x777777], v)
}
/// Pedras irregulares: células de Voronoi (com repetição) separadas por argamassa escura.
fn cobble(x: i32, y: i32) -> u32 {
    let seeds: [(i32, i32); 10] = std::array::from_fn(|i| ((hh(i as i32, 1, 61) % 16) as i32, (hh(i as i32, 2, 61) % 16) as i32));
    let d = |s: (i32, i32)| { let (dx, dy) = ((x - s.0).rem_euclid(16).min((s.0 - x).rem_euclid(16)), (y - s.1).rem_euclid(16).min((s.1 - y).rem_euclid(16))); dx * dx + dy * dy };
    let mut ds: Vec<(i32, usize)> = seeds.iter().enumerate().map(|(i, &s)| (d(s), i)).collect();
    ds.sort();
    if ds[1].0 - ds[0].0 < 5 { return 0xFF4A4A4A }
    let c = ds[0].1 as u32;
    tone(&[0x6B6B6B, 0x777777, 0x838383, 0x8F8F8F], ((hh(c as i32, 3, 62) & 255) as f32 / 255.0 * 0.7) + (hh(x, y, 63) & 255) as f32 / 255.0 * 0.3)
}
/// Tábuas de 4 px de altura com veios horizontais, emendas deslocadas e linha escura entre tábuas.
fn planks(x: i32, y: i32) -> u32 {
    let b = y / 4;
    if y % 4 == 3 { return 0xFF6B5232 }
    if x == (b * 7 + 3) % 16 { return 0xFF7A5E3A }
    let v = (hh(b, 0, 71) & 255) as f32 / 255.0 * 0.35 + blot(x * 3, y, 72, 4) * 0.3 + (hh(x / 2, y, 73) & 255) as f32 / 255.0 * 0.35;
    tone(&[0x8F7347, 0x9C7F4E, 0xA88A55, 0xB4955E], v)
}

fn sand(x: i32, y: i32) -> u32 { tone(&[0xC9B97A, 0xD6C685, 0xDBCB8E, 0xE3D59B, 0xEBDFA9], lvl(x, y, 81, 4, 0.5)) }
fn gravel(x: i32, y: i32) -> u32 { tone(&[0x5E5A57, 0x6F6B67, 0x807B77, 0x918C87, 0xA39E98], lvl(x, y, 91, 2, 0.7)) }
fn log_side(x: i32, y: i32) -> u32 { tone(&[0x3B2A14, 0x4A3719, 0x5A4421, 0x6B522A], (hh(x, 0, 101) & 255) as f32 / 255.0 * 0.6 + blot(x * 2, y, 102, 4) * 0.4) }
/// Topo do tronco: anéis quadrados e casca na borda.
fn log_top(x: i32, y: i32) -> u32 {
    let d = (2 * x - 15).abs().max((2 * y - 15).abs()) / 2;
    if d >= 7 { return log_side(x, y) }
    tone(&[0x8F7347, 0x9C7F4E, 0xA88A55, 0xB4955E], if d % 2 == 0 { 0.2 + (hh(x, y, 103) & 63) as f32 / 255.0 } else { 0.7 + (hh(x, y, 104) & 63) as f32 / 255.0 })
}
fn leaves(x: i32, y: i32) -> u32 { tone(&[0x1F4D12, 0x2B6618, 0x377F1F, 0x449A27, 0x52B02F], lvl(x, y, 111, 2, 0.6)) }
/// Tijolos 8x4 com argamassa; fileiras alternadas deslocadas.
fn brick(x: i32, y: i32) -> u32 {
    let (b, xo) = (y / 4, (x + (y / 4 % 2) * 4) % 16);
    if y % 4 == 3 || xo % 8 == 7 { return 0xFFB0A89C }
    tone(&[0x8E3B2E, 0x9C4535, 0xA84F3B, 0xB35A42], (hh(b, xo / 8, 121) & 255) as f32 / 255.0 * 0.7 + (hh(x, y, 122) & 255) as f32 / 255.0 * 0.3)
}
/// Pedra com manchas de minério (`p` = paleta das manchas, `k` = semente).
fn ore(x: i32, y: i32, k: u32, p: &[u32]) -> u32 {
    let n = blot(x, y, k, 4);
    if n > 0.72 || (n > 0.58 && hh(x, y, k + 1) % 5 == 0) { tone(p, (hh(x, y, k + 2) & 255) as f32 / 255.0) } else { stone(x, y) }
}
fn coal_ore(x: i32, y: i32) -> u32 { ore(x, y, 131, &[0x101010, 0x1C1C1C, 0x2A2A2A]) }
fn iron_ore(x: i32, y: i32) -> u32 { ore(x, y, 141, &[0xA97E5F, 0xC49A7C, 0xD8AF93]) }
fn gold_ore(x: i32, y: i32) -> u32 { ore(x, y, 151, &[0xC9A12B, 0xE6C93A, 0xFCEE4B]) }
fn diamond_ore(x: i32, y: i32) -> u32 { ore(x, y, 161, &[0x2AA3B0, 0x3CC8D4, 0x5DECF5]) }

/// Textura base (mip 0) por nome: 256 pixels 0xAARRGGBB.
pub fn base(name: &str) -> Option<[u32; 256]> {
    let f: fn(i32, i32) -> u32 = match name {
        "stone" => stone, "dirt" => dirt, "grass_top" => grass_top, "grass_side" => grass_side,
        "cobblestone" => cobble, "planks_oak" => planks, "bedrock" => bedrock, "sand" => sand, "gravel" => gravel,
        "log_oak" => log_side, "log_oak_top" => log_top, "leaves_oak" => leaves, "brick" => brick, "coal_ore" => coal_ore, "iron_ore" => iron_ore, "gold_ore" => gold_ore, "diamond_ore" => diamond_ore, _ => return None };
    Some(std::array::from_fn(|i| f((i % 16) as i32, (i / 16) as i32)))
}

fn shade(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
fn avg(p: [u32; 4]) -> u32 { let f = |s: u32| p.iter().map(|c| (c >> s) & 255).sum::<u32>() / 4; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }

/// Atlas completo: `STRIDE` pixels por (textura × nível). Construído uma vez.
pub fn pixels() -> &'static [u32] {
    static A: OnceLock<Vec<u32>> = OnceLock::new();
    A.get_or_init(|| {
        let mut o = Vec::with_capacity(NAMES.len() * 4 * STRIDE);
        for n in NAMES { let b = base(n).unwrap(); for k in LEVELS {
            let mut m: Vec<u32> = b.iter().map(|&c| shade(c, k)).collect();
            let mut s: usize = 16;
            while s >= 1 {
                o.extend(&m);
                if s == 1 { break }
                m = (0..s / 2).flat_map(|y| (0..s / 2).map(move |x| (x, y))).map(|(x, y)| { let i = |dx: usize, dy: usize| m[(y * 2 + dy) * s + x * 2 + dx]; avg([i(0, 0), i(1, 0), i(0, 1), i(1, 1)]) }).collect();
                s /= 2;
            }
        } }
        o
    })
}

/// Id de textura para `Vertex::tile` (0 = sem textura): `nível` 0..3 de `LEVELS`.
pub fn tile(name: &str, level: usize) -> u16 { NAMES.iter().position(|&n| n == name).map_or(0, |i| (i * 4 + level.min(3) + 1) as u16) }

/// Atlas em grade p/ GPU (GL/Vulkan): `COLS` tiles 16×16 por linha, só mip 0, RGBA8. Devolve (largura, altura potência de 2, pixels).
pub const COLS: usize = 8;
pub fn grid() -> (usize, usize, Vec<u8>) {
    let (px, n) = (pixels(), pixels().len() / STRIDE);
    let (aw, ah) = (COLS * 16, (n.div_ceil(COLS) * 16).next_power_of_two());
    let mut img = vec![0u8; aw * ah * 4];
    for t in 0..n { for y in 0..16 { for x in 0..16 {
        let c = px[t * STRIDE + y * 16 + x]; let (gx, gy) = ((t % COLS) * 16 + x, (t / COLS) * 16 + y);
        img[(gy * aw + gx) * 4..][..4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8]);
    } } }
    (aw, ah, img)
}

/// Atlas do GL com mipmaps: o nível `m` (tiles de 16>>m px, `COLS` por linha) fica numa faixa própria à direita do anterior
/// (deslocamento x = 2·COLS·16·(1-2^-m)). O shader escolhe o nível pela derivada da tela e mistura 2 níveis (NEAREST + trilinear manual,
/// sem vazar entre tiles). Devolve (largura, altura potência de 2, pixels).
pub fn grid_mips() -> (usize, usize, Vec<u8>) {
    let (px, n) = (pixels(), pixels().len() / STRIDE);
    let (aw, ah) = (COLS * 16, (n.div_ceil(COLS) * 16).next_power_of_two());
    let w = aw * 2 - aw / 16;
    let mut img = vec![0u8; w * ah * 4];
    for m in 0..5usize {
        let (s, ox) = (16 >> m, aw * 2 - (aw * 2 >> m));
        for t in 0..n { for y in 0..s { for x in 0..s {
            let c = px[t * STRIDE + MIP[m] + y * s + x]; let (gx, gy) = (ox + (t % COLS) * s + x, (t / COLS) * s + y);
            img[(gy * w + gx) * 4..][..4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8]);
        } } }
    }
    (w, ah, img)
}
