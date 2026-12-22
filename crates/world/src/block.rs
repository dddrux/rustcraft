use rc_core::Registry;

/// Propriedades de um bloco. Dados puros: mods adicionam blocos só preenchendo isto.
/// `hardness < 0` = inquebrável. `tex` = nome em assets/minecraft/textures/blocks/<tex>.png
#[derive(Clone, Debug)]
pub struct Block { pub opaque: bool, pub light: u8, pub hardness: f32, pub tex: &'static str }

pub type Blocks = Registry<Block>;
pub const AIR: u16 = 0;
pub const STONE: u16 = 1;
pub const GRASS: u16 = 2;
pub const DIRT: u16 = 3;
pub const COBBLE: u16 = 4;
pub const PLANKS: u16 = 5;
pub const BEDROCK: u16 = 6;
pub const SAND: u16 = 7;
pub const GRAVEL: u16 = 8;
pub const LOG: u16 = 9;
pub const LEAVES: u16 = 10;
pub const BRICK: u16 = 11;
pub const COAL_ORE: u16 = 12;
pub const IRON_ORE: u16 = 13;
pub const GOLD_ORE: u16 = 14;
pub const DIAMOND_ORE: u16 = 15;
pub const TALL_GRASS: u16 = 16;
pub const DANDELION: u16 = 17;
pub const POPPY: u16 = 18;
/// Plantas: desenhadas em X, sem colisão, precisam de grama/terra embaixo.
pub fn is_plant(id: u16) -> bool { (TALL_GRASS..=POPPY).contains(&id) }

/// Blocos vanilla básicos (ordem = constantes acima). Expandir por patch.
pub fn vanilla() -> Blocks {
    let mut r = Blocks::default();
    for (n, o, h, t) in [("air", false, 0.0, ""), ("stone", true, 1.5, "stone"), ("grass", true, 0.6, "grass_top"),
        ("dirt", true, 0.5, "dirt"), ("cobblestone", true, 2.0, "cobblestone"), ("planks", true, 2.0, "planks_oak"),
        ("bedrock", true, -1.0, "bedrock"),
        ("sand", true, 0.5, "sand"), ("gravel", true, 0.6, "gravel"), ("log", true, 2.0, "log_oak"), ("leaves", true, 0.2, "leaves_oak"),
        ("brick", true, 2.0, "brick"), ("coal_ore", true, 3.0, "coal_ore"),
        ("iron_ore", true, 3.0, "iron_ore"), ("gold_ore", true, 3.0, "gold_ore"), ("diamond_ore", true, 3.0, "diamond_ore"),
        ("tall_grass", false, 0.0, "tallgrass"), ("dandelion", false, 0.0, "flower_dandelion"), ("poppy", false, 0.0, "flower_rose")] {
        r.register(n, Block { opaque: o, light: 0, hardness: h, tex: t });
    }
    r
}
