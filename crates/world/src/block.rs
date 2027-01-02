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
/// Variações novas (no fim p/ não mudar ids salvos). Alinhadas: tronco %4, laje %2 e escada %8 iguais às antigas.
pub const WOOD1: u16 = MOON_SHARD + 1;
pub const LEAF1: u16 = WOOD1 + 12;
pub const ROCK0: u16 = LEAF1 + 2;
pub const SLAB1: u16 = ROCK0 + 8;
pub const MOSSY_BRICK: u16 = SLAB1 + 26;
pub const CALCITE: u16 = MOSSY_BRICK + 1;
pub const STAIR1: u16 = CALCITE + 1;
pub const NEW_END: u16 = STAIR1 + 13 * 8;
/// Bloco do telão (no fim p/ não mudar ids salvos).
pub const TELAO: u16 = NEW_END;
/// Metade de cima do trigo alto (Campos de Trigo); a base é o `CROP_RIPE` comum.
pub const WHEAT_TOP: u16 = TELAO + 1;
/// Blocos urbanos (no fim p/ não mudar ids salvos): asfalto, faixa (eixo x/z), calçada, poste, luminária, banco (4 lados) e 16 concretos.
pub const ASPHALT: u16 = WHEAT_TOP + 1;
pub const LINE_X: u16 = ASPHALT + 1;
pub const LINE_Z: u16 = ASPHALT + 2;
pub const SIDEWALK: u16 = ASPHALT + 3;
pub const STREET_POST: u16 = ASPHALT + 4;
pub const STREET_LAMP: u16 = ASPHALT + 5;
/// Lado do encosto: 0:+x 1:-x 2:+z 3:-z (como a cadeira).
pub const BENCH0: u16 = ASPHALT + 6;
pub const CONCRETE0: u16 = BENCH0 + 4;
pub const URBAN_END: u16 = CONCRETE0 + 16;
/// Vidro (0 = incolor, 1..=16 cores), painéis (idem), lâmpada apagada/acesa, lã e terracota coloridas.
pub const GLASS0: u16 = URBAN_END;
pub const PANE0: u16 = GLASS0 + 17;
pub const LAMP_OFF: u16 = PANE0 + 17;
pub const LAMP_ON: u16 = LAMP_OFF + 1;
pub const WOOL0: u16 = LAMP_ON + 1;
pub const CLAY0: u16 = WOOL0 + 16;
pub const DECO_END: u16 = CLAY0 + 16;
/// Blocos de luz colorida (16) e móveis novos: mesa de centro, banqueta, geladeira (4 lados) e estante (4 lados).
pub const LUMI0: u16 = DECO_END;
pub const COFFEE: u16 = LUMI0 + 16;
pub const STOOL: u16 = COFFEE + 1;
pub const FRIDGE0: u16 = STOOL + 1;
pub const SHELF0: u16 = FRIDGE0 + 4;
pub const EXTRA_END: u16 = SHELF0 + 4;
/// Mudas (carvalho, salgueiro, palmeira, ipê, baobá), na mesma ordem de `worldedit::TREES`.
pub const SAPLING0: u16 = EXTRA_END;
pub const SAP_END: u16 = SAPLING0 + 5;
/// Decoração (no fim p/ não mudar ids salvos): vaso, abajur, TV, cômoda e quadro (4 lados) e tapetes (16 cores).
pub const POT: u16 = SAP_END;
pub const FLOOR_LAMP: u16 = POT + 1;
pub const TV0: u16 = FLOOR_LAMP + 1;
pub const DRESSER0: u16 = TV0 + 4;
pub const PAINTING0: u16 = DRESSER0 + 4;
pub const RUG0: u16 = PAINTING0 + 4;
/// Segunda leva (4 lados): fogão, pia, mesa com computador e lareira.
pub const STOVE0: u16 = RUG0 + 16;
pub const SINK0: u16 = STOVE0 + 4;
pub const PC0: u16 = SINK0 + 4;
pub const FIREPLACE0: u16 = PC0 + 4;
/// Terceira leva (4 lados): vaso sanitário, banheira, relógio de pé e guarda-roupa.
pub const TOILET0: u16 = FIREPLACE0 + 4;
pub const BATH0: u16 = TOILET0 + 4;
pub const CLOCK0: u16 = BATH0 + 4;
pub const WARDROBE0: u16 = CLOCK0 + 4;
pub const DECOR_END: u16 = WARDROBE0 + 4;
pub fn is_decor(id: u16) -> bool { (POT..DECOR_END).contains(&id) }
pub fn is_sapling(id: u16) -> bool { (SAPLING0..SAP_END).contains(&id) }
pub fn is_lumi(id: u16) -> bool { (LUMI0..COFFEE).contains(&id) }
pub fn is_mobilia(id: u16) -> bool { (COFFEE..EXTRA_END).contains(&id) || is_decor(id) }
/// Caixas dos móveis; as costas em +z, giradas pelo lado como no banco.
fn mobilia_boxes(id: u16) -> ([[f32; 6]; 6], usize) {
    let (side, parts): (u16, &[[u8; 6]]) = if id == POT {
        (2, &[[5, 0, 5, 11, 6, 11], [4, 5, 4, 12, 7, 12], [7, 7, 7, 9, 10, 9], [4, 9, 5, 12, 13, 11], [5, 10, 4, 11, 16, 12]])
    } else if id == FLOOR_LAMP {
        (2, &[[5, 0, 5, 11, 1, 11], [7, 1, 7, 9, 10, 9], [4, 10, 4, 12, 16, 12]])
    } else if id >= WARDROBE0 {
        (id - WARDROBE0, &[[1, 1, 4, 15, 16, 16], [1, 0, 4, 3, 1, 6], [13, 0, 4, 15, 1, 6], [1, 0, 14, 3, 1, 16], [13, 0, 14, 15, 1, 16]])
    } else if id >= CLOCK0 {
        (id - CLOCK0, &[[3, 0, 8, 13, 3, 16], [5, 3, 10, 11, 9, 16], [3, 9, 8, 13, 15, 16], [2, 15, 7, 14, 16, 16]])
    } else if id >= BATH0 {
        (id - BATH0, &[[0, 2, 2, 16, 4, 16], [0, 4, 2, 16, 9, 4], [0, 4, 14, 16, 9, 16], [0, 4, 4, 2, 9, 14], [14, 4, 4, 16, 9, 14], [2, 4, 4, 14, 7, 14]])
    } else if id >= TOILET0 {
        (id - TOILET0, &[[5, 0, 6, 11, 5, 13], [3, 5, 3, 13, 8, 13], [3, 6, 12, 13, 15, 16], [4, 8, 3, 12, 9, 12]])
    } else if id >= FIREPLACE0 {
        (id - FIREPLACE0, &[[0, 0, 3, 16, 2, 16], [0, 2, 7, 4, 11, 16], [12, 2, 7, 16, 11, 16], [0, 11, 5, 16, 13, 16], [3, 13, 9, 13, 16, 16], [4, 2, 11, 12, 11, 16]])
    } else if id >= PC0 {
        (id - PC0, &[[0, 6, 1, 16, 8, 16], [0, 0, 2, 2, 6, 15], [14, 0, 2, 16, 6, 15], [7, 8, 12, 9, 9, 13], [2, 9, 11, 14, 16, 13], [4, 8, 3, 12, 9, 7]])
    } else if id >= SINK0 {
        (id - SINK0, &[[0, 0, 2, 16, 11, 16], [0, 11, 12, 16, 16, 16], [0, 11, 2, 16, 13, 4], [0, 11, 4, 3, 13, 12], [13, 11, 4, 16, 13, 12], [7, 14, 7, 9, 15, 12]])
    } else if id >= STOVE0 {
        (id - STOVE0, &[[1, 0, 2, 15, 14, 16], [1, 14, 15, 15, 16, 16], [3, 14, 4, 7, 15, 8], [9, 14, 4, 13, 15, 8], [3, 14, 10, 7, 15, 14], [9, 14, 10, 13, 15, 14]])
    } else if id >= RUG0 {
        (2, &[[0, 0, 0, 16, 1, 16]])
    } else if id >= PAINTING0 {
        (id - PAINTING0, &[[0, 1, 15, 16, 15, 16]])
    } else if id >= DRESSER0 {
        (id - DRESSER0, &[[1, 2, 3, 15, 14, 16], [0, 14, 2, 16, 16, 16], [1, 0, 3, 3, 2, 5], [13, 0, 3, 15, 2, 5], [1, 0, 14, 3, 2, 16], [13, 0, 14, 15, 2, 16]])
    } else if id >= TV0 {
        (id - TV0, &[[4, 0, 6, 12, 1, 12], [7, 1, 8, 9, 4, 10], [0, 3, 7, 16, 13, 9]])
    } else if id == COFFEE {
        (2, &[[0, 6, 0, 16, 8, 16], [1, 0, 1, 3, 6, 3], [13, 0, 1, 15, 6, 3], [1, 0, 13, 3, 6, 15], [13, 0, 13, 15, 6, 15]])
    } else if id == STOOL {
        (2, &[[4, 8, 4, 12, 10, 12], [5, 0, 5, 7, 8, 7], [9, 0, 5, 11, 8, 7], [5, 0, 9, 7, 8, 11], [9, 0, 9, 11, 8, 11]])
    } else if id < SHELF0 {
        (id - FRIDGE0, &[[1, 0, 2, 15, 16, 16], [12, 3, 1, 13, 7, 2], [12, 10, 1, 13, 14, 2]])
    } else {
        (id - SHELF0, &[[0, 0, 9, 16, 16, 16]])
    };
    let mut b = [[0.0; 6]; 6];
    for (o, &a) in b.iter_mut().zip(parts) {
        let [x0, y0, z0, x1, y1, z1] = a;
        *o = match side { 0 => [z0, y0, x0, z1, y1, x1], 1 => [16 - z1, y0, x0, 16 - z0, y1, x1], 3 => [x0, y0, 16 - z1, x1, y1, 16 - z0], _ => a }.map(|v| v as f32 / 16.0);
    }
    (b, parts.len())
}
/// Vidro e painel: sólidos, mas não escondem faces nem barram luz.
pub fn is_glass(id: u16) -> bool { (GLASS0..LAMP_OFF).contains(&id) }
pub fn is_pane(id: u16) -> bool { (PANE0..LAMP_OFF).contains(&id) }
/// Painel: poste no meio e um braço para cada vizinho em que encosta (-x, +x, -z, +z).
fn pane_boxes(join: [bool; 4]) -> ([[f32; 6]; 6], usize) {
    const A: f32 = 7.0 / 16.0; const Z: f32 = 9.0 / 16.0;
    let mut b = [[0.0; 6]; 6];
    b[0] = [A, 0.0, A, Z, 1.0, Z];
    let arms = [[0.0, 0.0, A, A, 1.0, Z], [Z, 0.0, A, 1.0, 1.0, Z], [A, 0.0, 0.0, Z, 1.0, A], [A, 0.0, Z, Z, 1.0, 1.0]];
    let mut n = 1;
    for (arm, j) in arms.into_iter().zip(join) { if j { b[n] = arm; n += 1 } }
    (b, n)
}
pub fn is_urban(id: u16) -> bool { (ASPHALT..URBAN_END).contains(&id) }
pub fn is_bench(id: u16) -> bool { (BENCH0..CONCRETE0).contains(&id) }
/// Poste, luminária e banco: menores que o bloco.
pub fn is_street_prop(id: u16) -> bool { (STREET_POST..CONCRETE0).contains(&id) }
fn street_boxes(id: u16) -> ([[f32; 6]; 6], usize) {
    let px = |a: [u8; 6]| a.map(|v| v as f32 / 16.0);
    let mut b = [[0.0; 6]; 6];
    if id == STREET_POST { (b[0], b[1]) = (px([7, 0, 7, 9, 16, 9]), px([6, 0, 6, 10, 2, 10])); return (b, 2) }
    // poste de cidade: haste, travessa, duas lanternas penduradas e o topo
    if id == STREET_LAMP {
        for (o, a) in b.iter_mut().zip([[7, 0, 7, 9, 12, 9], [1, 12, 7, 15, 14, 9], [0, 6, 5, 5, 12, 11], [11, 6, 5, 16, 12, 11], [6, 14, 6, 10, 16, 10]]) { *o = px(a) }
        return (b, 5)
    }
    bench_boxes(id - BENCH0, [false; 2])
}
/// Banco com o encosto em +z. `join` = há banco igual do lado de menor/maior coordenada: ali não há pé nem braço.
fn bench_boxes(side: u16, join: [bool; 2]) -> ([[f32; 6]; 6], usize) {
    let mut b = [[0.0; 6]; 6];
    let mut n = 0;
    let mut put = |a: [u8; 6]| {
        let [x0, y0, z0, x1, y1, z1] = a;
        let r = match side { 0 => [z0, y0, x0, z1, y1, x1], 1 => [16 - z1, y0, x0, 16 - z0, y1, x1], 3 => [x0, y0, 16 - z1, x1, y1, 16 - z0], _ => a };
        b[n] = r.map(|v| v as f32 / 16.0);
        n += 1;
    };
    put([0, 6, 3, 16, 8, 13]);
    put([0, 10, 12, 16, 15, 14]);
    for (joined, x) in join.into_iter().zip([0u8, 14]) {
        if !joined { put([x, 0, 4, x + 2, 6, 12]); put([x, 8, 3, x + 2, 11, 12]) }
    }
    if join == [true; 2] { put([7, 0, 6, 9, 6, 10]); put([7, 8, 12, 9, 10, 14]) }
    (b, n)
}
pub const GRANITE: u16 = ROCK0;
pub const DIORITE: u16 = ROCK0 + 2;
pub const ANDESITE: u16 = ROCK0 + 4;
pub const SANDSTONE: u16 = ROCK0 + 6;
pub const MOSSY_COBBLE: u16 = ROCK0 + 7;
/// Material das lajes/escadas novas, na ordem dos ids.
pub const MATS1: [u16; 13] = [ROCK0, ROCK0 + 1, ROCK0 + 2, ROCK0 + 3, ROCK0 + 4, ROCK0 + 5, ROCK0 + 6, ROCK0 + 7, MOSSY_BRICK, STONE_BRICK, WOOD1 + 3, WOOD1 + 7, WOOD1 + 11];
pub fn is_rock(id: u16) -> bool { (ROCK0..SLAB1).contains(&id) || id == MOSSY_BRICK || id == CALCITE }
pub fn is_new_wood(id: u16) -> bool { (WOOD1..LEAF1).contains(&id) }
fn is_wood_id(id: u16) -> bool { (WOOD0..SLAB0).contains(&id) || is_new_wood(id) }
pub fn slab_for(m: u16) -> Option<u16> { SLAB_MATS.iter().position(|&x| x == m).map(|k| SLAB0 + k as u16 * 2).or_else(|| MATS1.iter().position(|&x| x == m).map(|k| SLAB1 + k as u16 * 2)) }
/// Escada do material, já virada como item (dado 2).
pub fn stair_for(m: u16) -> Option<u16> { STAIR_MATS.iter().position(|&x| x == m).map(|k| STAIR0 + k as u16 * 8 + 2).or_else(|| MATS1.iter().position(|&x| x == m).map(|k| STAIR1 + k as u16 * 8 + 2)) }
pub fn is_torch(id: u16) -> bool { (TORCH..=25).contains(&id) }
pub fn is_log(id: u16) -> bool { is_branch(id) || matches!(id, LOG | LOG_X | LOG_Z) || is_wood_id(id) && (id - WOOD0) % 4 < 3 }
/// Madeiras novas: 4 ids cada (tronco, tronco X, tronco Z, tábuas). Lajes: 2 (baixo, cima). Escadas: 8 (4 direções, +4 invertida).
pub const WOOD0: u16 = 26;
pub const SLAB0: u16 = WOOD0 + 20;
pub const STAIR0: u16 = SLAB0 + 18;
pub const BLOCKS_END: u16 = STAIR0 + 64;
pub const WATER: u16 = BLOCKS_END;
pub const SNOW: u16 = BLOCKS_END + 1;
pub const CRAFT_TABLE: u16 = BLOCKS_END + 2;
pub const FURNACE: u16 = BLOCKS_END + 3;
pub const FURNACE_LIT: u16 = BLOCKS_END + 4;
pub const SLAB_MATS: [u16; 9] = [PLANKS, 29, 33, 37, 41, 45, COBBLE, STONE, BRICK];
pub const STAIR_MATS: [u16; 8] = [PLANKS, 29, 33, 37, 41, 45, COBBLE, BRICK];
pub fn is_planks(id: u16) -> bool { id == PLANKS || is_wood_id(id) && (id - WOOD0) % 4 == 3 }
pub fn is_slab(id: u16) -> bool { (SLAB0..STAIR0).contains(&id) || (SLAB1..MOSSY_BRICK).contains(&id) }
pub fn is_stair(id: u16) -> bool { (STAIR0..BLOCKS_END).contains(&id) || (STAIR1..NEW_END).contains(&id) }
pub fn is_shaped(id: u16) -> bool { is_slab(id) || is_stair(id) || is_branch(id) || is_furniture(id) || is_machine(id) || id == CHEST || is_street_prop(id) || is_pane(id) || is_mobilia(id) }
/// Galhos (troncos finos das árvores): id = BRANCH0 + espécie*6 + eixo*2 + grossura (0 fino, 1 grosso). Soltam o tronco comum.
pub const BRANCH0: u16 = STONE_BRICK + 1;
pub const BRANCH_END: u16 = BRANCH0 + 36;
/// Bloco de magma: brilha e queima quem pisa.
pub const MAGMA: u16 = BRANCH_END;
/// Trigo plantado: 3 estágios (broto, verde, maduro).
pub const CROP0: u16 = MAGMA + 1;
pub const CROP_RIPE: u16 = CROP0 + 2;
/// Terra arada pela enxada: a plantação cresce sempre que sorteada.
pub const FARMLAND: u16 = CROP_RIPE + 1;
/// Beterraba plantada (3 estágios) e o baú dos mineradores (no fim p/ não mudar ids salvos).
pub const BEET0: u16 = FARMLAND + 1;
pub const BEET_RIPE: u16 = BEET0 + 2;
pub const CHEST: u16 = BEET_RIPE + 1;
/// Cenoura e batata (3 estágios cada).
/// Baú: menor que um bloco cheio (14×14×14).
pub const CHEST_BOX: [f32; 6] = [0.0625, 0.0, 0.0625, 0.9375, 0.875, 0.9375];
pub const CARROT0: u16 = CHEST + 1;
pub const CARROT_RIPE: u16 = CARROT0 + 2;
pub const POTATO0: u16 = CARROT_RIPE + 1;
pub const POTATO_RIPE: u16 = POTATO0 + 2;
/// Bomba nuclear (acesa com o isqueiro).
pub const NUKE: u16 = POTATO_RIPE + 1;
/// Móveis de carvalho (no fim p/ não mudar ids salvos). Cadeira e sofá: 4 lados do encosto (0:+x 1:-x 2:+z 3:-z).
pub const TABLE: u16 = NUKE + 1;
pub const CHAIR0: u16 = TABLE + 1;
pub const SOFA0: u16 = CHAIR0 + 4;
/// Porta: id = DOOR0 + lado + 4*aberta + 8*metade de cima.
pub const DOOR0: u16 = SOFA0 + 4;
/// Alçapão: id = TRAP0 + lado da dobradiça + 4*aberto + 8*no alto da célula.
pub const TRAP0: u16 = DOOR0 + 16;
pub const FURN_END: u16 = TRAP0 + 16;
/// Cana-de-açúcar, funil (0: baixo, 1:+x 2:-x 3:+z 4:-z) e pistão: id = PISTON0 + face + 6*estendido; `HEAD0 + face` é a cabeça.
pub const CANE: u16 = FURN_END;
pub const HOPPER0: u16 = CANE + 1;
pub const PISTON0: u16 = HOPPER0 + 5;
pub const HEAD0: u16 = PISTON0 + 12;
pub const HEAD_END: u16 = HEAD0 + 6;
/// Item do pistão (face para cima).
pub const PISTON: u16 = PISTON0 + 1;
/// Faces como no vanilla: baixo, cima, -z, +z, -x, +x.
pub const DIRS: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
pub const HOPPER_DIRS: [[i32; 3]; 5] = [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
pub fn is_hopper(id: u16) -> bool { (HOPPER0..PISTON0).contains(&id) }
pub fn is_piston(id: u16) -> bool { (PISTON0..HEAD0).contains(&id) }
pub fn is_extended(id: u16) -> bool { (PISTON0 + 6..HEAD0).contains(&id) }
pub fn is_head(id: u16) -> bool { (HEAD0..HEAD_END).contains(&id) }
pub fn is_machine(id: u16) -> bool { (HOPPER0..HEAD_END).contains(&id) }
pub fn piston_dir(id: u16) -> usize { if is_head(id) { (id - HEAD0) as usize } else { ((id - PISTON0) % 6) as usize } }
fn machine_boxes(id: u16) -> ([[f32; 6]; 6], usize) {
    const P: f32 = 1.0 / 16.0;
    let mut b = [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]; 6];
    if is_hopper(id) {
        b[0] = [0.0, 10.0 * P, 0.0, 1.0, 1.0, 1.0];
        b[1] = [4.0 * P, 4.0 * P, 4.0 * P, 12.0 * P, 10.0 * P, 12.0 * P];
        b[2] = [6.0 * P, 0.0, 6.0 * P, 10.0 * P, 4.0 * P, 10.0 * P];
        let d = HOPPER_DIRS[(id - HOPPER0) as usize];
        if d[1] == 0 {   // bico de lado
            b[2] = [6.0 * P, 4.0 * P, 6.0 * P, 10.0 * P, 8.0 * P, 10.0 * P];
            for a in [0, 2] { if d[a] > 0 { b[2][a] = 12.0 * P; b[2][a + 3] = 1.0 } else if d[a] < 0 { b[2][a] = 0.0; b[2][a + 3] = 4.0 * P } }
        }
        return (b, 3)
    }
    if !is_extended(id) && !is_head(id) { return (b, 1) }
    let d = DIRS[piston_dir(id)];
    let a = (0..3).find(|&a| d[a] != 0).unwrap_or(1);
    // fatia [u0, u1] medida ao longo da direção do pistão
    let cut = |b: &mut [f32; 6], u0: f32, u1: f32| if d[a] > 0 { b[a] = u0; b[a + 3] = u1 } else { b[a] = 1.0 - u1; b[a + 3] = 1.0 - u0 };
    if is_extended(id) { cut(&mut b[0], 0.0, 12.0 * P); return (b, 1) }
    cut(&mut b[0], 12.0 * P, 1.0);
    for k in 0..3 { if k != a { b[1][k] = 6.0 * P; b[1][k + 3] = 10.0 * P } }
    cut(&mut b[1], -4.0 * P, 12.0 * P);
    (b, 2)
}
pub fn is_trapdoor(id: u16) -> bool { (TRAP0..FURN_END).contains(&id) }
pub fn is_furniture(id: u16) -> bool { (TABLE..FURN_END).contains(&id) }
pub fn is_door(id: u16) -> bool { (DOOR0..TRAP0).contains(&id) }
/// O móvel como item (sem lado, aberta nem metade); os demais voltam iguais.
pub fn furniture_base(id: u16) -> u16 { if (TV0..RUG0).contains(&id) || (STOVE0..DECOR_END).contains(&id) { id - (id - TV0) % 4 } else if (FRIDGE0..SHELF0).contains(&id) { FRIDGE0 } else if (SHELF0..EXTRA_END).contains(&id) { SHELF0 } else if is_bench(id) { BENCH0 } else if id == LINE_Z { LINE_X } else if is_trapdoor(id) { TRAP0 } else if is_door(id) { DOOR0 } else if (SOFA0..DOOR0).contains(&id) { SOFA0 } else if (CHAIR0..SOFA0).contains(&id) { CHAIR0 } else { id } }
fn furniture_boxes(id: u16) -> ([[f32; 6]; 6], usize) {
    const P: f32 = 1.0 / 16.0;
    let mut b = [[0.0; 6]; 6];
    // placa de espessura `t` encostada no lado `side`, de y0 a y1
    let panel = |side: u16, t: f32, y0: f32, y1: f32| match side { 0 => [1.0 - t, y0, 0.0, 1.0, y1, 1.0], 1 => [0.0, y0, 0.0, t, y1, 1.0], 2 => [0.0, y0, 1.0 - t, 1.0, y1, 1.0], _ => [0.0, y0, 0.0, 1.0, y1, t] };
    let leg = |x: f32, z: f32, h: f32| [x * P, 0.0, z * P, (x + 2.0) * P, h * P, (z + 2.0) * P];
    if is_door(id) {
        let k = id - DOOR0;
        let side = if k & 4 == 0 { k % 4 } else { [2, 3, 1, 0][(k % 4) as usize] };
        b[0] = panel(side, 3.0 * P, 0.0, 1.0);
        return (b, 1)
    }
    if is_trapdoor(id) {
        let k = id - TRAP0;
        b[0] = if k & 4 != 0 { panel(k % 4, 3.0 * P, 0.0, 1.0) } else if k & 8 != 0 { [0.0, 13.0 * P, 0.0, 1.0, 1.0, 1.0] } else { [0.0, 0.0, 0.0, 1.0, 3.0 * P, 1.0] };
        return (b, 1)
    }
    if id == TABLE {
        (b[0], b[1], b[2], b[3]) = (leg(1.0, 13.0, 13.0), leg(13.0, 13.0, 13.0), leg(1.0, 1.0, 13.0), leg(13.0, 1.0, 13.0));
        b[4] = [0.0, 13.0 * P, 0.0, 1.0, 1.0, 1.0];
        return (b, 5)
    }
    if id < SOFA0 {
        (b[0], b[1], b[2], b[3]) = (leg(3.0, 11.0, 7.0), leg(11.0, 11.0, 7.0), leg(3.0, 3.0, 7.0), leg(11.0, 3.0, 7.0));
        b[4] = [3.0 * P, 7.0 * P, 3.0 * P, 13.0 * P, 9.0 * P, 13.0 * P];
        let mut back = panel((id - CHAIR0) % 4, 5.0 * P, 9.0 * P, 1.0);
        for a in [0, 2] { back[a] = back[a].max(3.0 * P); back[a + 3] = back[a + 3].min(13.0 * P) }
        b[5] = back;
        return (b, 6)
    }
    b[0] = [0.0, 0.0, 0.0, 1.0, 7.0 * P, 1.0];
    b[1] = panel((id - SOFA0) % 4, 5.0 * P, 7.0 * P, 15.0 * P);
    (b, 2)
}
pub fn is_ripe(id: u16) -> bool { matches!(id, CROP_RIPE | BEET_RIPE | CARROT_RIPE | POTATO_RIPE) }
/// Primeiro estágio da plantação que o item planta.
pub fn crop_of(item: u16) -> Option<u16> {
    if item == SEEDS[0] { Some(CROP0) } else if item == SEEDS[3] { Some(BEET0) } else if item == CARROT { Some(CARROT0) } else if item == POTATO { Some(POTATO0) } else { None }
}
/// Item que a plantação solta ao ser quebrada.
pub fn crop_drop(id: u16) -> u16 {
    match id { CROP_RIPE => WHEAT, BEET_RIPE => BEETROOT, i if (CARROT0..=CARROT_RIPE).contains(&i) => CARROT, i if (POTATO0..=POTATO_RIPE).contains(&i) => POTATO, i if (BEET0..BEET_RIPE).contains(&i) => SEEDS[3], _ => SEEDS[0] }
}
/// Chão onde planta assenta.
pub fn is_soil(id: u16) -> bool { id == 2 || id == 3 || id == FARMLAND }
pub fn is_hoe(id: u16) -> bool { let id = base_tool(id); (ITEM0..CHICKEN_EGG).contains(&id) && (id - ITEM0) % 5 == 4 }
pub fn is_crop(id: u16) -> bool { (CROP0..=CROP_RIPE).contains(&id) || (BEET0..=BEET_RIPE).contains(&id) || (CARROT0..=POTATO_RIPE).contains(&id) }
pub fn is_branch(id: u16) -> bool { (BRANCH0..BRANCH_END).contains(&id) }
pub fn branch_of(log: u16, axis: usize, thick: bool) -> u16 {
    let base = log_base(log);
    if is_new_wood(base) { return log_on_axis(base, axis) }   // sem galho fino: usa o tronco
    let species = if base == LOG { 0 } else { (base - WOOD0) / 4 + 1 };
    BRANCH0 + species * 6 + axis as u16 * 2 + thick as u16
}
/// Folhas por madeira (abeto, bétula, selva, acácia, carvalho escuro); o carvalho é `LEAVES`.
pub const LEAF0: u16 = FURNACE_LIT + 1;
pub const LEAF_END: u16 = LEAF0 + 5;
pub const STONE_BRICK: u16 = LEAF_END;
pub fn is_leaves(id: u16) -> bool { id == LEAVES || id == CHERRY_LEAVES || (LEAF0..LEAF_END).contains(&id) || (LEAF1..ROCK0).contains(&id) }
/// Folha da copa de um tronco.
pub fn leaves_of(log: u16) -> u16 { if is_new_wood(log) { [CHERRY_LEAVES, LEAF1, LEAF1 + 1][((log - WOOD1) / 4) as usize] } else if (WOOD0..SLAB0).contains(&log) { LEAF0 + (log - WOOD0) / 4 } else { LEAVES } }
/// Bloco cheio do material de uma laje/escada (os demais voltam iguais).
pub fn full_of(id: u16) -> u16 { if id >= STAIR1 && id < NEW_END { MATS1[((id - STAIR1) / 8) as usize] } else if id >= SLAB1 && id < MOSSY_BRICK { MATS1[((id - SLAB1) / 2) as usize] } else if is_slab(id) { SLAB_MATS[((id - SLAB0) / 2) as usize] } else if is_stair(id) { STAIR_MATS[((id - STAIR0) / 8) as usize] } else { id } }
pub fn log_base(id: u16) -> u16 { match id { i if is_branch(i) => match (i - BRANCH0) / 6 { 0 => LOG, s => WOOD0 + (s - 1) * 4 }, LOG | LOG_X | LOG_Z => LOG, i if is_log(i) => i - (i - WOOD0) % 4, i => i } }
pub fn log_axis(id: u16) -> usize { match id { i if is_branch(i) => ((i - BRANCH0) % 6 / 2) as usize, LOG_X => 0, LOG_Z => 2, i if is_wood_id(i) && (i - WOOD0) % 4 == 1 => 0, i if is_wood_id(i) && (i - WOOD0) % 4 == 2 => 2, _ => 1 } }
pub fn log_on_axis(id: u16, axis: usize) -> u16 { let b = log_base(id); match (b == LOG, axis) { (true, 0) => LOG_X, (true, 2) => LOG_Z, (false, 0) => b + 1, (false, 2) => b + 2, _ => b } }
/// Bloco "parente" (cor e ferramenta): madeiras novas -> carvalho.
pub fn like(id: u16) -> u16 { let f = full_of(id); if is_leaves(f) { LEAVES } else if is_log(f) { LOG } else if is_planks(f) || is_furniture(f) || is_piston(f) || is_head(f) { PLANKS } else if is_hopper(f) { COBBLE } else if is_bench(f) || is_mobilia(f) { PLANKS } else if is_lumi(f) { STONE } else if is_rock(f) || is_urban(f) || (GLASS0..DECO_END).contains(&f) { STONE } else { f } }
/// Caixas [x0,y0,z0,x1,y1,z1] dentro da célula e quantas valem. Escada: [0] metade cheia, [1] degrau.
pub fn boxes(id: u16) -> ([[f32; 6]; 6], usize) {
    if is_furniture(id) { return furniture_boxes(id) }
    if is_street_prop(id) { return street_boxes(id) }
    if is_mobilia(id) { return mobilia_boxes(id) }
    if is_pane(id) { let mut b = [[0.0; 6]; 6]; b[0] = [0.0, 0.0, 7.0 / 16.0, 1.0, 1.0, 9.0 / 16.0]; return (b, 1) }
    if is_machine(id) { return machine_boxes(id) }
    if id == CHEST { let mut b = [[0.0; 6]; 6]; b[0] = CHEST_BOX; return (b, 1) }
    let mut b = [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]; 6];
    if is_branch(id) {
        let (axis, half) = (log_axis(id), if (id - BRANCH0) % 2 == 1 { 5.0 / 16.0 } else { 3.0 / 16.0 });
        for a in 0..3 { if a != axis { b[0][a] = 0.5 - half; b[0][a + 3] = 0.5 + half } }
        return (b, 1)
    }
    if id == FARMLAND { b[0][4] = 14.0 / 16.0; return (b, 1) }   // colisão igual ao visual
    if is_slab(id) { if (id - SLAB0) % 2 == 0 { b[0][4] = 0.5 } else { b[0][1] = 0.5 } return (b, 1) }
    if !is_stair(id) { return (b, 1) }
    let v = (id - STAIR0) % 8;
    if v < 4 { b[0][4] = 0.5; b[1][1] = 0.5 } else { b[0][1] = 0.5; b[1][4] = 0.5 }
    match v % 4 { 0 => b[1][0] = 0.5, 1 => b[1][3] = 0.5, 2 => b[1][2] = 0.5, _ => b[1][5] = 0.5 }
    (b, 2)
}
/// Lado do par de um baú: só vale se houver exatamente um baú encostado.
pub fn chest_side(near: impl Fn(i32, i32) -> u16) -> Option<(i32, i32)> {
    let mut it = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter(|&(x, z)| near(x, z) == CHEST);
    it.next().filter(|_| it.next().is_none())
}
/// `boxes` com a escada de canto (regras do vanilla), decidida pelos vizinhos: `near(dx, dz)` = bloco ao lado.
pub fn boxes_in(id: u16, near: impl Fn(i32, i32) -> u16) -> ([[f32; 6]; 6], usize) {
    if is_pane(id) {
        return pane_boxes([(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dx, dz)| { let o = near(dx, dz); is_glass(o) || o != AIR && o != WATER && !is_shaped(o) && !is_plant(o) && !is_torch(o) }))
    }
    if is_bench(id) {   // junta com o banco igual ao lado (ao longo da largura)
        let side = id - BENCH0;
        let (dx, dz) = if side < 2 { (0, 1) } else { (1, 0) };
        return bench_boxes(side, [near(-dx, -dz) == id, near(dx, dz) == id])
    }
    let (mut b, n) = boxes(id);
    if id == CHEST {   // baú duplo: a caixa encosta no vizinho
        if let Some((dx, dz)) = chest_side(&near) {
            let (a, d) = if dx != 0 { (0, dx) } else { (2, dz) };
            if d > 0 { b[0][a + 3] = 1.0 } else { b[0][a] = 0.0 }
        }
        return (b, n)
    }
    if !is_stair(id) { return (b, n) }
    const DIR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let v = (id - STAIR0) % 8;
    let (f, top) = (v % 4, v / 4);
    // direção de uma escada da mesma metade (de qualquer material)
    let facing = |d: (i32, i32)| { let o = near(d.0, d.1); (is_stair(o) && (o - STAIR0) % 8 / 4 == top).then(|| (o - STAIR0) % 4) };
    let same = |d: (i32, i32)| facing(d) == Some(f);
    // corta a caixa na metade do lado `g`
    let half = |b: &mut [f32; 6], g: u16| match g { 0 => b[0] = 0.5, 1 => b[3] = 0.5, 2 => b[2] = 0.5, _ => b[5] = 0.5 };
    let (dx, dz) = DIR[f as usize];
    if let Some(g) = facing((dx, dz)) {
        if g / 2 != f / 2 && !same((-DIR[g as usize].0, -DIR[g as usize].1)) { half(&mut b[1], g); return (b, 2) }   // canto externo
    }
    if let Some(g) = facing((-dx, -dz)) {
        if g / 2 != f / 2 && !same(DIR[g as usize]) {   // canto interno: degrau + um quarto
            b[2] = b[1];
            b[2][0] = 0.0; b[2][3] = 1.0; b[2][2] = 0.0; b[2][5] = 1.0;
            half(&mut b[2], f ^ 1); half(&mut b[2], g);
            return (b, 3)
        }
    }
    (b, n)
}
/// Itens (não são blocos): ferramentas, id = ITEM0 + material*5 + tipo.
pub const ITEM0: u16 = 1000;
pub const MATERIALS: [(&str, &str, f32); 5] = [("wooden", "Wooden", 2.0), ("stone", "Stone", 4.0), ("iron", "Iron", 6.0), ("golden", "Golden", 12.0), ("diamond", "Diamond", 8.0)];
pub const TOOLS: [(&str, &str); 5] = [("sword", "Sword"), ("pickaxe", "Pickaxe"), ("axe", "Axe"), ("shovel", "Shovel"), ("hoe", "Hoe")];
/// Ovo que faz nascer uma galinha (item depois das 25 ferramentas).
pub const CHICKEN_EGG: u16 = ITEM0 + 25;
/// Corpos (só itens): galinha, galo, pintinho, podre; depois osso, frango e pena.
pub const DEAD_HEN: u16 = ITEM0 + 26;
pub const DEAD_ROOSTER: u16 = ITEM0 + 27;
pub const DEAD_CHICK: u16 = ITEM0 + 28;
pub const ROTTEN: u16 = ITEM0 + 29;
pub const BONE: u16 = ITEM0 + 30;
pub const RAW_CHICKEN: u16 = ITEM0 + 31;
pub const FEATHER: u16 = ITEM0 + 32;
pub const CHARCOAL: u16 = ITEM0 + 37;
pub const IRON_INGOT: u16 = ITEM0 + 38;
pub const GOLD_INGOT: u16 = ITEM0 + 39;
pub const COOKED_CHICKEN: u16 = ITEM0 + 40;
/// Sementes (trigo, abóbora, melancia, beterraba); o capim só dropa trigo e beterraba.
pub const SEEDS: [u16; 4] = [ITEM0 + 33, ITEM0 + 34, ITEM0 + 35, ITEM0 + 36];
/// Cortes crus (boi: picanha, alcatra, costela, fraldinha; porco: lombo, pernil, bacon); o assado é `+ CUTS_N`.
pub const MEAT0: u16 = ITEM0 + 41;
pub const CUTS_N: u16 = 7;
pub const COW_EGG: u16 = MEAT0 + 2 * CUTS_N;
pub const PIG_EGG: u16 = COW_EGG + 1;
pub const SHEEP_EGG: u16 = COW_EGG + 2;
pub const CAVY_EGG: u16 = COW_EGG + 3;
/// Carnes de ovelha e porquinho-da-índia (no fim p/ não mudar ids salvos); o assado é `+ 1`.
pub const MUTTON: u16 = CAVY_EGG + 1;
pub const COOKED_MUTTON: u16 = MUTTON + 1;
pub const CAVY_MEAT: u16 = MUTTON + 2;
pub const COOKED_CAVY: u16 = CAVY_MEAT + 1;
pub const STICK: u16 = COOKED_CAVY + 1;
/// Armaduras: id = ARMOR0 + material*4 + peça (material: ferro, ouro, diamante; peça: capacete, peitoral, calças, botas).
pub const ARMOR0: u16 = STICK + 1;
pub const ARMOR_END: u16 = ARMOR0 + 12;
pub const SNOWBALL: u16 = ARMOR_END;
pub const CLAY_BALL: u16 = SNOWBALL + 1;
pub const BRICK_ITEM: u16 = CLAY_BALL + 1;
pub const WHEAT: u16 = BRICK_ITEM + 1;
pub const BREAD: u16 = WHEAT + 1;
/// Carvão e diamante que os minérios soltam, e o orbe de XP (só existe no chão).
pub const COAL: u16 = BREAD + 1;
pub const DIAMOND: u16 = COAL + 1;
pub const XP_ORB: u16 = DIAMOND + 1;
pub const BEETROOT: u16 = XP_ORB + 1;
pub const CARROT: u16 = BEETROOT + 1;
pub const POTATO: u16 = CARROT + 1;
/// Pederneira e isqueiro.
pub const FLINT: u16 = POTATO + 1;
pub const FLINT_STEEL: u16 = FLINT + 1;
/// Lança-mini-meteoros.
pub const BAZOOKA: u16 = FLINT_STEEL + 1;
pub const MEGA_BAZOOKA: u16 = BAZOOKA + 1;
/// Da cana: 3 canas = 3 papéis; 1 cana = 1 açúcar.
pub const PAPER: u16 = MEGA_BAZOOKA + 1;
pub const SUGAR: u16 = PAPER + 1;
/// Martelos (quebram 3x3 de pedra/pedregulho): id = HAMMER0 + material.
pub const HAMMER0: u16 = SUGAR + 1;
/// Ovos de pato, cachorro e gato, e carne de pato (no fim p/ não mudar ids salvos).
pub const DUCK_EGG: u16 = HAMMER0 + 5;
pub const DOG_EGG: u16 = DUCK_EGG + 1;
pub const CAT_EGG: u16 = DUCK_EGG + 2;
pub const DUCK_MEAT: u16 = DUCK_EGG + 3;
pub const COOKED_DUCK: u16 = DUCK_EGG + 4;
pub const HORSE_EGG: u16 = COOKED_DUCK + 1;
pub const SADDLE: u16 = HORSE_EGG + 1;
pub const BOAT_ITEM: u16 = HORSE_EGG + 2;
pub const FISHING_ROD: u16 = BOAT_ITEM + 1;
pub const RAW_FISH: u16 = FISHING_ROD + 1;
pub const COOKED_FISH: u16 = FISHING_ROD + 2;
pub const SEAWEED: u16 = FISHING_ROD + 3;
/// Corpos dos animais de tipo 3..=10 (galinha, galo e pintinho têm os seus).
pub const CORPSE0: u16 = SEAWEED + 1;
pub const HORSE_MEAT: u16 = CORPSE0 + 8;
pub const COOKED_HORSE: u16 = HORSE_MEAT + 1;
/// Ferramentas encantadas, na mesma ordem das 25 comuns.
pub const ENCH0: u16 = COOKED_HORSE + 1;
/// Couro (boi e cavalo) e a armadura dele (no fim p/ não mudar ids salvos).
pub const LEATHER: u16 = ENCH0 + 25;
pub const LEATHER_ARMOR0: u16 = LEATHER + 1;
/// Controle remoto do Telão.
pub const REMOTE: u16 = LEATHER_ARMOR0 + 4;
/// Adubo (farinha de osso): apressa mudas e plantações.
pub const BONE_MEAL: u16 = REMOTE + 1;
pub const ITEM_END: u16 = BONE_MEAL + 1;
/// (material: ferro, ouro, diamante, couro; peça: capacete, peitoral, calças, botas).
pub fn armor_of(id: u16) -> Option<(usize, usize)> {
    if (ARMOR0..ARMOR_END).contains(&id) { Some((((id - ARMOR0) / 4) as usize, ((id - ARMOR0) % 4) as usize)) }
    else if (LEATHER_ARMOR0..LEATHER_ARMOR0 + 4).contains(&id) { Some((3, (id - LEATHER_ARMOR0) as usize)) }
    else { None }
}
/// Usos até quebrar, como no 1.12.2 (0 = não gasta).
pub fn max_wear(id: u16) -> u16 {
    if id == FLINT_STEEL || id == FISHING_ROD { return 65 }
    if let Some((m, p)) = armor_of(id) { return [[165, 240, 225, 195], [77, 112, 105, 91], [363, 528, 495, 429], [55, 80, 75, 65]][m][p] }
    let id = base_tool(id);
    let mat = if is_hammer(id) { (id - HAMMER0) as usize } else if (ITEM0..CHICKEN_EGG).contains(&id) { ((id - ITEM0) / 5) as usize } else { return 0 };
    [59, 131, 250, 32, 1561][mat]
}
pub fn is_enchanted(id: u16) -> bool { (ENCH0..ENCH0 + 25).contains(&id) }
/// A ferramenta comum por trás de uma encantada (os demais ids passam direto).
pub fn base_tool(id: u16) -> u16 { if is_enchanted(id) { ITEM0 + (id - ENCH0) } else { id } }
pub fn is_hammer(id: u16) -> bool { (HAMMER0..HAMMER0 + 5).contains(&id) }
pub fn is_armor(id: u16) -> bool { armor_of(id).is_some() }
pub fn is_corpse(id: u16) -> bool { (DEAD_HEN..=ROTTEN).contains(&id) || (CORPSE0..CORPSE0 + 8).contains(&id) }
pub fn is_sword(id: u16) -> bool { let id = base_tool(id); (ITEM0..CHICKEN_EGG).contains(&id) && (id - ITEM0) % 5 == 0 }
pub fn is_item(id: u16) -> bool { (ITEM0..ITEM_END).contains(&id) }
/// Nível de picareta exigido para o bloco dar drop (None = qualquer coisa serve). 0 madeira/ouro, 1 pedra, 2 ferro, 3 diamante.
pub fn pick_level(id: u16) -> Option<u8> {
    if is_hopper(id) { return Some(0) }
    if is_rock(full_of(id)) { return Some(0) }
    match full_of(id) { IRON_ORE => Some(1), GOLD_ORE | DIAMOND_ORE => Some(2), STONE | COBBLE | BRICK | STONE_BRICK | COAL_ORE | FURNACE | FURNACE_LIT | TERRACOTTA | MOON_SHARD => Some(0), _ => None }
}
/// Quebrar `id` segurando `held` entrega o bloco? Pedra e minério pedem picareta; neve pede pá.
pub fn can_harvest(held: u16, id: u16) -> bool {
    let held = base_tool(held);
    let tool = (ITEM0..CHICKEN_EGG).contains(&held).then(|| (((held - ITEM0) / 5) as usize, (held - ITEM0) % 5));
    if id == SNOW { return matches!(tool, Some((_, 3))) }
    let Some(need) = pick_level(id) else { return true };
    let mat = if is_hammer(held) { Some((held - HAMMER0) as usize) } else { tool.filter(|t| t.1 == 1).map(|t| t.0) };
    mat.is_some_and(|m| [0, 1, 2, 0, 3][m] >= need)
}
/// Multiplicador de quebra da ferramenta `held` no bloco `id` (1.0 = como a mão).
pub fn mine_speed(held: u16, id: u16) -> f32 {
    if is_enchanted(held) { let v = mine_speed(base_tool(held), id); return if v > 1.0 { v * 1.8 } else { v } }   // Eficiência
    // martelo: um pouco mais lento que a picareta do mesmo material, porque leva 9 blocos
    if is_hammer(held) { return if matches!(id, STONE | COBBLE) { MATERIALS[(held - HAMMER0) as usize].2 * 0.6 } else { 1.0 } }
    if !is_item(held) || held >= CHICKEN_EGG { return 1.0 }
    let (m, t) = (((held - ITEM0) / 5) as usize, (held - ITEM0) % 5);
    let id = like(id);
    let fits = match t {
        0 => is_leaves(id),
        1 => pick_level(id).is_some() || id == MAGMA,
        2 => is_log(id) || matches!(id, PLANKS | CHEST | CRAFT_TABLE),
        3 => matches!(id, GRASS | DIRT | SAND | GRAVEL | SNOW),
        _ => is_leaves(id),
    };
    if !fits { 1.0 } else if t == 0 { 1.5 } else { MATERIALS[m].2 }
}
/// Plantas: desenhadas em X, sem colisão, precisam de grama/terra embaixo.
pub fn is_plant(id: u16) -> bool { id == TALL_GRASS || is_flower(id) || is_crop(id) || id == CANE || id == FIRE || id == WHEAT_TOP || is_sapling(id) }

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
    let mut add = |n: String, o: bool, h: f32, t: &'static str| { r.register(Box::leak(n.into_boxed_str()), Block { opaque: o, light: 0, hardness: h, tex: t }); };
    for (w, log, pl) in [("spruce", "log_spruce", "planks_spruce"), ("birch", "log_birch", "planks_birch"), ("jungle", "log_jungle", "planks_jungle"), ("acacia", "log_acacia", "planks_acacia"), ("dark_oak", "log_big_oak", "planks_big_oak")] {
        for s in ["log", "log_x", "log_z"] { add(format!("{w}_{s}"), true, 2.0, log) }
        add(format!("{w}_planks"), true, 2.0, pl);
    }
    const M: [(&str, f32, &str); 9] = [("oak", 2.0, "planks_oak"), ("spruce", 2.0, "planks_spruce"), ("birch", 2.0, "planks_birch"), ("jungle", 2.0, "planks_jungle"), ("acacia", 2.0, "planks_acacia"), ("dark_oak", 2.0, "planks_big_oak"), ("cobblestone", 2.0, "cobblestone"), ("stone", 1.5, "stone"), ("brick", 2.0, "brick")];
    for (m, h, t) in M { add(format!("{m}_slab"), false, h, t); add(format!("{m}_slab_top"), false, h, t) }
    for (m, h, t) in M.into_iter().filter(|m| m.0 != "stone") { for v in 0..8 { add(format!("{m}_stairs_{v}"), false, h, t) } }
    r.register("water", Block { opaque: false, light: 0, hardness: -1.0, tex: "water" });
    r.register("snow_block", Block { opaque: true, light: 0, hardness: 0.2, tex: "snow" });
    r.register("crafting_table", Block { opaque: true, light: 0, hardness: 2.5, tex: "crafting_table_side" });
    r.register("furnace", Block { opaque: true, light: 0, hardness: 3.5, tex: "furnace_front" });
    r.register("lit_furnace", Block { opaque: true, light: 13, hardness: 3.5, tex: "furnace_front_lit" });
    for (n, t) in [("spruce_leaves", "leaves_spruce"), ("birch_leaves", "leaves_birch"), ("jungle_leaves", "leaves_jungle"), ("acacia_leaves", "leaves_acacia"), ("dark_oak_leaves", "leaves_big_oak")] {
        r.register(n, Block { opaque: true, light: 0, hardness: 0.2, tex: t });
    }
    r.register("stone_bricks", Block { opaque: true, light: 0, hardness: 1.5, tex: "stonebrick" });
    for i in 0..BRANCH_END - BRANCH0 {
        let tex = r.get(log_base(BRANCH0 + i)).tex;
        r.register(Box::leak(format!("branch_{i}").into_boxed_str()), Block { opaque: false, light: 0, hardness: 2.0, tex });
    }
    r.register("magma", Block { opaque: true, light: 10, hardness: 0.5, tex: "magma" });
    for t in ["wheat_0", "wheat_1", "wheat_2"] { r.register(t, Block { opaque: false, light: 0, hardness: 0.0, tex: t }); }
    r.register("farmland", Block { opaque: true, light: 0, hardness: 0.6, tex: "farmland" });
    for t in ["beet_0", "beet_1", "beet_2"] { r.register(t, Block { opaque: false, light: 0, hardness: 0.0, tex: t }); }
    r.register("chest", Block { opaque: false, light: 0, hardness: 2.5, tex: "chest" });
    for t in ["carrot_0", "carrot_1", "carrot_2", "potato_0", "potato_1", "potato_2"] { r.register(t, Block { opaque: false, light: 0, hardness: 0.0, tex: t }); }
    r.register("nuke", Block { opaque: true, light: 0, hardness: 0.5, tex: "nuke_side" });
    for i in TABLE..FURN_END {
        let n = if i == TABLE { "table".into() } else if i < SOFA0 { format!("chair_{}", i - CHAIR0) } else if i < DOOR0 { format!("sofa_{}", i - SOFA0) } else if i < TRAP0 { format!("door_{}", i - DOOR0) } else { format!("trapdoor_{}", i - TRAP0) };
        let tex = if (SOFA0..DOOR0).contains(&i) { "planks_acacia" } else if (DOOR0..TRAP0).contains(&i) { if (i - DOOR0) & 8 != 0 { "door_top" } else { "door_bottom" } } else { "planks_oak" };
        r.register(Box::leak(n.into_boxed_str()), Block { opaque: false, light: 0, hardness: 2.0, tex });
    }
    r.register("sugar_cane", Block { opaque: false, light: 0, hardness: 0.0, tex: "reeds" });
    for i in HOPPER0..HEAD_END {
        let (n, h, tex) = if is_hopper(i) { (format!("hopper_{}", i - HOPPER0), 3.0, "hopper") } else if is_piston(i) { (format!("piston_{}", i - PISTON0), 1.5, "piston_side") } else { (format!("piston_head_{}", i - HEAD0), 1.5, "piston_top") };
        r.register(Box::leak(n.into_boxed_str()), Block { opaque: false, light: 0, hardness: h, tex });
    }
    for t in ["bomb_0", "bomb_1", "bomb_2", "bomb_3", "bomb_4"] { r.register(t, Block { opaque: true, light: 0, hardness: 0.3, tex: t }); }
    for (n, o, h, t) in [("fire", false, 0.0, "fire"), ("glowstone", true, 0.3, "glowstone"), ("sea_lantern", true, 0.3, "sea_lantern")] { r.register(n, Block { opaque: o, light: 15, hardness: h, tex: t }); }
    for (n, t, _) in NEW_FLOWERS { r.register(n, Block { opaque: false, light: 0, hardness: 0.0, tex: t }); }
    r.register("cherry_leaves", Block { opaque: true, light: 0, hardness: 0.2, tex: "leaves_cherry" });
    r.register("terracotta", Block { opaque: true, light: 0, hardness: 1.25, tex: "terracotta" });
    r.register("moon_dust", Block { opaque: true, light: 0, hardness: 0.5, tex: "moon_dust" });
    r.register("moon_shard", Block { opaque: true, light: 9, hardness: 1.5, tex: "moon_shard" });
    let mut put = |n: String, o: bool, h: f32, t: &'static str| { r.register(Box::leak(n.into_boxed_str()), Block { opaque: o, light: 0, hardness: h, tex: t }); };
    for (w, log, pl) in [("cherry", "log_cherry", "planks_cherry"), ("mangrove", "log_mangrove", "planks_mangrove"), ("pale_oak", "log_pale", "planks_pale")] {
        for s in ["log", "log_x", "log_z"] { put(format!("{w}_{s}"), true, 2.0, log) }
        put(format!("{w}_planks"), true, 2.0, pl);
    }
    put("mangrove_leaves".into(), true, 0.2, "leaves_mangrove");
    put("pale_oak_leaves".into(), true, 0.2, "leaves_pale");
    const ROCKS: [&str; 8] = ["granite", "polished_granite", "diorite", "polished_diorite", "andesite", "polished_andesite", "sandstone", "mossy_cobblestone"];
    for n in ROCKS { put(n.into(), true, 1.5, n) }
    const M1: [(&str, &str); 13] = [("granite", "granite"), ("polished_granite", "polished_granite"), ("diorite", "diorite"), ("polished_diorite", "polished_diorite"), ("andesite", "andesite"), ("polished_andesite", "polished_andesite"), ("sandstone", "sandstone"), ("mossy_cobblestone", "mossy_cobblestone"), ("mossy_stone_brick", "mossy_stonebrick"), ("stone_brick", "stonebrick"), ("cherry", "planks_cherry"), ("mangrove", "planks_mangrove"), ("pale_oak", "planks_pale")];
    for (m, t) in M1 { put(format!("{m}_slab"), false, 1.8, t); put(format!("{m}_slab_top"), false, 1.8, t) }
    put("mossy_stone_bricks".into(), true, 1.5, "mossy_stonebrick");
    put("calcite".into(), true, 0.9, "calcite");
    for (m, t) in M1 { for v in 0..8 { put(format!("{m}_stairs_{v}"), false, 1.8, t) } }
    put("telao".into(), true, 1.5, "telao");
    put("wheat_top".into(), false, 0.0, "wheat_2");
    for (n, t, o, h) in [("asphalt", "asphalt", true, 1.5), ("asphalt_line_x", "asphalt_line_x", true, 1.5), ("asphalt_line_z", "asphalt_line_z", true, 1.5), ("sidewalk", "sidewalk", true, 1.5), ("street_post", "street_metal", false, 1.5)] {
        r.register(n, Block { opaque: o, light: 0, hardness: h, tex: t });
    }
    r.register("street_lamp", Block { opaque: false, light: 15, hardness: 0.5, tex: "street_lamp" });
    for i in 0..4 { r.register(Box::leak(format!("bench_{i}").into_boxed_str()), Block { opaque: false, light: 0, hardness: 2.0, tex: "planks_spruce" }); }
    const CONC: [&str; 16] = ["concrete_0", "concrete_1", "concrete_2", "concrete_3", "concrete_4", "concrete_5", "concrete_6", "concrete_7", "concrete_8", "concrete_9", "concrete_10", "concrete_11", "concrete_12", "concrete_13", "concrete_14", "concrete_15"];
    for t in CONC { r.register(t, Block { opaque: true, light: 0, hardness: 1.8, tex: t }); }
    const GL: [&str; 17] = ["glass_0", "glass_1", "glass_2", "glass_3", "glass_4", "glass_5", "glass_6", "glass_7", "glass_8", "glass_9", "glass_10", "glass_11", "glass_12", "glass_13", "glass_14", "glass_15", "glass_16"];
    for t in GL { r.register(t, Block { opaque: true, light: 0, hardness: 0.3, tex: t }); }
    for (k, t) in GL.into_iter().enumerate() { r.register(Box::leak(format!("pane_{k}").into_boxed_str()), Block { opaque: false, light: 0, hardness: 0.3, tex: t }); }
    r.register("redstone_lamp", Block { opaque: true, light: 0, hardness: 0.3, tex: "lamp_off" });
    r.register("lit_redstone_lamp", Block { opaque: true, light: 15, hardness: 0.3, tex: "lamp_on" });
    for t in ["wool_0", "wool_1", "wool_2", "wool_3", "wool_4", "wool_5", "wool_6", "wool_7", "wool_8", "wool_9", "wool_10", "wool_11", "wool_12", "wool_13", "wool_14", "wool_15"] { r.register(t, Block { opaque: true, light: 0, hardness: 0.8, tex: t }); }
    for t in ["clay_0", "clay_1", "clay_2", "clay_3", "clay_4", "clay_5", "clay_6", "clay_7", "clay_8", "clay_9", "clay_10", "clay_11", "clay_12", "clay_13", "clay_14", "clay_15"] { r.register(t, Block { opaque: true, light: 0, hardness: 1.25, tex: t }); }
    for t in ["lumi_0", "lumi_1", "lumi_2", "lumi_3", "lumi_4", "lumi_5", "lumi_6", "lumi_7", "lumi_8", "lumi_9", "lumi_10", "lumi_11", "lumi_12", "lumi_13", "lumi_14", "lumi_15"] { r.register(t, Block { opaque: true, light: 15, hardness: 0.5, tex: t }); }
    for (n, t) in [("coffee_table", "planks_spruce"), ("stool", "planks_spruce"), ("fridge", "fridge"), ("fridge_1", "fridge"), ("fridge_2", "fridge"), ("fridge_3", "fridge"), ("shelf", "shelf"), ("shelf_1", "shelf"), ("shelf_2", "shelf"), ("shelf_3", "shelf")] { r.register(n, Block { opaque: false, light: 0, hardness: 1.5, tex: t }); }
    for t in ["sapling_0", "sapling_1", "sapling_2", "sapling_3", "sapling_4"] { r.register(t, Block { opaque: false, light: 0, hardness: 0.0, tex: t }); }
    for (n, t) in [("flower_pot", "pot_plant"), ("floor_lamp", "floor_lamp"), ("tv", "tv"), ("tv_1", "tv"), ("tv_2", "tv"), ("tv_3", "tv"), ("dresser", "dresser"), ("dresser_1", "dresser"), ("dresser_2", "dresser"), ("dresser_3", "dresser"),
        ("painting", "painting"), ("painting_1", "painting"), ("painting_2", "painting"), ("painting_3", "painting")] { r.register(n, Block { opaque: false, light: 0, hardness: 0.8, tex: t }); }
    for (n, t) in ["rug_0", "rug_1", "rug_2", "rug_3", "rug_4", "rug_5", "rug_6", "rug_7", "rug_8", "rug_9", "rug_10", "rug_11", "rug_12", "rug_13", "rug_14", "rug_15"].into_iter()
        .zip(["wool_0", "wool_1", "wool_2", "wool_3", "wool_4", "wool_5", "wool_6", "wool_7", "wool_8", "wool_9", "wool_10", "wool_11", "wool_12", "wool_13", "wool_14", "wool_15"]) { r.register(n, Block { opaque: false, light: 0, hardness: 0.2, tex: t }); }
    for (n, t) in ["stove", "stove_1", "stove_2", "stove_3", "sink", "sink_1", "sink_2", "sink_3", "computer", "computer_1", "computer_2", "computer_3", "fireplace", "fireplace_1", "fireplace_2", "fireplace_3"].into_iter()
        .zip(["stove", "stove", "stove", "stove", "sink", "sink", "sink", "sink", "computer", "computer", "computer", "computer", "fireplace_side", "fireplace_side", "fireplace_side", "fireplace_side"]) { r.register(n, Block { opaque: false, light: 0, hardness: 1.5, tex: t }); }
    for (n, t) in [("toilet", "toilet"), ("toilet_1", "toilet"), ("toilet_2", "toilet"), ("toilet_3", "toilet"), ("bathtub", "bathtub"), ("bathtub_1", "bathtub"), ("bathtub_2", "bathtub"), ("bathtub_3", "bathtub"), ("grandfather_clock", "clock"), ("grandfather_clock_1", "clock"), ("grandfather_clock_2", "clock"), ("grandfather_clock_3", "clock"), ("wardrobe", "wardrobe"), ("wardrobe_1", "wardrobe"), ("wardrobe_2", "wardrobe"), ("wardrobe_3", "wardrobe")] { r.register(n, Block { opaque: false, light: 0, hardness: 1.5, tex: t }); }
    r
}

/// Explosivos (depois de todos os ids antigos): dinamite, fragmentação, perfuradora, túnel, buraco negro.
pub const BOMB0: u16 = HEAD_END;
pub const BOMB_END: u16 = BOMB0 + 5;
/// Fogo e blocos de luz (no fim p/ não mudar ids salvos).
pub const FIRE: u16 = BOMB_END;
pub const GLOWSTONE: u16 = FIRE + 1;
pub const LANTERN: u16 = FIRE + 2;
/// Flores novas (no fim p/ não mudar ids salvos): orquídea azul, alho-silvestre, houstônia, tulipas (vermelha, laranja,
/// branca, rosa), margarida, centáurea, lavanda.
pub const FLOWER0: u16 = LANTERN + 1;
pub const FLOWERS_N: u16 = 10;
pub const CHERRY_LEAVES: u16 = FLOWER0 + FLOWERS_N;
pub const TERRACOTTA: u16 = CHERRY_LEAVES + 1;
/// Bioma dos Cacos: poeira cinzenta e o caco da lua (brilha).
pub const MOON_DUST: u16 = TERRACOTTA + 1;
pub const MOON_SHARD: u16 = TERRACOTTA + 2;
/// (nome do bloco, textura, nome no jogo), na ordem dos ids.
pub const NEW_FLOWERS: [(&str, &str, &str); 10] = [("blue_orchid", "flower_blue_orchid", "Orquídea Azul"), ("allium", "flower_allium", "Alho-Silvestre"),
    ("azure_bluet", "flower_houstonia", "Houstônia"), ("red_tulip", "flower_tulip_red", "Tulipa Vermelha"), ("orange_tulip", "flower_tulip_orange", "Tulipa Laranja"),
    ("white_tulip", "flower_tulip_white", "Tulipa Branca"), ("pink_tulip", "flower_tulip_pink", "Tulipa Rosa"), ("oxeye_daisy", "flower_oxeye_daisy", "Margarida"),
    ("cornflower", "flower_cornflower", "Centáurea"), ("lavender", "flower_lavender", "Lavanda")];
pub fn is_flower(id: u16) -> bool { id == DANDELION || id == POPPY || (FLOWER0..CHERRY_LEAVES).contains(&id) }
/// Nível de luz que o bloco emite (0 = nenhum).
pub fn emits(id: u16) -> u8 { match id { FIRE | GLOWSTONE | LANTERN => 15, FURNACE_LIT => 13, MAGMA => 10, MOON_SHARD => 9, STREET_LAMP | LAMP_ON => 15, FLOOR_LAMP => 14, i if (FIREPLACE0..DECOR_END).contains(&i) => 13, i if is_lumi(i) => 15, i if is_torch(i) => 14, _ => 0 } }
/// O que o fogo consome: folhas, madeira e derivados, mato, flores e cana.
pub fn flammable(id: u16) -> bool { matches!(like(id), LEAVES | LOG | PLANKS) && !is_piston(id) && !is_head(id) || id == TALL_GRASS || is_flower(id) || id == CANE }
pub fn is_bomb(id: u16) -> bool { (BOMB0..BOMB_END).contains(&id) }

#[cfg(test)]
mod urban_tests {
    use super::*;
    #[test] fn bancos_em_fila_se_juntam() {
        let id = BENCH0 + 2;
        let count = |l: u16, r: u16| boxes_in(id, |dx, _| if dx < 0 { l } else { r }).1;
        assert_eq!((count(AIR, AIR), count(id, AIR), count(id, id)), (6, 4, 4));
        assert_eq!(count(BENCH0, AIR), 6, "banco virado para outro lado não junta");
    }
    #[test] fn urbanos_registrados() {
        let b = vanilla();
        for (n, id) in [("asphalt", ASPHALT), ("sidewalk", SIDEWALK), ("street_lamp", STREET_LAMP), ("bench_0", BENCH0), ("concrete_0", CONCRETE0), ("concrete_15", URBAN_END - 1)] { assert_eq!(b.id(n), Some(id), "{n}") }
        assert_eq!(b.len(), DECOR_END as usize);
        for i in 0..4 { let (bx, n) = boxes(BENCH0 + i); assert!(bx[..n].iter().all(|c| (0..3).all(|a| c[a] >= 0.0 && c[a] < c[a + 3] && c[a + 3] <= 1.0))) }
    }
}

#[cfg(test)]
mod bench_tests {
    use super::*;
    #[test] fn banco_junta() {
        for side in 0..4 {
            let id = BENCH0 + side;
            let (solo, n) = boxes_in(id, |_, _| AIR);
            let (meio, m) = boxes_in(id, |_, _| id);
            assert!(n == 6 && m == 4);
            for c in solo[..n].iter().chain(&meio[..m]) { assert!((0..3).all(|a| c[a] >= 0.0 && c[a] < c[a + 3] && c[a + 3] <= 1.0), "{c:?}") }
        }
    }
}
