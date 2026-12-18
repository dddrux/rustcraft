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

/// Blocos vanilla básicos (ordem = constantes acima). Expandir por patch.
pub fn vanilla() -> Blocks {
    let mut r = Blocks::default();
    for (n, o, h, t) in [("air", false, 0.0, ""), ("stone", true, 1.5, "stone"), ("grass", true, 0.6, "grass_top"),
        ("dirt", true, 0.5, "dirt"), ("cobblestone", true, 2.0, "cobblestone"), ("planks", true, 2.0, "planks_oak"),
        ("bedrock", true, -1.0, "bedrock")] {
        r.register(n, Block { opaque: o, light: 0, hardness: h, tex: t });
    }
    r
}
