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
pub const LOG_X: u16 = 19;
pub const LOG_Z: u16 = 20;
pub const TORCH: u16 = 21;
/// (id da tocha de parede, normal da face onde está presa). O apoio fica em `pos - normal`.
pub const WALL_TORCHES: [(u16, [i32; 3]); 4] = [(22, [1, 0, 0]), (23, [-1, 0, 0]), (24, [0, 0, 1]), (25, [0, 0, -1])];
pub fn is_torch(id: u16) -> bool { (TORCH..=25).contains(&id) }
pub fn is_log(id: u16) -> bool { id == LOG || id == LOG_X || id == LOG_Z }
/// Itens (não são blocos): ferramentas, id = ITEM0 + material*5 + tipo.
pub const ITEM0: u16 = 100;
pub const MATERIALS: [(&str, &str, f32); 5] = [("wooden", "Wooden", 2.0), ("stone", "Stone", 4.0), ("iron", "Iron", 6.0), ("golden", "Golden", 12.0), ("diamond", "Diamond", 8.0)];
pub const TOOLS: [(&str, &str); 5] = [("sword", "Sword"), ("pickaxe", "Pickaxe"), ("axe", "Axe"), ("shovel", "Shovel"), ("hoe", "Hoe")];
pub fn is_item(id: u16) -> bool { (ITEM0..ITEM0 + 25).contains(&id) }
/// Multiplicador de quebra da ferramenta `held` no bloco `id` (1.0 = como a mão).
pub fn mine_speed(held: u16, id: u16) -> f32 {
    if !is_item(held) { return 1.0 }
    let (m, t) = (((held - ITEM0) / 5) as usize, (held - ITEM0) % 5);
    let fits = match t {
        0 => id == LEAVES,
        1 => matches!(id, STONE | COBBLE | BRICK | COAL_ORE..=DIAMOND_ORE),
        2 => is_log(id) || id == PLANKS,
        3 => matches!(id, GRASS | DIRT | SAND | GRAVEL),
        _ => id == LEAVES,
    };
    if !fits { 1.0 } else if t == 0 { 1.5 } else { MATERIALS[m].2 }
}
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
        ("tall_grass", false, 0.0, "tallgrass"), ("dandelion", false, 0.0, "flower_dandelion"), ("poppy", false, 0.0, "flower_rose"), ("log_x", true, 2.0, "log_oak"), ("log_z", true, 2.0, "log_oak"),
        ("torch", false, 0.0, "torch"), ("torch_east", false, 0.0, "torch"), ("torch_west", false, 0.0, "torch"), ("torch_south", false, 0.0, "torch"), ("torch_north", false, 0.0, "torch")] {
        r.register(n, Block { opaque: o, light: if t == "torch" { 14 } else { 0 }, hardness: h, tex: t });
    }
    r
}
