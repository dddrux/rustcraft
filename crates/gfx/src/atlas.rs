//! Atlas de texturas 16x16 pixel-art, geradas por código (clean-room, sem PNG nem libs). Compartilhado por jogo, rasterizador e `rc-texgen`.
//! Cada textura vem pré-sombreada em 4 níveis de luz de face e com mipmaps (16,8,4,2,1): o rasterizador só faz 1 leitura por pixel.
use std::sync::OnceLock;

/// Nomes = `Block::tex` (textures/blocks/<nome>.png). `grass_side` é escolhido pelo mesher nas laterais da grama.
pub const NAMES: [&str; 20] = ["stone", "dirt", "grass_top", "grass_side", "cobblestone", "planks_oak", "bedrock",
    "sand", "gravel", "log_oak", "log_oak_top", "leaves_oak", "brick", "coal_ore", "iron_ore", "gold_ore", "diamond_ore", "tallgrass", "flower_dandelion", "flower_rose"];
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

// Estilo vanilla 1.12.2 (desenhos originais): paletas curtas, relevo com luz no alto/esquerda e tudo emenda nas bordas.
/// Valor pseudoaleatório 0..1 por pixel.
fn rnd(x: i32, y: i32, s: u32) -> f32 { (hh(x, y, s) & 1023) as f32 / 1023.0 }
/// Ruído esticado na horizontal: riscos de `len` px, deslocados a cada linha.
fn streak(x: i32, y: i32, s: u32, len: i32) -> f32 { let o = (hh(0, y, s ^ 7) % 16) as i32; rnd((x + o).rem_euclid(16) / len, y, s) }
/// Célula de Voronoi (com repetição) que contém o pixel. Sementes numa grade `n`×`n` com desvio.
fn cell(x: i32, y: i32, n: i32, k: u32) -> i32 {
    let step = 16 / n;
    (0..n * n).min_by_key(|&i| {
        let (cx, cy) = (i % n, i / n);
        let sx = cx * step + (cy % 2) * step / 2 + (hh(i, 1, k) % step as u32) as i32;
        let sy = cy * step + (hh(i, 2, k) % step as u32) as i32;
        let w = |d: i32| d.rem_euclid(16).min((-d).rem_euclid(16));
        let (dx, dy) = (w(x - sx), w(y - sy));
        dx * dx + dy * dy
    }).unwrap()
}
/// Relevo da célula: +1 borda iluminada, -1 borda na sombra, 0 miolo.
fn bevel(x: i32, y: i32, n: i32, k: u32) -> i32 {
    let c = cell(x, y, n, k);
    let diff = |dx: i32, dy: i32| cell((x + dx).rem_euclid(16), (y + dy).rem_euclid(16), n, k) != c;
    if diff(1, 0) || diff(0, 1) { -1 } else if diff(-1, 0) || diff(0, -1) { 1 } else { 0 }
}

const DIRT: [u32; 5] = [0x593D29, 0x79553A, 0x866043, 0x966C4A, 0xB9855C];
const GRASS: [u32; 6] = [0x527C32, 0x62933B, 0x6EA342, 0x79B048, 0x86BD51, 0x95CA5E];
const STONE: [u32; 4] = [0x686868, 0x747474, 0x7F7F7F, 0x8F8F8F];
const WOOD: [u32; 4] = [0x8F7441, 0x9F844D, 0xAF8F55, 0xBC9862];

fn dirt(x: i32, y: i32) -> u32 {
    let r = rnd(x, y, 12);
    if r < 0.04 { return 0xFF6C6C6C } // pedrinhas cinzas
    let v = lvl(x, y, 11, 2, 0.75);
    tone(&DIRT, if r > 0.93 { 0.9 } else if r > 0.82 { 0.05 } else { 0.2 + v * 0.55 })
}
fn grass_top(x: i32, y: i32) -> u32 { tone(&GRASS, (lvl(x, y, 21, 2, 0.8) - 0.5) * 1.35 + 0.5) }
fn grass_side(x: i32, y: i32) -> u32 {
    let drop = |x: i32| { let r = hh(x.rem_euclid(16), 0, 31) % 10; 2 + (r > 2) as i32 + (r > 6) as i32 + 2 * (r > 8) as i32 };
    if y < drop(x) { if y == drop(x) - 1 { shade(grass_top(x, y), 0.82) } else { grass_top(x, y) } }
    else if y == drop(x) { shade(dirt(x, y), 0.72) } // sombra da grama sobre a terra
    else { dirt(x, y) }
}
fn stone(x: i32, y: i32) -> u32 { tone(&STONE, streak(x, y, 41, 4) * 0.7 + blot(x, y, 42, 4) * 0.3) }
fn bedrock(x: i32, y: i32) -> u32 {
    tone(&[0x222222, 0x333333, 0x555555, 0x636363, 0x979797], streak(x, y, 51, 2) * 0.55 + blot(x, y, 52, 4) * 0.6 - 0.08)
}
fn cobble(x: i32, y: i32) -> u32 {
    let (b, g) = (bevel(x, y, 3, 61), rnd(x, y, 63));
    let base = [0x747474, 0x7F7F7F, 0x8B8B8B][(hh(cell(x, y, 3, 61), 3, 62) % 3) as usize];
    let k = match b { -1 => 0.64, 1 => 1.24, _ => 0.94 + g * 0.14 };
    shade(base, k)
}
fn planks(x: i32, y: i32) -> u32 {
    let (b, row) = (y / 4, y % 4);
    if row == 3 { return tone(&[0x5F4A2B, 0x6B5433, 0x7A6039], rnd(x / 3, y, 74)) }
    let joint = [11, 3, 14, 7][b as usize];
    if x == joint { return 0xFF6B5433 }
    if (x == (joint + 2) % 16 || x == (joint + 14) % 16) && row == 1 { return 0xFF4F3E23 } // pregos
    let v = streak(x, y, 72, 5) * 0.75 + rnd(x, y, 73) * 0.25;
    tone(&WOOD, if row == 0 { v + 0.18 } else if row == 2 { v - 0.15 } else { v })
}
fn sand(x: i32, y: i32) -> u32 { tone(&[0xD1BA8A, 0xD9CE9F, 0xDBD3A0, 0xE3DBB0, 0xEEE4B9], (lvl(x, y, 81, 2, 0.8) - 0.5) * 1.3 + 0.5) }
fn gravel(x: i32, y: i32) -> u32 {
    let c = cell(x, y, 5, 91);
    let base = [0x8A8482, 0x77706D, 0x9B9492, 0x857268, 0x6E6864][(hh(c, 4, 92) % 5) as usize];
    shade(base, match bevel(x, y, 5, 91) { -1 => 0.72, 1 => 1.14, _ => 0.93 + rnd(x, y, 93) * 0.14 })
}
/// Casca de carvalho: placas verticais com luz à esquerda, sulcos escuros e um nó (0 = sulco .. 5 = brilho).
const BARK: [&[u8; 16]; 16] = [
    b"2431024310243102", b"2431024310253102", b"2531014320253102", b"1520013420243103",
    b"0420114320143203", b"1431024310043213", b"2431025310143102", b"2430025201243102",
    b"2431015100243002", b"3421024310253102", b"3420024320243101", b"2430014320142112",
    b"2531024310043012", b"2531024200143102", b"2421013100243102", b"2431024310243102"];
/// Lateral do tronco: a casca escurece nas bordas e clareia no meio, para parecer redondo.
fn log_side(x: i32, y: i32) -> u32 {
    let round = (std::f32::consts::PI * (x.rem_euclid(16) as f32 + 0.5) / 16.0).sin();
    shade(bark(x, y), 0.55 + 0.7 * round)
}
fn bark(x: i32, y: i32) -> u32 {
    let v = BARK[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize] - b'0';
    let c = [0x2E2112, 0x46341D, 0x5A4426, 0x6C5330, 0x80643A, 0x957747][v as usize];
    shade(c, 0.95 + rnd(x, y, 102) * 0.1)
}
/// Topo do tronco: moldura de casca, anéis bem marcados e miolo.
fn log_top(x: i32, y: i32) -> u32 {
    let (ax, ay) = ((2 * x - 15).abs() / 2, (2 * y - 15).abs() / 2);
    let d = ax.max(ay);
    if d >= 7 { return bark(x, y) }
    let ring = if ax == ay && d > 0 { d - 1 } else { d }; // cantos arredondados
    let c = match ring { 6 => 0xC29D62, 5 => 0xB08B52, 4 => 0x8A6A3B, 3 => 0xB8945A, 2 => 0x8A6A3B, 1 => 0xB08B52, _ => 0x6E522C };
    shade(c, 0.95 + rnd(x, y, 103) * 0.1)
}
fn leaves(x: i32, y: i32) -> u32 {
    if blot(x, y, 112, 2) * 0.5 + rnd(x, y, 113) * 0.5 < 0.36 { return 0x0017300C } // vãos transparentes (alfa 0; cor escura vale nos mips)
    let lit = rnd((x + 1) % 16, (y + 1) % 16, 111) - rnd(x, y, 111);
    tone(&[0x244A12, 0x2F5F17, 0x3A741C, 0x478A23, 0x58A32D], 0.5 + lit * 0.4 + (rnd(x, y, 114) - 0.5) * 0.5)
}
fn brick(x: i32, y: i32) -> u32 {
    let (row, xo) = (y % 4, (x + (y / 4 % 2) * 4) % 16);
    if row == 3 || xo % 8 == 7 { return tone(&[0x8A827C, 0x9E948C, 0xB4A99F], rnd(x, y, 123)) }
    let c = tone(&[0x85402F, 0x964A37, 0xA2533E, 0xB0604A], rnd(x, y, 122) * 0.6 + rnd(xo / 8, y / 4, 121) * 0.4);
    if row == 0 || xo % 8 == 0 { shade(c, 1.14) } else if row == 2 { shade(c, 0.82) } else { c }
}
/// Pepitas de minério: `a` brilho, `b` cor, `c` sombra, `.` pedra.
const ORE: [&[u8; 16]; 16] = [
    b"................", b"..........ab....", b"...ab....abbc...", b"..abbc....cc....",
    b"...bcc..........", b"...........a....", b".......ab.abbc..", b"......abbc.bcc..",
    b".......ccc......", b"..ab............", b".abbc...........", b"..bcc.....ab....",
    b".........abbbc..", b".....ab...bccc..", b"....abcc........", b"................"];
/// Pedra + pepitas (`p` = [brilho, cor, sombra]); `flip` espelha o desenho para cada minério diferir.
fn ore(x: i32, y: i32, flip: u8, p: [u32; 3]) -> u32 {
    let m = |x: i32, y: i32| ORE[(if flip & 2 != 0 { 15 - y } else { y }) as usize][(if flip & 1 != 0 { 15 - x } else { x }) as usize];
    match m(x, y) {
        b'.' => if x > 0 && y > 0 && m(x - 1, y - 1) != b'.' { shade(stone(x, y), 0.78) } else { stone(x, y) },
        c => 0xFF00_0000 | p[(c - b'a') as usize],
    }
}
fn coal_ore(x: i32, y: i32) -> u32 { ore(x, y, 0, [0x4A4A4A, 0x2E2E2E, 0x151515]) }
fn iron_ore(x: i32, y: i32) -> u32 { ore(x, y, 1, [0xE2C0AA, 0xD8AF93, 0xA9795C]) }
fn gold_ore(x: i32, y: i32) -> u32 { ore(x, y, 2, [0xFFFFB5, 0xFCEE4B, 0xC9961E]) }
fn diamond_ore(x: i32, y: i32) -> u32 { ore(x, y, 3, [0xD5FFF6, 0x5DECF5, 0x1E97A5]) }

/// Capim: lâminas de alturas variadas; fora delas, alfa 0.
fn tall_grass(x: i32, y: i32) -> u32 {
    let top = 3 + [5, 2, 7, 0, 4, 8, 1, 6, 3, 9, 2, 5, 0, 7, 3, 6][x as usize];
    let lean = if y < 8 { (x / 5) % 3 - 1 } else { 0 };
    if y < top || (x + lean) % 3 == 1 { return 0 }
    if y > 11 { 0xFF3A741C } else if (x + y) % 4 == 0 { 0xFF6DB53E } else { 0xFF4F9129 }
}
/// Haste com folha; `head` pinta a flor nos 7 primeiros texels de altura.
fn flower(x: i32, y: i32, head: [u32; 2]) -> u32 {
    let (dx, dy) = ((2 * x - 15).abs(), (2 * y - 9).abs());
    if dx + dy <= 8 { return head[(dx + dy <= 3) as usize] }
    if y >= 7 && (x == 7 || x == 8 && y > 10) || y == 12 && (5..7).contains(&x) || y == 11 && x == 5 { 0xFF3A741C } else { 0 }
}
fn dandelion(x: i32, y: i32) -> u32 { flower(x, y, [0xFFF5D93A, 0xFFE0A818]) }
fn poppy(x: i32, y: i32) -> u32 { flower(x, y, [0xFFD33A2C, 0xFF3A1410]) }

/// Textura base (mip 0) por nome: 256 pixels 0xAARRGGBB.
pub fn base(name: &str) -> Option<[u32; 256]> {
    let f: fn(i32, i32) -> u32 = match name {
        "stone" => stone, "dirt" => dirt, "grass_top" => grass_top, "grass_side" => grass_side,
        "cobblestone" => cobble, "planks_oak" => planks, "bedrock" => bedrock, "sand" => sand, "gravel" => gravel,
        "log_oak" => log_side, "log_oak_top" => log_top, "leaves_oak" => leaves, "brick" => brick, "coal_ore" => coal_ore, "iron_ore" => iron_ore, "gold_ore" => gold_ore, "diamond_ore" => diamond_ore, "tallgrass" => tall_grass, "flower_dandelion" => dandelion, "flower_rose" => poppy, _ => return None };
    Some(std::array::from_fn(|i| f((i % 16) as i32, (i / 16) as i32)))
}

fn shade(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) }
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
