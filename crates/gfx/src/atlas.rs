//! Atlas de texturas 16x16 pixel-art, geradas por código (clean-room, sem PNG nem libs). Compartilhado por jogo, rasterizador e `rc-texgen`.
//! Cada textura vem pré-sombreada em 4 níveis de luz de face e com mipmaps (16,8,4,2,1): o rasterizador só faz 1 leitura por pixel.
use std::sync::OnceLock;

/// Nomes = `Block::tex` (textures/blocks/<nome>.png). `grass_side` é escolhido pelo mesher nas laterais da grama.
pub const NAMES: [&str; 463] = ["stone", "dirt", "grass_top", "grass_side", "cobblestone", "planks_oak", "bedrock",
    "sand", "gravel", "log_oak", "log_oak_top", "leaves_oak", "brick", "coal_ore", "iron_ore", "gold_ore", "diamond_ore", "tallgrass", "flower_dandelion", "flower_rose", "torch",
    "planks_spruce", "planks_birch", "planks_jungle", "planks_acacia", "planks_big_oak",
    "log_spruce", "log_birch", "log_jungle", "log_acacia", "log_big_oak",
    "log_spruce_top", "log_birch_top", "log_jungle_top", "log_acacia_top", "log_big_oak_top",
    "grass_top@0", "grass_side@0", "leaves_oak@0", "tallgrass@0", "grass_top@1", "grass_side@1", "leaves_oak@1", "tallgrass@1", "grass_top@2", "grass_side@2", "leaves_oak@2", "tallgrass@2", "grass_top@3", "grass_side@3", "leaves_oak@3", "tallgrass@3", "grass_top@4", "grass_side@4", "leaves_oak@4", "tallgrass@4", "grass_top@5", "grass_side@5", "leaves_oak@5", "tallgrass@5", "grass_top@6", "grass_side@6", "leaves_oak@6", "tallgrass@6", "grass_top@7", "grass_side@7", "leaves_oak@7", "tallgrass@7", "grass_top@8", "grass_side@8", "leaves_oak@8", "tallgrass@8", "grass_top@9", "grass_side@9", "leaves_oak@9", "tallgrass@9", "grass_top@10", "grass_side@10", "leaves_oak@10", "tallgrass@10", "grass_top@11", "grass_side@11", "leaves_oak@11", "tallgrass@11", "grass_top@12", "grass_side@12", "leaves_oak@12", "tallgrass@12", "grass_top@13", "grass_side@13", "leaves_oak@13", "tallgrass@13", "grass_top@14", "grass_side@14", "leaves_oak@14", "tallgrass@14", "grass_top@15", "grass_side@15", "leaves_oak@15", "tallgrass@15", "grass_top@16", "grass_side@16", "leaves_oak@16", "tallgrass@16", "grass_top@17", "grass_side@17", "leaves_oak@17", "tallgrass@17", "grass_top@18", "grass_side@18", "leaves_oak@18", "tallgrass@18", "grass_top@19", "grass_side@19", "leaves_oak@19", "tallgrass@19", "grass_top@20", "grass_side@20", "leaves_oak@20", "tallgrass@20", "grass_top@21", "grass_side@21", "leaves_oak@21", "tallgrass@21", "grass_top@22", "grass_side@22", "leaves_oak@22", "tallgrass@22", "grass_top@23", "grass_side@23", "leaves_oak@23", "tallgrass@23", "grass_top@24", "grass_side@24", "leaves_oak@24", "tallgrass@24", "grass_top@25", "grass_side@25", "leaves_oak@25", "tallgrass@25", "grass_top@26", "grass_side@26", "leaves_oak@26", "tallgrass@26", "grass_top@27", "grass_side@27", "leaves_oak@27", "tallgrass@27", "grass_top@28", "grass_side@28", "leaves_oak@28", "tallgrass@28", "grass_top@29", "grass_side@29", "leaves_oak@29", "tallgrass@29", "grass_top@30", "grass_side@30", "leaves_oak@30", "tallgrass@30", "grass_top@31", "grass_side@31", "leaves_oak@31", "tallgrass@31", "grass_top@32", "grass_side@32", "leaves_oak@32", "tallgrass@32", "grass_top@33", "grass_side@33", "leaves_oak@33", "tallgrass@33", "grass_top@34", "grass_side@34", "leaves_oak@34", "tallgrass@34", "grass_top@35", "grass_side@35", "leaves_oak@35", "tallgrass@35", "grass_top@36", "grass_side@36", "leaves_oak@36", "tallgrass@36", "grass_top@37", "grass_side@37", "leaves_oak@37", "tallgrass@37", "grass_top@38", "grass_side@38", "leaves_oak@38", "tallgrass@38", "grass_top@39", "grass_side@39", "leaves_oak@39", "tallgrass@39", "grass_top@40", "grass_side@40", "leaves_oak@40", "tallgrass@40", "grass_top@41", "grass_side@41", "leaves_oak@41", "tallgrass@41", "grass_top@42", "grass_side@42", "leaves_oak@42", "tallgrass@42", "grass_top@43", "grass_side@43", "leaves_oak@43", "tallgrass@43", "grass_top@44", "grass_side@44", "leaves_oak@44", "tallgrass@44", "grass_top@45", "grass_side@45", "leaves_oak@45", "tallgrass@45", "grass_top@46", "grass_side@46", "leaves_oak@46", "tallgrass@46", "grass_top@47", "grass_side@47", "leaves_oak@47", "tallgrass@47", "grass_top@48", "grass_side@48", "leaves_oak@48", "tallgrass@48", "grass_top@49", "grass_side@49", "leaves_oak@49", "tallgrass@49", "grass_top@50", "grass_side@50", "leaves_oak@50", "tallgrass@50", "grass_top@51", "grass_side@51", "leaves_oak@51", "tallgrass@51", "grass_top@52", "grass_side@52", "leaves_oak@52", "tallgrass@52", "grass_top@53", "grass_side@53", "leaves_oak@53", "tallgrass@53", "water", "snow", "crafting_table_top", "crafting_table_side", "furnace_top", "furnace_front", "furnace_front_lit",
    "leaves_spruce", "leaves_birch", "leaves_jungle", "leaves_acacia", "leaves_big_oak", "stonebrick", "magma", "wheat_0", "wheat_1", "wheat_2", "farmland", "beet_0", "beet_1", "beet_2", "chest", "chest_top",
    "pena_branca", "pena_cinza", "pena_amarela", "pena_marrom", "pena_escura", "pena_laranja", "pena_verde", "carrot_0", "carrot_1", "carrot_2", "potato_0", "potato_1", "potato_2", "nuke_side", "nuke_top", "reeds", "hopper", "piston_side", "piston_top", "piston_bottom", "bomb_0", "bomb_1", "bomb_2", "bomb_3", "bomb_4", "fire", "glowstone", "sea_lantern",
    "flower_blue_orchid", "flower_allium", "flower_houstonia", "flower_tulip_red", "flower_tulip_orange", "flower_tulip_white", "flower_tulip_pink", "flower_oxeye_daisy", "flower_cornflower", "flower_lavender", "leaves_cherry", "terracotta",
    "door_top", "door_bottom", "moon_dust", "moon_shard",
    "planks_cherry", "planks_mangrove", "planks_pale", "log_cherry", "log_mangrove", "log_pale", "log_cherry_top", "log_mangrove_top", "log_pale_top", "leaves_mangrove", "leaves_pale",
    "granite", "polished_granite", "diorite", "polished_diorite", "andesite", "polished_andesite", "sandstone", "mossy_cobblestone", "mossy_stonebrick", "calcite", "telao", "wheat_stalk",
    "asphalt", "asphalt_line_x", "asphalt_line_z", "sidewalk", "street_metal", "street_lamp",
    "concrete_0", "concrete_1", "concrete_2", "concrete_3", "concrete_4", "concrete_5", "concrete_6", "concrete_7", "concrete_8", "concrete_9", "concrete_10", "concrete_11", "concrete_12", "concrete_13", "concrete_14", "concrete_15",
    "glass_0", "glass_1", "glass_2", "glass_3", "glass_4", "glass_5", "glass_6", "glass_7", "glass_8", "glass_9", "glass_10", "glass_11", "glass_12", "glass_13", "glass_14", "glass_15", "glass_16", "lamp_off", "lamp_on", "wool_0", "wool_1", "wool_2", "wool_3", "wool_4", "wool_5", "wool_6", "wool_7", "wool_8", "wool_9", "wool_10", "wool_11", "wool_12", "wool_13", "wool_14", "wool_15", "clay_0", "clay_1", "clay_2", "clay_3", "clay_4", "clay_5", "clay_6", "clay_7", "clay_8", "clay_9", "clay_10", "clay_11", "clay_12", "clay_13", "clay_14", "clay_15",
    "lumi_0", "lumi_1", "lumi_2", "lumi_3", "lumi_4", "lumi_5", "lumi_6", "lumi_7", "lumi_8", "lumi_9", "lumi_10", "lumi_11", "lumi_12", "lumi_13", "lumi_14", "lumi_15", "fridge", "shelf", "pot_plant", "floor_lamp", "tv", "dresser", "painting", "stove", "sink", "computer", "fireplace", "tv_side", "dresser_side", "stove_side", "stove_top", "stove_burner", "fireplace_side", "toilet", "bathtub", "bath_water", "clock", "wardrobe", "sink_steel", "sink_tile", "sink_tap", "fireplace_stone", "clock_wood",
    "sapling_0", "sapling_1", "sapling_2", "sapling_3", "sapling_4",
];
/// As 16 cores do 1.12.2, na ordem do vanilla.
const DYES: [u32; 16] = [0xCFD5D6, 0xE06101, 0xA9309F, 0x2489C7, 0xF1AF15, 0x5EA918, 0xD6658F, 0x36393D, 0x7D7D73, 0x157788, 0x64209C, 0x2D2F8F, 0x603C20, 0x495B24, 0x8E2121, 0x080A0F];
/// Ruas: asfalto granulado, faixa amarela, bloquetes de calçada, metal do poste, luminária e concreto liso colorido.
fn urban(name: &str) -> Option<[u32; 256]> {
    let noise = |x: usize, y: usize| (x * 37 + y * 91 + x * y * 17 + x * x * 5) % 23;
    let gray = |v: u32| 0xFF00_0000 | v * 0x01_0101;
    let asphalt = |x, y| gray(match noise(x, y) { 0 => 92, 1 | 2 => 72, 3..=6 => 46, _ => 56 });
    let each = |f: &dyn Fn(usize, usize) -> u32| Some(std::array::from_fn(|i| f(i % 16, i / 16)));
    if let Some(n) = name.strip_prefix("concrete_") {
        const C: [u32; 16] = DYES;
        let c = C[n.parse::<usize>().ok()?.min(15)];
        return each(&|x, y| { let d = match noise(x, y) { 0 | 1 => 4, 2 => 0, _ => 2 }; let f = |s: u32| (((c >> s) & 255) + d).saturating_sub(2).min(255) << s; 0xFF00_0000 | f(16) | f(8) | f(0) });
    }
    let mix = |c: u32, num: u32, add: u32| { let f = |s: u32| ((((c >> s) & 255) * num / 16) + add).min(255) << s; 0xFF00_0000 | f(16) | f(8) | f(0) };
    // vidro recortado: moldura, brilho na diagonal e, nos coloridos, um pontilhado na cor
    if let Some(n) = name.strip_prefix("glass_") {
        let k = n.parse::<usize>().ok()?.min(16);
        return each(&|x, y| { let edge = x == 0 || x == 15 || y == 0 || y == 15; let shine = (x + y == 7 && x > 1 && x < 6) || (x + y == 10 && x > 2 && x < 8) || (x + y == 22 && x > 9 && x < 13);
            if k == 0 { if edge { 0xFFC8E4EC } else if shine { 0xFFEAF8FC } else { 0 } }
            else { let c = DYES[k - 1]; if edge { mix(c, 16, 16) } else if shine { mix(c, 10, 110) } else if (x + 2 * y) % 4 == 0 { mix(c, 16, 30) } else { 0 } } });
    }
    if let Some(n) = name.strip_prefix("wool_") {
        let c = DYES[n.parse::<usize>().ok()?.min(15)];
        return each(&|x, y| mix(c, [15, 17, 16, 14, 18][noise(x / 2 + y, y) % 5], 8));
    }
    if let Some(n) = name.strip_prefix("clay_") {
        let c = DYES[n.parse::<usize>().ok()?.min(15)];
        return each(&|x, y| { let f = |s: u32| ((((c >> s) & 255) * 5 + ((0x9C5A38u32 >> s) & 255) * 4) / 9 + [10, 5, 0][(noise(x, y) > 2) as usize + (noise(x, y) > 7) as usize]) << s; 0xFF00_0000 | f(16) | f(8) | f(0) });
    }
    if name == "lamp_off" || name == "lamp_on" {
        let on = name == "lamp_on";
        return each(&|x, y| { let frame = x % 15 == 0 || y % 15 == 0 || x == y || x + y == 15; let core = (5..11).contains(&x) && (5..11).contains(&y);
            let c = if frame { 0x5A3A22 } else if core { 0xD9A560 } else if noise(x, y) < 6 { 0x8A5A30 } else { 0xA9713C };
            if on { mix(c, 22, 60) } else { mix(c, 11, 0) } });
    }
    if let Some(n) = name.strip_prefix("lumi_") {
        let c = DYES[n.parse::<usize>().ok()?.min(15)];
        return each(&|x, y| { let d = x.abs_diff(8).max(y.abs_diff(8)); if x % 15 == 0 || y % 15 == 0 { mix(c, 10, 30) } else { mix(c, 16, [150, 120, 90, 70, 50, 35, 20, 10, 10][d.min(8)] + u32::from(noise(x, y) < 3) * 8) } });
    }
    // mudas: caule e uma copinha com o jeito da árvore adulta
    if let Some(n) = name.strip_prefix("sapling_") {
        let k = n.parse::<usize>().ok()?.min(4);
        let leaf = [0x3E8A2E, 0x8DBB4A, 0x2F9E5A, 0xF1C21B, 0x5C7F2A][k];
        return each(&|x, y| { let (dx, dy) = (x as i32 - 8, y as i32);
            let crown = match k { 1 => dy >= 2 && dy <= 11 && dx.abs() <= 5 && (dy < 5 || dx.abs() % 2 == 1), 2 => dy >= 2 && dy <= 7 && (dx.abs() - (dy - 2)).abs() <= 1 && dx.abs() <= 6,
                4 => dy >= 3 && dy <= 6 && dx.abs() <= 6, _ => dx * dx + (dy - 6) * (dy - 6) <= 17 };
            if crown && noise(x, y) > 2 { mix(leaf, if noise(y, x) < 8 { 12 } else { 16 }, 8) }
            else if dy >= 6 && (dx == 0 || k == 4 && dx == -1) { 0xFF6B4A2A } else { 0 } });
    }
    match name {
        "fridge" => each(&|x, y| gray(if y == 6 { 120 } else if x % 15 == 0 || y % 15 == 0 { 190 } else if noise(x, y) < 3 { 226 } else { 234 })),
        "shelf" => each(&|x, y| { if y % 8 >= 6 || x % 15 == 0 { return if noise(x, y) < 6 { 0xFF5A4025 } else { 0xFF6E5030 } }
            if y % 8 == 0 && x % 3 == 0 { return 0xFF2E2014 }
            [0xFF9B2D2D, 0xFF2D5A9B, 0xFF3F7F3A, 0xFFB8912F, 0xFF6B3F86][(x / 2 + y / 8 * 3) % 5] }),
        "pot_plant" => each(&|x, y| if y < 9 { if noise(x, y) < 5 { 0xFF2F6B28 } else if noise(y, x) < 3 { 0xFF6CB04A } else { 0xFF438A34 } } else if y < 11 { 0xFFC8714A } else { 0xFFA9573A }),
        "floor_lamp" => each(&|x, y| if y < 6 { if x % 4 == 0 { 0xFFE6BE6E } else { 0xFFFFE3A0 } } else { gray(if x % 3 == 0 { 90 } else { 60 }) }),
        "tv" => each(&|x, y| if y == 3 || y == 12 || x == 0 || x == 15 { gray(22) } else if x + y == 11 || x + y == 13 { 0xFF6F8FB8 } else { 0xFF1B2A44 }),
        "dresser" => each(&|x, y| if (y == 8 || y == 9) && (7..9).contains(&x) { 0xFFD9B45A } else if y % 6 == 0 || x == 1 || x == 14 { 0xFF4A3219 } else if noise(x, y) < 4 { 0xFF80592F } else { 0xFF8F6636 }),
        "painting" => each(&|x, y| if x == 0 || x == 15 || y == 1 || y == 14 { 0xFF6E4A22 } else if (10..13).contains(&x) && (3..6).contains(&y) { 0xFFFFD94A } else if y > 10 { 0xFF3F8A3A } else if y as i32 > 5 + (x as i32 - 6).abs() { 0xFF6A6F86 } else { 0xFF8EC9F0 }),
        "stove" => each(&|x, y| if y < 2 { gray(30) } else if y == 4 && x % 4 == 2 { gray(50) } else if (7..13).contains(&y) && (4..12).contains(&x) { if y == 7 { gray(90) } else { 0xFF2A2F3A } } else if x == 1 || x == 14 { gray(170) } else { gray(215) }),
        "sink" => each(&|x, y| if y == 5 || y == 15 || x == 0 || x == 15 || x == 7 || x == 8 { 0xFF4A3219 } else if (8..11).contains(&y) && (x == 5 || x == 10) { 0xFFD9B45A } else if noise(x, y) < 4 { 0xFF80592F } else { 0xFF9A7040 }),
        "computer" => each(&|x, y| if y < 7 { if y == 0 || y == 6 || x == 2 || x == 13 { gray(35) } else if y % 2 == 0 && x > 3 && x < 7 + y { 0xFF7FE08A } else { 0xFF14233C } } else if y < 9 { gray(if (x + y) % 2 == 0 { 70 } else { 110 }) } else if noise(x, y) < 4 { 0xFF80592F } else { 0xFF8F6636 }),
        // línguas de fogo (topo de cada coluna: fora e miolo) sobre duas toras
        "fireplace" => each(&|x, y| { let c = (x as usize).clamp(4, 11) - 4;
            let (out, mid) = ([11, 8, 10, 6, 9, 7, 9, 11][c], [13, 10, 12, 9, 11, 10, 12, 13][c]);
            if y >= 12 { if y == 13 || x == 7 { 0xFF2B180C } else { 0xFF6A3E1C } }
            else if y >= mid { 0xFFFFD640 } else if y >= out { 0xFFF0701C } else if noise(x, y) < 3 { 0xFF2A1E1A } else { 0xFF17100E } }),
        "tv_side" => each(&|x, y| gray(if noise(x, y) < 3 { 44 } else if y == 0 { 52 } else { 36 })),
        "dresser_side" => each(&|x, y| if noise(x, y) < 4 || x % 8 == 0 { 0xFF80592F } else if y == 0 { 0xFF9C7240 } else { 0xFF8F6636 }),
        "stove_side" => each(&|x, y| gray(if y == 2 || x == 0 || x == 15 { 180 } else if y == 15 { 150 } else { 212 })),
        "stove_top" => each(&|x, y| gray(if noise(x, y) < 3 { 196 } else if x == 0 { 180 } else { 208 })),
        "stove_burner" => each(&|x, y| gray(if (x + y) % 3 == 0 { 70 } else if x % 4 == 0 { 50 } else { 32 })),
        "fireplace_side" => each(&|x, y| if y % 4 == 3 || (x + if y / 4 % 2 == 0 { 0 } else { 4 }) % 8 == 0 { 0xFFB9ADA0 } else if noise(x, y) < 3 { 0xFF86402E } else { 0xFF9A4A35 }),
        "toilet" | "bathtub" => each(&|x, y| gray(if noise(x, y) < 3 { 228 } else if y == 15 { 205 } else { 240 })),
        "bath_water" => each(&|x, y| if (x + y * 2) % 7 == 0 { 0xFFB5E4F5 } else if noise(x, y) < 4 { 0xFF4A9CC8 } else { 0xFF5FB4DA }),
        // mostrador em cima, vidro com o pêndulo no meio
        "clock" => each(&|x, y| { let (dx, dy) = (x as i32 * 2 - 15, y as i32 * 2 - 7); let r = dx * dx + dy * dy;
            if y < 7 { if r <= 30 { if x == 7 && (2..4).contains(&y) || y == 3 && (8..10).contains(&x) { 0xFF1A1A1A } else { 0xFFF6EED6 } } else if r <= 50 { 0xFFE6BC45 } else { 0xFF6E4624 } }
            else if (8..13).contains(&y) && (6..10).contains(&x) { if y >= 11 { 0xFFE6BC45 } else if x == 7 { 0xFFB8912F } else { 0xFF24170C } } else { 0xFF6E4624 } }),
        "wardrobe" => each(&|x, y| if (7..9).contains(&y) && (x == 6 || x == 9) { 0xFFD9B45A } else if x == 7 || x == 8 || x == 1 || x == 14 || y == 0 || y == 14 { 0xFF4A3219 } else if noise(x, y) < 4 { 0xFF80592F } else { 0xFF8F6636 }),
        "sink_steel" => each(&|x, y| gray(if noise(x, y) < 3 { 160 } else if (x + y) % 11 == 0 { 215 } else { 185 })),
        "sink_tile" => each(&|x, y| if x % 4 == 0 || y % 4 == 0 { 0xFF9FB0B8 } else if noise(x, y) < 3 { 0xFFD8E8EE } else { 0xFFEAF5F8 }),
        "sink_tap" => each(&|x, y| gray(if x == 7 { 235 } else if y % 2 == 0 { 120 } else { 150 })),
        "fireplace_stone" => each(&|x, y| gray(if x % 8 == 0 || y % 8 == 0 { 70 } else if noise(x, y) < 5 { 110 } else { 128 })),
        "clock_wood" => each(&|x, y| if noise(x, y) < 3 { 0xFF4E2F17 } else if y % 5 == 0 { 0xFF6B4322 } else { 0xFF5C3A1D }),
        "asphalt" => each(&asphalt),
        "asphalt_line_x" | "asphalt_line_z" => each(&|x, y| { let (along, across) = if name.ends_with('x') { (x, y) } else { (y, x) };
            if (7..9).contains(&across) && (2..14).contains(&along) { if noise(x, y) == 0 { 0xFFC99A1E } else { 0xFFEDBB2A } } else { asphalt(x, y) } }),
        // bloquetes 8x4 com juntas desencontradas
        "sidewalk" => each(&|x, y| { let (row, xx) = (y / 4, (x + if y / 4 % 2 == 0 { 0 } else { 4 }) % 16);
            if y % 4 == 3 || xx % 8 == 7 { return gray(92) }
            let v = [168, 156, 176, 148][(row * 3 + xx / 8) % 4];
            gray(if y % 4 == 0 { v + 14 } else if noise(x, y) < 3 { v - 10 } else { v }) }),
        "street_metal" => each(&|x, y| gray(if y % 8 == 0 { 80 } else if x % 4 == 1 { 66 } else { 48 })),
        // linhas 0-3: chapéu; 4-9: vidro aceso; 10-15: haste
        "street_lamp" => each(&|x, y| if !(4..10).contains(&y) { gray(if x % 4 == 1 { 66 } else { 48 }) } else if x % 15 == 0 || (7..9).contains(&x) || y == 4 || y == 9 { gray(52) } else if x == 2 || x == 13 { 0xFFFFFBE0 } else { 0xFFFFDF86 }),
        _ => None,
    }
}
/// Porta de carvalho: moldura, janela com grade em cima, duas almofadas em relevo embaixo, dobradiças e puxador.
fn door(top: bool) -> art::Tex {
    let mut t = art::planks();
    for (i, c) in t.iter_mut().enumerate() {
        let (x, y) = (i % 16, i / 16);
        // madeira da porta: veios em pé
        let grain = (x * 7 + y / 3 + x * y / 29) % 5;
        *c = [0xFF9C7440, 0xFFA87E47, 0xFF946C3A, 0xFFA2793F, 0xFF8C6636][grain];
        let edge = x == 0 || x == 15 || top && y == 0 || !top && y == 15;
        if edge { *c = 0xFF45301A } else if x == 1 || top && y == 1 { *c = 0xFFC29A5E } else if x == 14 || !top && y == 14 { *c = 0xFF6B4A27 }
        if top {
            // janela 2x2 com vidro
            if (3..13).contains(&x) && (3..13).contains(&y) {
                *c = if x == 3 || y == 3 { 0xFF4A331C } else if x == 12 || y == 12 { 0xFFC8A064 } else if x == 7 || x == 8 || y == 7 || y == 8 { 0xFF7A552C }
                    else if (x + y) % 9 < 2 { 0xFFD8F0F8 } else { 0xFF7FB4CC };
            }
        } else {
            for (y0, y1) in [(2, 7), (9, 13)] {
                if (3..13).contains(&x) && (y0..y1).contains(&y) {
                    if x == 3 || y == y0 { *c = 0xFF5C3F21 } else if x == 12 || y == y1 - 1 { *c = 0xFFC49C60 } else if x == 4 || y == y0 + 1 { *c = 0xFFB48A4E }
                }
            }
        }
        // dobradiças de ferro
        if (1..4).contains(&x) && (if top { y == 4 || y == 5 } else { y == 11 || y == 12 }) { *c = if y % 2 == 0 { 0xFF6E6E74 } else { 0xFF3A3A40 } }
        // puxador
        if !top && (11..13).contains(&x) && y < 2 { *c = if x == 11 && y == 0 { 0xFFFFE9A0 } else { 0xFFC89A28 } }
    }
    t
}
/// Pedras novas: grãos, polidas com borda, arenito em camadas e musgo sobre pedregulho/tijolo.
fn rock(name: &str) -> Option<[u32; 256]> {
    let grain = |c: [u32; 3]| -> [u32; 256] { std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); c[match (x * 7 + y * 13 + x * y * 5) % 11 { 0 | 1 => 1, 2 => 2, _ => 0 }] | 0xFF00_0000 }) };
    let flat = |mut t: [u32; 256]| { for (i, c) in t.iter_mut().enumerate() { let (x, y) = (i % 16, i / 16); if x == 0 || y == 0 { *c = shade(*c, 1.15) | 0xFF00_0000 } else if x == 15 || y == 15 { *c = shade(*c, 0.7) | 0xFF00_0000 } } t };
    const G: [u32; 3] = [0x9A6B57, 0x7A4F40, 0xB98D7A];
    const D: [u32; 3] = [0xC4C4C4, 0x8E8E90, 0xEDEDED];
    const N: [u32; 3] = [0x86878A, 0x6C6D70, 0x9C9C9C];
    let moss = |mut t: [u32; 256]| { for (i, c) in t.iter_mut().enumerate() { let (x, y) = (i % 16, i / 16); if ((x / 2) * 5 + (y / 2) * 3 + x / 5) % 7 < 2 { *c = if (x + y) % 3 == 0 { 0xFF4E6E2C } else { 0xFF64863A } } } t };
    Some(match name {
        "granite" => grain(G), "polished_granite" => flat(grain(G)),
        "diorite" => grain(D), "polished_diorite" => flat(grain(D)),
        "andesite" => grain(N), "polished_andesite" => flat(grain(N)),
        "calcite" => grain([0xDFE0DA, 0xC9CAC4, 0xF0F0EA]),
        "sandstone" => std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if y == 3 || y == 12 { 0xFFC2AE74 } else if (x * 5 + y * 3) % 13 == 0 { 0xFFCDB97E } else { 0xFFDBCB95 } }),
        "mossy_cobblestone" => moss(base("cobblestone")?),
        "mossy_stonebrick" => moss(base("stonebrick")?),
        _ => return None,
    })
}
/// Textura do topo de um tronco.
pub fn top_of(log: &str) -> &'static str { if log == "nuke_side" { return "nuke_top" } if log == "crafting_table_side" { return "crafting_table_top" } if log.starts_with("furnace_front") { return "furnace_top" } NAMES.iter().position(|&n| n.strip_suffix("_top") == Some(log)).map_or("log_oak_top", |i| NAMES[i]) }

/// Madeiras: as texturas do carvalho repintadas (cor média alvo da casca e da tábua).
fn wood(name: &str) -> Option<[u32; 256]> {
    const W: [(&str, u32, u32); 8] = [("cherry", 0xE3A9A0, 0x3B2230), ("mangrove", 0x773A31, 0x544326), ("pale", 0xE3DDD8, 0x6A6360), ("spruce", 0x6B4F30, 0x3A2817), ("birch", 0xC3B077, 0xD9D9D3), ("jungle", 0xA87654, 0x564519), ("acacia", 0xAD5D32, 0x69625A), ("big_oak", 0x432B14, 0x33261A)];
    let (kind, rest) = name.strip_prefix("planks_").map(|r| (0, r)).or_else(|| name.strip_prefix("log_").map(|r| (1, r)))?;
    let (kind, rest) = match rest.strip_suffix("_top") { Some(r) => (2, r), None => (kind, rest) };
    let &(_, plank, bark) = W.iter().find(|w| w.0 == rest)?;
    let mut t = match kind { 0 => art::planks(), 1 => art::log_side(), _ => art::log_top() };
    let lum = |c: u32| ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) / 10;
    let mean = t.iter().map(|&c| lum(c)).sum::<u32>() / 256;
    for (i, c) in t.iter_mut().enumerate() {
        let (x, y) = (i % 16, i / 16);
        // no topo, o anel de fora é casca e o miolo tem a cor da tábua
        let col = match kind { 0 => plank, 1 => bark, _ => if x == 0 || y == 0 || x == 15 || y == 15 { bark } else { plank } };
        let k = lum(*c) * 100 / mean.max(1);
        let f = |s: u32| ((col >> s & 255) * k / 100).min(255) << s;
        *c = 0xFF00_0000 | f(16) | f(8) | f(0);
        if kind == 1 && rest == "birch" && (x * 7 + y * 13) % 31 < 4 && y % 3 != 0 { *c = 0xFF2E2E2A }   // riscos escuros da bétula
    }
    Some(t)
}
/// Cor média de grama/folha por bioma, na ordem de `Biome` sem a planície (0 = floresta ... 8 = floresta escura).
const TINTS: [u32; 9] = [0x5B8645, 0x82A28C, 0x728F68, 0x7B9454, 0x5C7F63, 0x646D40, 0x99934F, 0x52863A, 0x486337];
/// Cor do tom `t`: 0 planície, 1..=9 `TINTS`, 10..55 = meio a meio de cada par (transição entre biomas).
fn color(t: usize) -> u32 {
    let base = |t: usize| if t == 0 { 0x6D8F47 } else { TINTS[t - 1] };
    if t < 10 { return base(t) }
    let (a, b) = (0..10).flat_map(|a| (a + 1..10).map(move |b| (a, b))).nth(t - 10).unwrap_or((0, 0));
    ((base(a) & 0xFEFEFE) >> 1) + ((base(b) & 0xFEFEFE) >> 1)
}
/// Tom intermediário entre os tons `a` e `b` (0..10).
pub fn blend(a: usize, b: usize) -> usize { let (a, b) = (a.min(b), a.max(b)); if a == b { a } else { 10 + a * (19 - a) / 2 + b - a - 1 } }
/// Nome da textura no tom `t` (0 = original).
pub fn tinted(name: &str, t: usize) -> &str {
    let k = ["grass_top", "grass_side", "leaves_oak", "tallgrass"].iter().position(|&n| n == name);
    match k { Some(k) if t > 0 => NAMES.get(36 + (t - 1) * 4 + k).copied().unwrap_or(name), _ => name }
}
/// Repinta os pixels verdes mantendo o relevo (na lateral da grama a terra fica).
fn tint(mut t: [u32; 256], col: u32, only_green: bool) -> [u32; 256] {
    let lum = |c: u32| ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) / 10;
    let green = |c: u32| c >> 24 != 0 && (!only_green || (c >> 8 & 255) > (c >> 16 & 255));
    let (sum, n) = t.iter().filter(|&&c| green(c)).fold((0, 0), |a, &c| (a.0 + lum(c), a.1 + 1));
    let mean = (sum / n.max(1)).max(1);
    for c in t.iter_mut().filter(|c| green(**c)) { let k = (lum(*c) * 100 / mean * 7 + 300) / 10; let f = |s: u32| ((col >> s & 255) * k / 100).min(255) << s; *c = *c & 0xFF00_0000 | f(16) | f(8) | f(0) }
    t
}
/// Brilho por nível de face: 0 topo, 1 leste/oeste, 2 norte/sul, 3 base.
pub const LEVELS: [f32; 4] = [1.0, 0.8, 0.65, 0.5];
/// Pixels por (textura, nível): 256+64+16+4+1, e onde começa cada mip dentro dele.
pub const STRIDE: usize = 341;
pub const MIP: [usize; 5] = [0, 256, 320, 336, 340];

#[path = "art.rs"]
mod art;
use art::shade;

/// Penas das galinhas: fileiras de penas 4×4 desencontradas, ponta arredondada escura embaixo e haste clara.
fn feathers(col: u32) -> [u32; 256] {
    std::array::from_fn(|i| {
        let (x, y) = (i % 16, i / 16);
        let row = y / 4;
        let x = (x + (row % 2) * 2) % 16;
        let k = match (x % 4, y % 4) { (0, 3) | (3, 3) => 80, (_, 3) => 86, (0, 2) | (3, 2) => 90, (1, 0..=1) => 106, _ => 100 };
        let k = k - ((x / 4 * 5 + row * 3) % 3) as u32 * 3;   // cada pena com um tom
        let f = |s: u32| ((col >> s & 255) * k / 100).min(255) << s;
        0xFF00_0000 | f(16) | f(8) | f(0)
    })
}
/// Textura base (mip 0) por nome: 256 pixels 0xAARRGGBB.
pub fn base(name: &str) -> Option<[u32; 256]> {
    if let Some(c) = name.strip_prefix("pena_") {
        return Some(feathers(match c { "branca" => 0xF4F4F4, "cinza" => 0xD4D4D4, "amarela" => 0xF8DA52, "marrom" => 0x843820, "escura" => 0x2C2622, "laranja" => 0xE08A28, "verde" => 0x1B4434, _ => return None }));
    }
    // água: azul com ondas claras; neve: branco levemente azulado
    // bancada: tábuas com grade em cima; ferramentas nas laterais
    if name == "crafting_table_top" || name == "crafting_table_side" {
        let (mut t, top) = (art::planks(), name == "crafting_table_top");
        for (i, c) in t.iter_mut().enumerate() {
            let (x, y) = (i % 16, i / 16);
            if x == 0 || x == 15 || y == 0 || y == 15 { *c = 0xFF4A3119 }
            else if top { if x % 5 == 0 || y % 5 == 0 { *c = 0xFF5C3D20 } }
            else if y < 4 { *c = if y == 3 { 0xFF5C3D20 } else { 0xFFB8945F } }
            else if (x == 4 && (6..13).contains(&y)) || ((2..7).contains(&x) && y == 6) { *c = 0xFF8F8F8F }
            else if (x == 11 && (6..13).contains(&y)) || ((10..14).contains(&x) && y < 9 && y > 5) { *c = 0xFF303030 }
        }
        return Some(t);
    }
    // fornalha: pedra com moldura; na frente a boca, com fogo quando acesa
    if name.starts_with("furnace_") {
        let mut t = art::cobble();
        for (i, c) in t.iter_mut().enumerate() {
            let (x, y) = (i % 16, i / 16);
            if x == 0 || x == 15 || y == 0 || y == 15 { *c = 0xFF4A4A4A }
            else if name == "furnace_top" { continue }
            else if (3..13).contains(&x) && (8..14).contains(&y) {
                *c = if name == "furnace_front_lit" && y + (x * 5) % 3 >= 11 { if (x + y) % 2 == 0 { 0xFFFFC43A } else { 0xFFF26A1B } } else { 0xFF161616 }
            } else if (3..13).contains(&x) && (3..5).contains(&y) { *c = 0xFF2A2A2A }
        }
        return Some(t);
    }
    if name == "water" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (x + 3 * (y / 4)) % 9 < 3 && y % 4 == 1 { 0xFF5A93E6 } else if (x * 7 + y * 13) % 11 == 0 { 0xFF2F63BE } else { 0xFF3A72CF } })) }
    if name == "fire" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); let top = [6, 3, 8, 5, 1, 7, 4, 9][(x * 3 + x / 5) % 8]; if y < top || y < top + 3 && (x + y) % 3 == 0 { 0 } else if y > 11 && x % 5 != 0 { 0xFFFFE14A } else if y > 7 { 0xFFFF9A1E } else { 0xFFE0481A } })) }
    // telão desligado: moldura grafite e tela escura com reflexo
    if name == "telao" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x == 0 || x == 15 || y == 0 || y == 15 { 0xFF3A3A42 } else if x + y == 8 || x + y == 10 { 0xFF23232C } else { 0xFF0C0C10 } })) }
    if name == "glowstone" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (x * 5 + y * 3) % 7 < 2 { 0xFFFFF0A8 } else if (x + y * 7) % 5 == 0 { 0xFF9A6A2E } else { 0xFFE0AE52 } })) }
    if name == "sea_lantern" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x % 15 == 0 || y % 15 == 0 { 0xFF6E9E98 } else if (x + y) % 4 == 0 { 0xFFFFFFFF } else { 0xFFCDEDE6 } })) }
    if name == "magma" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (x * 3 + y * 5) % 11 < 2 || (x + y * 7) % 13 == 0 { 0xFFFF8A1E } else if (x * 7 + y) % 5 == 0 { 0xFF6A2410 } else { 0xFF3A160C } })) }
    if name == "farmland" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if x % 4 == 3 { 0xFF3B2616 } else if (x * 5 + y * 7) % 11 == 0 { 0xFF7A5436 } else { 0xFF5C3D26 } })) }
    if name == "snow" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (x * 5 + y * 11) % 13 == 0 { 0xFFDCE8F4 } else if (x * 3 + y * 7) % 5 == 0 { 0xFFF2F7FC } else { 0xFFFAFCFF } })) }
    if let Some((n, i)) = name.split_once('@') { let mut c = color(i.parse::<usize>().ok()? + 1);
        if n == "leaves_oak" { c = (c >> 1 & 0x7F7F7F) + (c >> 3 & 0x1F1F1F) + (c >> 4 & 0x0F0F0F) }   // ~69%
        return Some(tint(base(n)?, c, n == "grass_side")) }
    if let Some(t) = urban(name) { return Some(t) }
    if let Some(t) = wood(name) { return Some(t) }
    if let Some(t) = rock(name) { return Some(t) }
    if let Some(t) = art::new_flower(name) { return Some(t) }
    if name == "moon_dust" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); match (x * 11 + y * 7 + x * y * 3) % 13 { 0 => 0xFFB4B6C4, 1 | 2 | 3 => 0xFF6E707C, _ => 0xFF85878F } })) }
    if name == "moon_shard" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); if (x + y * 2) % 9 == 0 { 0xFFFFFFFF } else if (x * 3 + 16 - y) % 11 < 3 { 0xFF8FA8E8 } else if (x + y) % 5 == 0 { 0xFFE6ECFF } else { 0xFFB9C8F4 } })) }
    if name == "terracotta" { return Some(std::array::from_fn(|i| { let (x, y) = (i % 16, i / 16); match (x * 7 + y * 13 + x * y) % 11 { 0 => 0xFF8A4E31, 1 | 2 => 0xFFA9633D, _ => 0xFF9C5A38 } })) }
    if name == "leaves_cherry" { let mut t = base("leaves_oak")?; for (i, c) in t.iter_mut().enumerate().filter(|c| *c.1 >> 24 != 0) {
        let g = *c >> 8 & 255; *c = 0xFF00_0000 | if (i * 37 + i / 16 * 11) % 29 < 3 { 0x00FFF0F5 } else if g > 110 { 0x00F6B4CF } else if g > 75 { 0x00E58FB4 } else { 0x00B96A8E } } return Some(t) }
    if let Some(&(_, c)) = [("leaves_spruce", 0x2E5434), ("leaves_birch", 0x5C7A3A), ("leaves_jungle", 0x2E8A1C), ("leaves_acacia", 0x76801F), ("leaves_big_oak", 0x25501A), ("leaves_mangrove", 0x3F6B22), ("leaves_pale", 0x8A938A)].iter().find(|l| l.0 == name) {
        return Some(tint(base("leaves_oak")?, c, false))
    }
    if name == "door_top" || name == "door_bottom" { return Some(door(name == "door_top")) }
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
        "stonebrick" => art::stone_brick,
        "coal_ore" => art::coal_ore,
        "iron_ore" => art::iron_ore,
        "gold_ore" => art::gold_ore,
        "diamond_ore" => art::diamond_ore,
        "tallgrass" => art::tall_grass,
        "wheat_0" => art::wheat_0,
        "wheat_1" => art::wheat_1,
        "wheat_2" => art::wheat_2,
        "wheat_stalk" => art::wheat_stalk,
        "carrot_0" => art::carrot_0,
        "carrot_1" => art::carrot_1,
        "carrot_2" => art::carrot_2,
        "potato_0" => art::potato_0,
        "potato_1" => art::potato_1,
        "potato_2" => art::potato_2,
        "beet_0" => art::beet_0,
        "beet_1" => art::beet_1,
        "beet_2" => art::beet_2,
        "chest" => art::chest,
        "chest_top" => art::chest_top,
        "flower_dandelion" => art::dandelion,
        "flower_rose" => art::poppy,
        "torch" => art::torch,
        "nuke_side" => art::nuke_side,
        "nuke_top" => art::nuke_top,
        "bomb_0" => art::bomb::<0>,
        "bomb_1" => art::bomb::<1>,
        "bomb_2" => art::bomb::<2>,
        "bomb_3" => art::bomb::<3>,
        "bomb_4" => art::bomb::<4>,
        "reeds" => art::reeds,
        "hopper" => art::hopper,
        "piston_side" => art::piston_side,
        "piston_top" => art::piston_top,
        "piston_bottom" => art::piston_bottom,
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
        for n in NAMES { let b = base(n).unwrap(); let from = o.len(); for k in LEVELS {
            let mut m: Vec<u32> = b.iter().map(|&c| if c >> 24 == 0 { shade(c, k) & 0x00FF_FFFF } else { shade(c, k) }).collect(); // vão continua com alfa 0
            let mut s: usize = 16;
            while s >= 1 {
                o.extend(&m);
                if s == 1 { break }
                m = (0..s / 2).flat_map(|y| (0..s / 2).map(move |x| (x, y))).map(|(x, y)| { let i = |dx: usize, dy: usize| m[(y * 2 + dy) * s + x * 2 + dx]; avg([i(0, 0), i(1, 0), i(0, 1), i(1, 1)]) }).collect();
                s /= 2;
                if NAMES[PLANTS..PLANTS + 4].contains(&n) || n == "reeds" || n.starts_with("flower_") || n.starts_with("tallgrass@") { keep_holes(&mut m, &o[o.len() - 4 * s * s..], s) }
            }
        }
            if n == "water" { for c in &mut o[from..] { *c = *c & 0x00FF_FFFF | 0xB000_0000 } }
        }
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
