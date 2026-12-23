//! Atlas de texturas 16x16 pixel-art, geradas por código (clean-room, sem PNG nem libs). Compartilhado por jogo, rasterizador e `rc-texgen`.
//! Cada textura vem pré-sombreada em 4 níveis de luz de face e com mipmaps (16,8,4,2,1): o rasterizador só faz 1 leitura por pixel.
use std::sync::OnceLock;

/// Nomes = `Block::tex` (textures/blocks/<nome>.png). `grass_side` é escolhido pelo mesher nas laterais da grama.
pub const NAMES: [&str; 21] = ["stone", "dirt", "grass_top", "grass_side", "cobblestone", "planks_oak", "bedrock",
    "sand", "gravel", "log_oak", "log_oak_top", "leaves_oak", "brick", "coal_ore", "iron_ore", "gold_ore", "diamond_ore", "tallgrass", "flower_dandelion", "flower_rose", "torch"];
/// Brilho por nível de face: 0 topo, 1 leste/oeste, 2 norte/sul, 3 base.
pub const LEVELS: [f32; 4] = [1.0, 0.8, 0.65, 0.5];
/// Pixels por (textura, nível): 256+64+16+4+1, e onde começa cada mip dentro dele.
pub const STRIDE: usize = 341;
pub const MIP: [usize; 5] = [0, 256, 320, 336, 340];

#[path = "art.rs"]
mod art;
use art::shade;

/// Textura base (mip 0) por nome: 256 pixels 0xAARRGGBB.
pub fn base(name: &str) -> Option<[u32; 256]> {
    let f: fn() -> art::Tex = match name {
        "stone" => art::stone,
        "dirt" => art::dirt,
        "grass_top" => art::grass_top,
        "grass_side" => art::grass_side,
        "cobblestone" => art::cobble,
        "planks_oak" => art::planks,
        "bedrock" => art::bedrock,
        "sand" => art::sand,
        "gravel" => art::gravel,
        "log_oak" => art::log_side,
        "log_oak_top" => art::log_top,
        "leaves_oak" => art::leaves,
        "brick" => art::brick,
        "coal_ore" => art::coal_ore,
        "iron_ore" => art::iron_ore,
        "gold_ore" => art::gold_ore,
        "diamond_ore" => art::diamond_ore,
        "tallgrass" => art::tall_grass,
        "flower_dandelion" => art::dandelion,
        "flower_rose" => art::poppy,
        "torch" => art::torch,
        _ => return None,
    };
    Some(f())
}

fn avg(p: [u32; 4]) -> u32 { let f = |s: u32| p.iter().map(|c| (c >> s) & 255).sum::<u32>() / 4; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }

const PLANTS: usize = 17;   // índice da primeira planta em `NAMES`
/// Mip de planta: texel visível só se 2+ dos 4 de origem eram, com a cor apenas deles (senão vira quadrado escuro ao longe).
fn keep_holes(m: &mut [u32], up: &[u32], s: usize) {
    for (i, t) in m.iter_mut().enumerate() {
        let (x, y) = (i % s * 2, i / s * 2);
        let v: Vec<u32> = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|&(dx, dy)| up[(y + dy) * s * 2 + x + dx]).filter(|c| c >> 24 != 0).collect();
        let f = |sh: u32| v.iter().map(|c| (c >> sh) & 255).sum::<u32>() / v.len().max(1) as u32;
        *t = if v.len() >= 2 { 0xFF00_0000 } else { 0 } | f(16) << 16 | f(8) << 8 | f(0);
    }
}

/// Atlas completo: `STRIDE` pixels por (textura × nível). Construído uma vez.
pub fn pixels() -> &'static [u32] {
    static A: OnceLock<Vec<u32>> = OnceLock::new();
    A.get_or_init(|| {
        let mut o = Vec::with_capacity(NAMES.len() * 4 * STRIDE);
        for n in NAMES { let b = base(n).unwrap(); for k in LEVELS {
            let mut m: Vec<u32> = b.iter().map(|&c| if c >> 24 == 0 { shade(c, k) & 0x00FF_FFFF } else { shade(c, k) }).collect(); // vão continua com alfa 0
            let mut s: usize = 16;
            while s >= 1 {
                o.extend(&m);
                if s == 1 { break }
                m = (0..s / 2).flat_map(|y| (0..s / 2).map(move |x| (x, y))).map(|(x, y)| { let i = |dx: usize, dy: usize| m[(y * 2 + dy) * s + x * 2 + dx]; avg([i(0, 0), i(1, 0), i(0, 1), i(1, 1)]) }).collect();
                s /= 2;
                if NAMES[PLANTS..].contains(&n) { keep_holes(&mut m, &o[o.len() - 4 * s * s..], s) }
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
