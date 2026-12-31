//! Arte 16x16 (clean-room). Regras: rampas de 5 tons com matiz deslocado (sombra fria, luz quente),
//! quantização por proporção (contraste controlado), sem pixels órfãos, luz no alto/esquerda, emenda nas 4 bordas.
pub type Tex = [u32; 256];
type Ramp = [u32; 5];

const fn op(c: u32) -> u32 { c | 0xFF00_0000 }
fn at(x: i32, y: i32) -> usize { (y.rem_euclid(16) * 16 + x.rem_euclid(16)) as usize }
fn each(f: impl Fn(i32, i32) -> u32) -> Tex { std::array::from_fn(|i| f(i as i32 % 16, i as i32 / 16)) }
fn hh(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ s.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
fn rnd(x: i32, y: i32, s: u32) -> f32 { (hh(x, y, s) & 1023) as f32 / 1023.0 }
/// Ruído suave periódico, com célula `cw`×`ch` (divisores de 16).
fn noise(x: i32, y: i32, s: u32, cw: i32, ch: i32) -> f32 {
    let (x, y) = (x.rem_euclid(16), y.rem_euclid(16));
    let g = |i: i32, j: i32| rnd(i % (16 / cw), j % (16 / ch), s);
    let (fx, fy) = ((x % cw) as f32 / cw as f32, (y % ch) as f32 / ch as f32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (x / cw, y / ch);
    let a = g(i, j) + (g(i + 1, j) - g(i, j)) * sx;
    let b = g(i, j + 1) + (g(i + 1, j + 1) - g(i, j + 1)) * sx;
    a + (b - a) * sy
}
/// Distribui a rampa pelos pixels ordenados pelo campo: `w` = % de cada tom (soma 100).
fn quant(field: impl Fn(i32, i32) -> f32, p: Ramp, w: [usize; 5]) -> Tex {
    let v: Vec<f32> = (0..256).map(|i| field(i % 16, i / 16)).collect();
    let mut ord: Vec<usize> = (0..256).collect();
    ord.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut o = [0; 256];
    let (mut tone, mut lim) = (0, w[0] * 256 / 100);
    for (rank, &i) in ord.iter().enumerate() {
        while rank >= lim && tone < 4 { tone += 1; lim += w[tone] * 256 / 100 }
        o[i] = op(p[tone]);
    }
    o
}
/// Remove pixel sem nenhum vizinho igual (ruído que parece sujeira).
fn tidy(t: Tex) -> Tex {
    each(|x, y| {
        let c = t[at(x, y)];
        let n = [t[at(x - 1, y)], t[at(x + 1, y)], t[at(x, y - 1)], t[at(x, y + 1)]];
        if n.contains(&c) { c } else { n[0] }
    })
}
pub fn shade(c: u32, k: f32) -> u32 {
    let f = |s: u32| ((((c >> s) & 255) as f32 * k) as u32).min(255);
    0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0)
}
/// Desenho em ASCII: índice de `key` -> cor; '.' mantém o fundo.
fn paint(mut t: Tex, m: &[&str; 16], key: &str, col: &[u32]) -> Tex {
    for (y, row) in m.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if let Some(i) = key.find(ch) { t[y * 16 + x] = op(col[i]) }
        }
    }
    t
}

const STONE: Ramp = [0x636367, 0x717174, 0x7E7E7F, 0x8A8988, 0x999692];
const DIRT: Ramp = [0x4E3324, 0x68452F, 0x815739, 0x986B47, 0xB4875C];
const GRASS: Ramp = [0x4E6A37, 0x59763D, 0x648243, 0x6F8D49, 0x7C9952];
const SAND: Ramp = [0xC4AC7C, 0xD3BF8E, 0xDDCD9C, 0xE6D9AA, 0xF1E7BD];
const WOOD: Ramp = [0x5E4327, 0x86643A, 0x9E7B48, 0xB29056, 0xC6A568];
const BARK: Ramp = [0x33261A, 0x4C3922, 0x664F2F, 0x7C623B, 0x977A49];
const LEAF: Ramp = [0x233820, 0x2E4828, 0x395830, 0x456838, 0x547943];

pub fn stone() -> Tex { tidy(quant(|x, y| noise(x, y, 4, 8, 2) * 0.6 + noise(x, y, 5, 4, 4) * 0.3 + rnd(x, y, 6) * 0.1, STONE, [8, 22, 40, 22, 8])) }

pub fn dirt() -> Tex {
    let mut t = tidy(quant(|x, y| noise(x, y, 11, 4, 4) * 0.35 + noise(x, y, 12, 2, 2) * 0.45 + rnd(x, y, 13) * 0.2, DIRT, [10, 24, 36, 22, 8]));
    for (x, y) in [(3, 2), (11, 5), (6, 10), (13, 13)] {
        t[at(x, y)] = op(0xA69587); t[at(x + 1, y)] = op(0x8C7A6D);
        t[at(x, y + 1)] = op(DIRT[0]); t[at(x + 1, y + 1)] = op(DIRT[0]);
    }
    t
}

pub fn grass_top() -> Tex {
    // lâminas curtas: a diferença com o pixel de baixo cria ponta clara e base escura
    let base = |x, y| noise(x, y, 21, 4, 4) * 0.3 + rnd(x, y, 22) * 0.7;
    quant(|x, y| base(x, y) * 0.65 + (base(x, y) - base(x, (y + 1) % 16)) * 0.35, GRASS, [8, 22, 38, 24, 8])
}

pub fn grass_side() -> Tex {
    let (g, d) = (grass_top(), dirt());
    const H: [i32; 16] = [3, 4, 3, 3, 5, 6, 4, 3, 3, 4, 6, 4, 3, 5, 4, 3];
    each(|x, y| {
        let h = H[x as usize];
        if y == 0 { g[at(x, y)] }
        else if y < h - 1 { g[at(x, y)] }
        else if y == h - 1 { op(GRASS[if h > 3 { 1 } else { 0 }]) }
        else if y == h { shade(d[at(x, y)], 0.68) }
        else { d[at(x, y)] }
    })
}

/// Voronoi periódico: (pedra mais próxima, folga até a segunda).
fn voro(x: i32, y: i32, seeds: &[(i32, i32)]) -> (usize, f32) {
    let mut d: Vec<(f32, usize)> = seeds.iter().enumerate().map(|(i, &(sx, sy))| {
        let w = |a: i32| a.rem_euclid(16).min((-a).rem_euclid(16)) as f32;
        (w(x - sx).hypot(w(y - sy)), i)
    }).collect();
    d.sort_by(|a, b| a.0.total_cmp(&b.0));
    (d[0].1, d[1].0 - d[0].0)
}
fn stones(seeds: &[(i32, i32)], tones: &[u32], mortar: u32, gap: f32, s: u32) -> Tex {
    each(|x, y| {
        let (c, g) = voro(x, y, seeds);
        if g < gap { return op(mortar) }
        let edge = |dx, dy| { let (c2, g2) = voro((x + dx + 16) % 16, (y + dy + 16) % 16, seeds); c2 != c || g2 < gap };
        let k = if edge(-1, 0) || edge(0, -1) { 1.17 } else if edge(1, 0) || edge(0, 1) { 0.8 } else if rnd(x, y, s) > 0.8 { 0.92 } else { 1.0 };
        shade(tones[c % tones.len()], k)
    })
}
pub fn cobble() -> Tex {
    stones(&[(2, 2), (8, 1), (13, 3), (4, 7), (10, 7), (15, 9), (1, 12), (7, 12), (12, 13)],
        &[0x858586, 0x97958F, 0x777779, 0x8E8D8C], 0x4A4A4F, 1.0, 62)
}
pub fn gravel() -> Tex {
    stones(&[(1, 1), (5, 2), (10, 1), (14, 3), (3, 5), (8, 5), (12, 7), (1, 9), (6, 9), (10, 11), (15, 11), (3, 13), (8, 14), (13, 15)],
        &[0x8D8785, 0x807269, 0xA19C99, 0x6F6B6A, 0x93837A], 0x55504E, 0.55, 93)
}

pub fn bedrock() -> Tex { tidy(quant(|x, y| noise(x, y, 51, 4, 2) * 0.6 + noise(x, y, 52, 2, 4) * 0.4, [0x1C1C1F, 0x333336, 0x525254, 0x727171, 0x9A9894], [18, 26, 30, 18, 8])) }

pub fn sand() -> Tex { tidy(quant(|x, y| noise(x, y, 81, 8, 4) * 0.3 + noise(x, y, 82, 2, 2) * 0.25 + rnd(x, y, 83) * 0.45, SAND, [5, 20, 46, 23, 6])) }

pub fn planks() -> Tex {
    each(|x, y| {
        let (b, row) = (y / 4, y % 4);
        let joint = [12, 4, 9, 1][b as usize];
        if row == 3 { return op(WOOD[0]) }
        if x == joint { return op(WOOD[0]) }
        if row == 1 && (x == (joint + 2) % 16 || x == (joint + 14) % 16) { return op(0x4A3520) } // pregos
        let v = noise(x, y, 70 + b as u32, 8, 1) + (rnd(x / 3, y, 75) - 0.5) * 0.3;
        let mut i = if v < 0.34 { 2 } else if v > 0.68 { 4 } else { 3 };
        if row == 2 { i -= 1 }
        if x == (joint + 1) % 16 { i = (i + 1).min(4) }
        op(WOOD[i])
    })
}

pub fn log_side() -> Tex {
    // casca desenhada à mão: sulcos verticais interrompidos (a = fundo do sulco … e = crista iluminada)
    paint([0; 256], &[
        "dcabddcbadcaedcb", "dcaceccbadbaedca", "ecacdcabdcbadcca", "edbcdcaceccaccba",
        "ddbadcaceccadcad", "dcbadbaddcbadcad", "ccaedcaddbcaccae", "dbaedcacdabedbad",
        "dbadccacdacedbad", "ecaaccbadacdcbac", "ecadcabdcacdcaac", "dcadcabecbbdcaec",
        "dcacbaaecbadbaec", "dbaedcadcbaecaec", "dcaedcbadcaedcac", "dcadecbadcaeccab",
    ], "abcde", &BARK)
}

pub fn log_top() -> Tex {
    // anéis quadrados de cantos arredondados, envoltos pela casca
    let bark = log_side();
    const RING: [u32; 7] = [0x9C7C48, 0xBC985C, 0xB8945A, 0x98763F, 0xC4A266, 0xB28F54, 0x8A6A38];
    each(|x, y| {
        let (dx, dy) = ((x as f32 - 7.5).abs(), (y as f32 - 7.5).abs());
        let m = dx.max(dy);
        if m > 7.0 { return bark[at(x, y)] }
        if m > 6.0 { return op(BARK[1]) }
        let corner = dx == dy && m > 1.0;
        let d = (m - if corner { 1.0 } else { 0.0 }) as usize;
        let c = RING[[6, 1, 3, 2, 0, 4, 1][d.min(6)]];
        shade(c, 0.95 + rnd(x, y, 104) * 0.1)
    })
}

pub fn leaves() -> Tex {
    // desenhado à mão: tufos com ponta clara (d, e) e base escura (a); '.' = vão
    paint([0x0010_260D; 256], &[
        "bcdcb.abc.baabcb", "cdedcbabcddcb.cd", "bcdcbaa.bcedcbcd", "abcba.bcdbc.cabc",
        ".aaabcdedcbbaaab", "bcba.dedcbaa.bcb", "cedcbbcbaabcbcde", "dcdcbaaa.bcdc.cd",
        "bcba..bcbacedcab", "aaabcbcdcbbcbaaa", ".bcdedcbaaaa.bcb", "bc.edcbaa.bcbcde",
        "abcdcba.bcdedcdc", "a.bba.abcdedcbcb", "bcbaabcbabcbaaaa", "cdcb.bcdcb.a.abc",
    ], "abcde", &LEAF)
}

/// Blocos de pedra cinza em duas fiadas, com junta escura e quina clara.
pub fn stone_brick() -> Tex {
    each(|x, y| {
        let (row, xo) = (y % 8, (x + (y / 8) * 8) % 16);
        if row == 7 || xo == 15 { return op(0x55555A) }
        let k = if row == 0 || xo == 0 { 1.15 } else if row == 6 || xo == 14 { 0.85 } else if rnd(x, y, 140) > 0.75 { 0.92 } else { 1.0 };
        shade(0x808084, k)
    })
}
pub fn brick() -> Tex {
    const R: [u32; 4] = [0x8E4534, 0x9C4E3A, 0x843C30, 0xA65A41];
    each(|x, y| {
        let (row, xo) = (y % 4, (x + (y / 4 % 2) * 4) % 16);
        if row == 3 || xo % 8 == 7 { return op(if row == 3 && rnd(x, y, 123) > 0.7 { 0x968D86 } else { 0xB3AAA0 }) }
        let c = R[(hh((x + (y / 4 % 2) * 4) % 16 / 8, y / 4, 121) % 4) as usize];
        let k = if row == 0 { 1.18 } else if row == 2 { 0.8 } else if xo % 8 == 0 { 1.08 } else if rnd(x, y, 122) > 0.8 { 0.9 } else { 1.0 };
        shade(c, k)
    })
}

// minérios: a = brilho, b = cor, c = sombra, d = contorno
fn ore(m: &[&str; 16], p: [u32; 4]) -> Tex { paint(stone(), m, "abcd", &p) }
pub fn coal_ore() -> Tex { ore(&[
    "................", "...bbc..........", "..abbbc....bb...", "..bbccd...abbc..",
    "...cdd.....ccd..", "................", "......abb.......", ".....abbbbc.....",
    ".....bbbccd.....", "......ccdd......", "..bb........abc.", ".abbc......abbcd",
    "..ccd......bccd.", "........bbc..dd.", ".......abccd....", "................"],
    [0x55555C, 0x343438, 0x1F1F23, 0x505054]) }
pub fn iron_ore() -> Tex { ore(&[
    "................", "..........aab...", "...aa....abbbc..", "..abbc....bccd..",
    "..bccd.....dd...", "...dd...........", "........ab......", ".......abbc.....",
    "..ab...bbcd.....", ".abbc...dd......", "..cdd......aab..", "..........abbbc.",
    ".....ab....cccd.", "....abbc....dd..", ".....ccd........", "................"],
    [0xF0D2BC, 0xD6A98B, 0xA87A5E, 0x605955]) }
pub fn gold_ore() -> Tex { ore(&[
    "................", "...ab...........", "..abbc.....ab...", "...cd.....abbc..",
    "...........bccd.", "......aab...dd..", ".....abbbc......", "......bccd......",
    ".......dd.......", ".ab.........ab..", "abbc.......abbc.", ".ccd........ccd.",
    "......ab........", ".....abbc..ab...", "......cd...cd...", "................"],
    [0xFFF9B0, 0xF4CE3C, 0xC08A1E, 0x615F58]) }
pub fn diamond_ore() -> Tex { ore(&[
    "................", "..........a.....", "....a....abc....", "...abc..abbcd...",
    "..abbcd..ccd....", "...ccd....d.....", "....d...........", "........a.......",
    ".......abc...a..", "........cd..abc.", "..a..........cd.", ".abc............",
    "abbcd.....a.....", ".ccd.....abbc...", "..d.......ccd...", "................"],
    [0xE4FFFA, 0x62E4E4, 0x249AA6, 0x56646A]) }

// plantas: fundo com alfa 0 (cor escura vale para os mips)
pub fn tall_grass() -> Tex {
    let mut t: Tex = [0x0026_4A1B; 256];
    // lâminas curvas (base x, altura, curvatura), das de trás (escuras) para as da frente (claras)
    for (i, (x, h, bend)) in [(2, 9, -2), (6, 11, -3), (10, 10, 3), (13, 8, 2), (4, 7, -3), (8, 13, 1), (12, 11, 3), (1, 5, -1), (7, 8, 3), (9, 6, -2), (14, 5, 1), (5, 5, 1)].into_iter().enumerate() {
        for k in 0..h {
            let bx: i32 = x + bend * k * k / (h * h);
            let tone = (1 + i / 4 + (k * 2 / h) as usize).min(4);
            if (0..16).contains(&bx) { t[at(bx, 15 - k)] = op(LEAF[tone]) }
        }
    }
    t
}
fn flower(m: &[&str; 16], head: [u32; 3]) -> Tex {
    let mut t = paint([0x0026_4A1B; 256], m, "xyzgh", &[head[0], head[1], head[2], LEAF[2], LEAF[4]]);
    // tufo de folhas no pé e um botão ao lado, para a planta não ser só um talo
    for (x, y, c) in [(3, 13, LEAF[4]), (4, 14, LEAF[3]), (5, 15, LEAF[2]), (6, 15, LEAF[1]), (12, 12, LEAF[4]), (11, 13, LEAF[3]), (10, 14, LEAF[2]), (9, 15, LEAF[1]),
        (5, 13, LEAF[3]), (6, 14, LEAF[2]), (10, 12, LEAF[3]), (9, 13, LEAF[2]), (11, 10, LEAF[2]), (11, 11, LEAF[2]), (11, 9, head[1]), (11, 8, head[0]), (12, 9, head[2])] {
        if t[at(x, y)] >> 24 == 0 { t[at(x, y)] = op(c) }
    }
    t
}
pub fn dandelion() -> Tex { flower(&[
    "................", "................", "................", "................",
    "......xx........", ".....xxxyx......", "....xxxyyyx.....", ".....yyyzy......",
    "......zzz.......", ".......g........", ".......g........", "....hh.g........",
    ".....hgg.hh.....", ".......ggh......", ".......g........", "......hgh......."],
    [0xFFF26A, 0xF6CB22, 0xCD8B12]) }
pub fn poppy() -> Tex { flower(&[
    "................", "................", "................", ".....xx.xx......",
    "....xxxyxxy.....", "....xyzzzyy.....", ".....yzzzy......", "......yyy.......",
    ".......g........", ".......g........", "........g.......", "....hh..g.......",
    ".....hg.g.hh....", "......hggh......", ".......g........", ".......g........"],
    [0xE8453A, 0xB7232A, 0x3B1316]) }

/// Flores novas: formatos (tulipa, margarida, pompom, cacho, espiga) com cores próprias.
pub fn new_flower(name: &str) -> Option<Tex> {
    const TULIP: [&str; 16] = ["................", "................", "................", "................", ".....x.x.x......", ".....xxyxy......",
        ".....xyyyz......", ".....yyyzz......", "......yzz.......", ".......g........", "....h..g..h.....", "....hh.g.hh.....",
        ".....h.g.h......", ".....hhghh......", "......hgh.......", ".......g........"];
    const DAISY: [&str; 16] = ["................", "................", "................", "......x.x.......", "....x.xxx.x.....", ".....xxyxx......",
        "....xxyzzxx.....", ".....xxzxx......", "....y.xxx.y.....", "......ygy.......", ".......g........", "........g.......",
        "....hh..g.......", ".....hh.g.hh....", "......hggh......", ".......g........"];
    const BALL: [&str; 16] = ["................", "................", "......xyx.......", ".....xyxyz......", "....xyxyxyz.....", "....yxyxyzy.....",
        ".....yzyzy......", "......zyz.......", ".......g........", ".......g........", ".......g........", "........g.......",
        ".....h..g.......", ".....hh.g.h.....", "......hggh......", ".......g........"];
    const BUNCH: [&str; 16] = ["................", "................", "................", "................", "................", "...x......x.....",
        "..xzx.x..xzx....", "...x.xzx..x.....", "...g..x...g.x...", "....g.g..g.xzx..", ".x..g.g..g..x...", "xzx.g.g.g..g....",
        ".x.hhgggg.hg....", "..g.hhgghhh.....", "...ghhgghg......", "......gg........"];
    const SPIKE: [&str; 16] = ["................", "....x.......x...", "...xyx..x..xyx..", "....z..xyx..z...", "...xyx..z..xyx..", "....z..xyx..z...",
        "...xyx..z..xyx..", "....g..xyx..g...", "....g...z...g...", ".....g..g..g....", ".....g..g..g....", "......g.g.g.....",
        "...h..g.g.g.h...", "....hh.ggg.hh...", ".....hhgggh.....", "......ggg......."];
    let (m, c): (&[&str; 16], [u32; 3]) = match name.strip_prefix("flower_")? {
        "blue_orchid" => (&DAISY, [0x4FD4F5, 0x1FA0E0, 0xF2F27A]), "allium" => (&BALL, [0xD9A6F0, 0xB56BDB, 0x8A45B0]),
        "houstonia" => (&BUNCH, [0xEEF4FF, 0xC5D2F0, 0xF6D63C]), "tulip_red" => (&TULIP, [0xF2503C, 0xD02A28, 0x961B22]),
        "tulip_orange" => (&TULIP, [0xFFA63D, 0xF07D18, 0xB85710]), "tulip_white" => (&TULIP, [0xFFFFFF, 0xE4EAE2, 0xB9C4B6]),
        "tulip_pink" => (&TULIP, [0xFFC6E0, 0xF58FC0, 0xC85C94]), "oxeye_daisy" => (&DAISY, [0xFFFFFF, 0xFFE14A, 0xD89A16]),
        "cornflower" => (&DAISY, [0x6C8CFF, 0x3C57D6, 0x25307F]), "lavender" => (&SPIKE, [0xC4A0F5, 0x9C72E0, 0x7650B8]),
        _ => return None,
    };
    Some(flower(m, c))
}

/// Tocha: cabo nas colunas 7-8, chama no alto.
pub fn torch() -> Tex { each(|x, y| {
    if !(7..=8).contains(&x) || y < 6 { return 0 }
    op(match (x, y) { (7, 6) => 0xFFF6B0, (8, 6) => 0xFFD33A, (7, 7) => 0xFFB11E, (8, 7) => 0xF27A12, (7, _) => 0x8A6433, _ => 0x5E4220 })
}) }

/// Trigo: talos que sobem a cada estágio; maduro fica dourado com espigas.
fn wheat(top: usize, stem: u32, head: u32) -> Tex {
    let mut t: Tex = [0x0026_4A1B; 256];
    for (i, x) in [1i32, 4, 7, 10, 13].into_iter().enumerate() {
        let h = top as i32 + [1, 0, 2, 0, 1][i];
        for y in h..16 { t[at(x, y)] = op(if y > 12 { shade(stem, 0.75) } else { stem }) }
        // folha caída e espiga com grãos alternados e aristas
        for k in 1..4 { if 14 - k > h { t[at(x + if i % 2 == 0 { k.min(2) } else { -k.min(2) }, 14 - k)] = op(shade(stem, 0.85)) } }
        for y in h..(h + 6).min(14) {
            t[at(x, y)] = op(head);
            let side = if (y - h) % 2 == 0 { -1 } else { 1 };
            t[at(x + side, y)] = op(shade(head, if side < 0 { 1.12 } else { 0.8 }));
        }
        if h > 0 { t[at(x, h - 1)] = op(shade(head, 1.15)) }
    }
    t
}
/// Haste da base do trigo alto: talos até o topo, sem espigas.
pub fn wheat_stalk() -> Tex {
    let mut t: Tex = [0x0026_4A1B; 256];
    for (i, x) in [1i32, 4, 7, 10, 13].into_iter().enumerate() {
        for y in 0..16 { t[at(x, y)] = op(shade(0x9A8A30, if y > 11 { 0.75 } else { 1.0 })) }
        for k in 1..4 { t[at(x + if i % 2 == 0 { k.min(2) } else { -k.min(2) }, 9 - k + i as i32 % 3)] = op(shade(0x9A8A30, 0.85)) }
    }
    t
}
pub fn wheat_0() -> Tex { wheat(11, 0x3E7A22, 0x5FA030) }
pub fn wheat_1() -> Tex { wheat(7, 0x4C8A26, 0x78B438) }
pub fn wheat_2() -> Tex { wheat(2, 0x9A8A30, 0xE0C050) }

/// Beterraba: folhas que crescem; madura mostra a raiz roxa rente ao chão.
fn beet(top: usize, leaf: u32, ripe: bool) -> Tex { root_crop(top, leaf, ripe, 0xFF8A2040) }
fn root_crop(top: usize, leaf: u32, ripe: bool, root: u32) -> Tex {
    let mut t: Tex = [0x0026_4A1B; 256];
    for (i, x) in [3i32, 8, 12].into_iter().enumerate() {
        let h = top as i32 + [0, 1, 0][i];
        for y in h..16 { t[at(x, y)] = op(shade(leaf, 0.7)) }
        // folíolos em pares, abertos em V
        for (n, y) in (h..13).step_by(2).enumerate() {
            let w = 1 + (n as i32).min(1);
            for d in 1..=w { for side in [-1, 1] { t[at(x + side * d, y + 1 - d)] = op(shade(leaf, if side < 0 { 1.2 } else { 0.95 })) } }
        }
        t[at(x, h)] = op(shade(leaf, 1.25));
        if ripe {   // ombro da raiz aparecendo na terra
            for dx in -1..=1 { t[at(x + dx, 14)] = op(shade(root, if dx < 0 { 1.15 } else if dx > 0 { 0.75 } else { 1.0 })) }
            t[at(x, 13)] = op(root); t[at(x, 15)] = op(shade(root, 0.7));
        }
    }
    t
}
pub fn carrot_0() -> Tex { root_crop(11, 0x5AA838, false, 0xFFE07818) }
pub fn carrot_1() -> Tex { root_crop(8, 0x4E9A30, false, 0xFFE07818) }
pub fn carrot_2() -> Tex { root_crop(5, 0x459028, true, 0xFFE07818) }
pub fn potato_0() -> Tex { root_crop(11, 0x6A9040, false, 0xFFC89C50) }
pub fn potato_1() -> Tex { root_crop(8, 0x5C8038, false, 0xFFC89C50) }
pub fn potato_2() -> Tex { root_crop(5, 0x507030, true, 0xFFC89C50) }
pub fn beet_0() -> Tex { beet(11, 0x4F9030, false) }
pub fn beet_1() -> Tex { beet(8, 0x468A2C, false) }
pub fn beet_2() -> Tex { beet(5, 0x3C7A28, true) }
fn chest_wood(x: usize, y: usize) -> u32 { if x == 0 || x == 15 || y == 0 || y == 15 { 0xFF4A3010 } else if y % 5 == 0 { 0xFF7A5220 } else { 0xFFA8762E } }
pub fn chest() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (7..=8).contains(&x) && (5..=8).contains(&y) { 0xFFC8C8C8 } else if y == 5 { 0xFF4A3010 } else { chest_wood(x, y) } }) }
pub fn chest_top() -> Tex { std::array::from_fn(|i| chest_wood(i % 16, i / 16)) }

/// Bomba nuclear: aço verde-oliva, faixas de perigo e trevo radioativo.
pub fn nuke_side() -> Tex { each(|x, y| {
    if y < 3 || y > 12 { return op(if (x + y) / 3 % 2 == 0 { 0xF2C21C } else { 0x1C1C1C }) }
    let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
    let r = dx.hypot(dy);
    if r < 1.2 { return op(0x151515) }
    if r < 4.6 { let blade = (dy.atan2(dx).to_degrees() + 150.0).rem_euclid(120.0) < 60.0; return op(if blade && r > 2.0 { 0x151515 } else { 0xFFD628 }) }
    op(if x == 0 { 0x76845A } else if x == 15 { 0x333B24 } else if rnd(x, y, 91) > 0.8 { 0x4A5533 } else { 0x56633C })
}) }
/// Explosivos: corpo colorido, cinta e um símbolo por tipo.
pub fn bomb<const K: usize>() -> Tex { std::array::from_fn(|i| {
    let (x, y) = ((i % 16) as i32, (i / 16) as i32);
    let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
    let body = [0xFFC8301C, 0xFF3C7A30, 0xFF707880, 0xFFD89018, 0xFF241838][K];
    let mark = match K { 0 => (6..=9).contains(&y), 1 => (x % 5 == 2) && (y % 5 == 2), 2 => dy > -4.0 && dy < 5.0 && dx.abs() < (5.0 - dy) * 0.6,
        3 => (dx + dy.abs()).abs() < 1.5 || (dx - 4.0 + dy.abs()).abs() < 1.5, _ => { let r = dx.hypot(dy); (3.0..5.0).contains(&r) } };
    if mark && (2..=13).contains(&y) { [0xFFF0E8D8, 0xFFF0E060, 0xFF202428, 0xFF202020, 0xFFC060FF][K] }
    else if y == 0 || y == 15 || x % 4 == 0 { (body >> 1 & 0x007F7F7F) | 0xFF000000 } else { body }
}) }
pub fn nuke_top() -> Tex { each(|x, y| {
    let r = (x as f32 - 7.5).hypot(y as f32 - 7.5);
    op(if r < 2.0 { if x + y < 15 { 0xFF6A50 } else { 0xD02818 } } else if r < 3.2 { 0x20241A }
       else if (x == 2 || x == 13) && (y == 2 || y == 13) { 0xC8CCC0 }
       else if x == 0 || y == 0 { 0x8A9470 } else if x == 15 || y == 15 { 0x2C331F } else { 0x56633C })
}) }
/// Cana: três hastes com nós, fundo vazado.
pub fn reeds() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); match x { 2 | 3 | 7 | 8 | 12 | 13 => if (y + x / 5 * 3) % 5 == 0 { 0xFF4E8C34 } else if x == 2 || x == 7 || x == 12 { 0xFF9BD46A } else { 0xFF74B84C }, _ => 0 } }) }
pub fn hopper() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x == 0 || x == 15 || y == 0 || y == 6 { 0xFF6A6A6E } else if (x * 7 + y * 3) % 11 == 0 { 0xFF38383C } else { 0xFF48484C } }) }
pub fn piston_top() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x == 0 || x == 15 || y == 0 || y == 15 { 0xFF6E5430 } else if y % 4 == 0 { 0xFF8C6C3E } else { 0xFFB89458 } }) }
pub fn piston_side() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if y < 4 { if y == 3 { 0xFF6E5430 } else { 0xFFB89458 } } else if (x + y * 5) % 9 == 0 || y == 4 { 0xFF585858 } else { 0xFF7C7C7C } }) }
pub fn piston_bottom() -> Tex { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x % 15 == 0 || y % 15 == 0 { 0xFF4E4E4E } else if x == y { 0xFF5C5C5C } else { 0xFF707070 } }) }
