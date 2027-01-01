//! Itens como modelos 3D de caixas ("minecraftzados"). Unidades: pixels (16 = 1 bloco).
//! O modelo é desenhado em pé (cabo no eixo Y) e inclinado 45° para a diagonal do sprite,
//! assim as transformações de mão existentes continuam valendo.
use crate::mesh::shade;
use crate::model::cuboid;
use rc_gfx::{atlas, Batch};
use rc_world::block::*;

type V3 = [f32; 3];
/// (x0, y0, x1, y1, meia espessura, cor); x e z relativos ao eixo do cabo.
type P = (f32, f32, f32, f32, f32, u32);

const WOOD: u32 = 0x8A6432FF;
const DARK: u32 = 0x5A4019FF;
const WRAP: u32 = 0x4A2E22FF;

/// Materiais e comidas, centrados em (0, 9). `true` = na diagonal, como o sprite.
fn extras(id: u16) -> Option<(Vec<P>, bool)> {
    // lingote: base larga, topo estreito e um risco de brilho
    let ingot = |hi, mid, lo| vec![(-6.0, 5.5, 6.0, 7.5, 3.0, lo), (-5.4, 7.5, 5.4, 9.5, 2.6, mid), (-4.6, 9.5, 4.6, 11.0, 2.1, mid), (-3.6, 11.0, 1.0, 11.5, 1.2, hi)];
    // pedra/pelota: fatias que afinam para as pontas
    let lump = |hi, mid, lo| vec![(-2.5, 4.0, 2.5, 5.5, 2.0, lo), (-4.0, 5.5, 4.0, 7.5, 3.4, lo), (-4.8, 7.5, 4.8, 10.5, 4.0, mid), (-4.0, 10.5, 4.0, 12.5, 3.4, mid), (-2.5, 12.5, 2.5, 14.0, 2.0, hi)];
    if let Some((kind, done)) = meat_of(id) { return Some((meat(kind, done), false)) }
    if let Some((m, p)) = rc_world::block::armor_of(id) { return Some((armor(m, p as u16), false)) }
    let v = match id {
        // frango inteiro: corpo, peito e duas coxas com o osso de fora
        RAW_CHICKEN | COOKED_CHICKEN => {
            let (mid, lo, hi) = if id == COOKED_CHICKEN { (0xB5702CFF, 0x7A4218FF, 0xD49448FF) } else { (0xF0B8A0FF, 0xC8887AFF, 0xFCD8C4FF) };
            (vec![(-5.0, 5.0, 5.0, 11.0, 3.6, mid), (-4.0, 3.5, 4.0, 5.0, 3.0, lo), (-3.5, 11.0, 3.5, 12.5, 3.0, hi), (-7.0, 9.0, -4.0, 12.5, 2.0, lo), (4.0, 9.0, 7.0, 12.5, 2.0, lo), (-8.0, 12.0, -6.5, 14.5, 0.8, 0xF6F3E4FF), (6.5, 12.0, 8.0, 14.5, 0.8, 0xF6F3E4FF)], false)
        }
        WHEAT => {   // feixe amarrado com espigas
            let mut v = vec![(-2.4, 6.0, 2.4, 7.5, 1.4, 0x8A5A20FF)];
            for (k, x) in [-3.6f32, -1.2, 1.2, 3.6].into_iter().enumerate() {
                let y = if k == 1 || k == 2 { 13.0 } else { 11.0 };
                v.extend([(x * 0.45 - 0.35, 1.0, x * 0.45 + 0.35, 7.4, 0.35, 0xB89030FF), (x * 0.7 - 0.35, 7.5, x * 0.7 + 0.35, y, 0.35, 0xC8A038FF), (x - 1.0, y, x + 1.0, y + 4.0, 0.9, 0xE8C050FF), (x - 0.5, y + 4.0, x + 0.5, y + 5.0, 0.5, 0xF8DC80FF)]);
            }
            (v, false)
        }
        IRON_INGOT => (ingot(0xFFFFFFFF, 0xD8D8D8FF, 0x9A9A9AFF), false),
        GOLD_INGOT => (ingot(0xFFF6B0FF, 0xFCD23BFF, 0xC88A12FF), false),
        PAPER => (vec![(-5.0, 2.0, 5.0, 14.0, 0.3, 0xF6F6F0FF), (-3.0, 11.0, 3.0, 11.8, 0.4, 0xC8C8C0FF), (-3.0, 8.0, 3.0, 8.8, 0.4, 0xC8C8C0FF)], false),
        SUGAR => (lump(0xFFFFFFFF, 0xF0F4F8FF, 0xC8D0D8FF), false),
        BRICK_ITEM => (ingot(0xD08A70FF, 0xB05A44FF, 0x7E3A2CFF), false),
        COAL => (lump(0x5A5A5AFF, 0x2E2E2EFF, 0x181818FF), false),
        CHARCOAL => (lump(0x6B5848FF, 0x3A2E26FF, 0x1E1814FF), false),
        SNOWBALL => (lump(0xFFFFFFFF, 0xEEF6FAFF, 0xBCD0DCFF), false),
        CLAY_BALL => (lump(0xC4CAD6FF, 0xA0A7B6FF, 0x747B8AFF), false),
        POTATO => (lump(0xE0C478FF, 0xC9A455FF, 0x98763AFF), false),
        DIAMOND => (vec![(-0.8, 2.0, 0.8, 4.0, 0.8, 0x21A596FF), (-2.4, 4.0, 2.4, 6.0, 1.8, 0x21A596FF), (-4.0, 6.0, 4.0, 8.0, 2.8, 0x4AEDD9FF), (-5.6, 8.0, 5.6, 11.0, 3.6, 0x4AEDD9FF), (-4.0, 11.0, 4.0, 13.0, 2.6, 0x8FF7EAFF), (-2.5, 13.0, 1.0, 14.0, 1.6, 0xE8FFFCFF)], false),
        BREAD => (vec![(-7.0, 6.0, 7.0, 10.0, 2.8, 0xA8742CFF), (-6.0, 10.0, 6.0, 11.5, 2.4, 0xC8913CFF), (-4.5, 11.5, -2.5, 12.2, 2.5, 0xE8C070FF), (-1.0, 11.5, 1.0, 12.2, 2.5, 0xE8C070FF), (2.5, 11.5, 4.5, 12.2, 2.5, 0xE8C070FF)], true),
        BONE => (vec![(-1.0, 3.0, 1.0, 15.0, 1.0, 0xE8E4D0FF), (-2.6, 1.0, -0.2, 3.6, 1.4, 0xF6F3E4FF), (0.2, 1.0, 2.6, 3.6, 1.4, 0xD6D1BAFF), (-2.6, 14.4, -0.2, 17.0, 1.4, 0xF6F3E4FF), (0.2, 14.4, 2.6, 17.0, 1.4, 0xD6D1BAFF)], true),
        FEATHER => (vec![(-0.35, 0.0, 0.35, 16.0, 0.35, 0xB8B8B8FF), (-2.4, 4.0, -0.35, 7.0, 0.25, 0xD0D0D0FF), (-3.8, 7.0, -0.35, 14.0, 0.25, 0xF4F4F4FF), (0.35, 5.0, 2.4, 8.0, 0.25, 0xC4C4C4FF), (0.35, 8.0, 3.8, 15.0, 0.25, 0xE2E2E2FF), (-1.6, 14.0, -0.35, 16.0, 0.2, 0xFFFFFFFF), (0.35, 15.0, 1.4, 17.0, 0.2, 0xFFFFFFFF)], true),
        CARROT => (vec![(-0.6, 1.0, 0.6, 4.0, 0.6, 0xC8641AFF), (-1.4, 4.0, 1.4, 8.0, 1.4, 0xE87A20FF), (-2.2, 8.0, 2.2, 13.0, 2.2, 0xF58C2AFF), (-2.3, 9.5, -0.5, 10.0, 2.3, 0xC8641AFF), (-2.0, 13.0, -0.6, 17.0, 0.6, 0x4C9A2AFF), (-0.4, 13.0, 0.6, 18.0, 0.5, 0x66B83AFF), (0.8, 13.0, 2.0, 16.0, 0.6, 0x3E8022FF)], true),
        BEETROOT => (vec![(-0.4, 0.5, 0.4, 3.0, 0.4, 0x8A1E32FF), (-2.0, 3.0, 2.0, 5.0, 2.0, 0x8A1E32FF), (-3.8, 5.0, 3.8, 10.0, 3.4, 0xA8283EFF), (-2.6, 10.0, 2.6, 11.5, 2.4, 0xC0405AFF), (-2.4, 11.5, -1.0, 16.0, 0.5, 0x3E8022FF), (-0.5, 11.5, 0.5, 17.0, 0.5, 0xC0405AFF), (1.0, 11.5, 2.6, 15.5, 0.5, 0x4C9A2AFF)], true),
        FLINT => (vec![(-1.5, 3.5, 1.0, 5.5, 1.0, 0x222228FF), (-3.5, 5.5, 3.0, 8.0, 2.0, 0x2E2E36FF), (-5.0, 8.0, 4.5, 11.0, 2.4, 0x44444EFF), (-3.0, 11.0, 4.0, 13.0, 1.8, 0x55555FFF), (0.0, 13.0, 2.5, 14.5, 1.0, 0x80808CFF), (-4.0, 9.0, -1.5, 10.0, 2.6, 0x8A8A96FF)], false),
        // fuzil em C de aço + lasca de pederneira
        FLINT_STEEL => (vec![(-6.0, 7.0, -3.8, 15.0, 1.1, 0xB8BAC4FF), (-3.8, 13.0, 3.0, 15.0, 1.1, 0xE8EAF2FF), (-3.8, 7.0, -1.0, 9.0, 1.1, 0x80828CFF), (1.0, 11.0, 3.0, 13.0, 1.1, 0x9A9CA6FF),
            (0.0, 2.0, 3.0, 4.0, 1.0, 0x222228FF), (0.5, 4.0, 5.0, 7.0, 1.7, 0x34343CFF), (2.5, 7.0, 5.0, 9.0, 1.2, 0x5E5E6AFF)], false),
        _ => return None,
    };
    Some(v)
}

/// Qual carne é o item (os 7 cortes de `MEAT0` e depois as demais) e se está assada. O frango tem modelo próprio.
fn meat_of(id: u16) -> Option<(u16, bool)> {
    use rc_world::block::*;
    if (MEAT0..MEAT0 + 2 * CUTS_N).contains(&id) { let n = id - MEAT0; return Some((n % CUTS_N, n >= CUTS_N)) }
    [(DUCK_MEAT, COOKED_DUCK), (MUTTON, COOKED_MUTTON), (CAVY_MEAT, COOKED_CAVY), (HORSE_MEAT, COOKED_HORSE), (RAW_FISH, COOKED_FISH)]
        .iter().enumerate().find_map(|(k, &(raw, done))| (id == raw || id == done).then_some((CUTS_N + k as u16, id == done)))
        .or((id == ROTTEN).then_some((CUTS_N + 5, false)))
}

/// Cada carne com o seu formato; crua e assada mudam as cores.
fn meat(kind: u16, done: bool) -> Vec<P> {
    let pick = |raw: u32, cooked: u32| if done { cooked } else { raw };
    let (mid, lo, hi) = (pick(0xD0454AFF, 0x8A4A22FF), pick(0x9C2C34FF, 0x5E3014FF), pick(0xE4686AFF, 0xA8622EFF));
    let fat = pick(0xF6E6D8FF, 0xD89A48FF);
    let mark = pick(0xF2C0B8FF, 0x3C1C0AFF);   // veio de gordura / marca de grelha
    let (bone, knob) = (0xEFE9D4FF, 0xD6CFB4FF);
    match kind {
        // picanha: cunha triangular com a capa grossa de gordura
        0 => vec![(-7.5, 10.0, 6.5, 12.8, 2.6, fat), (-6.5, 7.8, 5.5, 10.0, 2.2, mid), (-4.5, 5.8, 3.5, 7.8, 2.0, mid), (-2.5, 4.2, 1.5, 5.8, 1.7, lo),
                  (-4.0, 8.4, -2.8, 9.6, 2.35, mark), (1.0, 6.4, 2.2, 7.4, 2.15, mark)],
        // alcatra: bife alto e arredondado, marmorizado
        1 => vec![(-5.5, 6.0, 5.5, 12.0, 2.6, mid), (-4.0, 4.5, 4.0, 6.0, 2.3, lo), (-4.0, 12.0, 4.0, 13.5, 2.3, hi), (5.5, 7.0, 6.8, 11.0, 2.0, fat),
                  (-3.6, 9.6, -0.6, 10.5, 2.75, mark), (0.4, 7.2, 3.4, 8.1, 2.75, mark), (-1.0, 8.4, 0.4, 9.4, 2.8, mark)],
        // costela: quatro ossos atravessando a manta
        2 => { let mut v = vec![(-7.5, 6.0, 7.5, 12.0, 1.6, mid), (-7.0, 12.0, 7.0, 13.0, 1.3, fat)];
            for k in 0..4 { let x = -6.0 + k as f32 * 3.5; v.extend([(x, 3.5, x + 1.5, 15.0, 2.2, bone), (x - 0.3, 2.5, x + 1.8, 3.5, 2.4, knob)]) }
            v }
        // fraldinha: manta comprida e fina, com as fibras à mostra
        3 => { let mut v = vec![(-8.0, 6.5, 8.0, 11.0, 1.0, mid), (-6.0, 11.0, 5.0, 12.0, 0.8, hi), (-5.0, 5.5, 7.0, 6.5, 0.8, lo)];
            for k in 0..5 { let x = -6.6 + k as f32 * 3.0; v.extend([(x, 7.0, x + 0.7, 9.0, 1.2, mark), (x + 0.7, 9.0, x + 1.4, 10.6, 1.25, mark)]) }
            v }
        // lombo: rolo amarrado com barbante
        4 => { let cord = pick(0xF4EFD8FF, 0xC8B078FF);
            let mut v = vec![(-6.5, 6.5, 6.5, 11.5, 3.0, mid), (-6.2, 5.5, 6.2, 12.5, 2.0, hi), (-7.2, 7.2, -6.5, 10.8, 2.2, fat), (6.5, 7.2, 7.2, 10.8, 2.2, fat), (7.2, 8.2, 7.7, 9.8, 1.0, lo)];
            for x in [-4.0f32, -0.4, 3.2] { v.push((x, 5.2, x + 0.7, 12.8, 3.2, cord)) }
            v }
        // pernil: coxa grande que afina até o osso
        5 => vec![(-7.0, 4.5, 1.0, 12.5, 3.6, mid), (-6.0, 3.5, 0.0, 4.5, 2.8, lo), (-6.0, 12.5, 0.0, 13.5, 2.8, fat), (-8.0, 6.0, -7.0, 11.0, 2.6, hi),
                  (1.0, 7.0, 3.5, 11.5, 2.4, mid), (3.5, 8.0, 5.0, 11.0, 1.6, lo), (5.0, 8.8, 7.6, 10.2, 0.8, bone), (7.0, 10.0, 8.6, 11.4, 1.0, knob), (7.0, 7.6, 8.6, 9.0, 1.0, knob)],
        // bacon: duas tiras onduladas, listradas de gordura
        6 => { let mut v = vec![];
            for (y, dx) in [(5.0f32, -0.5f32), (10.0, 0.5)] { for k in 0..5 {
                let (x, up) = (-7.5 + dx + k as f32 * 3.0, if k % 2 == 0 { 0.0 } else { 1.0 });
                let z = if k % 2 == 0 { 0.6 } else { 0.9 };
                v.extend([(x, y + up, x + 3.0, y + up + 1.4, z, mid), (x, y + up + 1.4, x + 3.0, y + up + 2.4, z, fat), (x, y + up + 2.4, x + 3.0, y + up + 3.4, z, lo)]);
            } }
            v }
        // pato: peito com a pele riscada em losangos
        7 => { let skin = pick(0xF2CC90FF, 0xB86A22FF);
            let mut v = vec![(-6.0, 6.0, 5.0, 9.0, 2.6, pick(0xA8303AFF, 0x6E341CFF)), (-6.5, 9.0, 5.5, 12.0, 2.9, skin), (5.5, 9.5, 7.5, 11.0, 1.8, skin), (-4.5, 4.8, 3.0, 6.0, 2.0, lo)];
            for k in 0..3 { let x = -4.6 + k as f32 * 3.2; v.extend([(x, 9.4, x + 0.8, 10.6, 3.1, fat), (x + 0.8, 10.6, x + 1.6, 11.6, 3.15, fat)]) }
            v }
        // carneiro: chuleta redonda com o osso curvo saindo por cima
        8 => vec![(-5.5, 3.5, 2.5, 9.5, 2.0, mid), (-4.5, 2.5, 1.5, 3.5, 1.7, fat), (-6.5, 4.5, -5.5, 8.5, 1.6, fat), (-3.0, 5.0, 0.0, 8.0, 2.25, lo),
                  (0.5, 9.5, 2.5, 12.5, 1.0, bone), (2.0, 12.0, 4.0, 14.5, 0.9, bone), (3.5, 14.0, 6.0, 16.0, 0.8, knob)],
        // porquinho-da-índia: inteiro no espeto, com as quatro patinhas
        9 => { let skin = pick(0xE8A89AFF, 0xA85C24FF);
            let mut v = vec![(-9.0, 8.6, 9.0, 9.4, 0.4, 0x8A6432FF), (-5.0, 6.8, 3.0, 11.2, 2.4, skin), (-4.0, 11.2, 2.0, 12.0, 1.8, hi), (3.0, 7.6, 6.0, 10.6, 1.8, skin), (6.0, 8.2, 7.2, 9.8, 1.0, lo), (3.6, 10.6, 4.8, 11.8, 2.0, lo)];
            for x in [-4.4f32, 1.2] { v.extend([(x, 4.6, x + 1.4, 6.8, 2.0, mid), (x + 0.2, 3.6, x + 1.8, 4.6, 2.1, lo)]) }
            v }
        // cavalo: bife escuro e grande com osso em T
        10 => { let (deep, edge) = (pick(0x8E1F2CFF, 0x5A2A14FF), pick(0x6A1420FF, 0x3A1A0CFF));
            vec![(-7.0, 5.0, 7.0, 12.0, 1.8, deep), (-6.0, 3.8, 4.0, 5.0, 1.5, edge), (-5.0, 12.0, 6.0, 13.4, 1.5, edge), (7.0, 6.0, 8.0, 11.0, 1.3, edge),
                 (-4.5, 10.0, 4.5, 11.2, 2.1, bone), (-0.7, 5.6, 0.7, 10.0, 2.2, bone), (-5.4, 9.7, -4.5, 11.5, 2.3, knob), (4.5, 9.7, 5.4, 11.5, 2.3, knob)] }
        // peixe inteiro: cabeça, rabo bifurcado, barbatanas e olho
        11 => { let (back, belly, fin) = (pick(0x5A86A8FF, 0x9A5A20FF), pick(0xC8DCE4FF, 0xD8A050FF), pick(0x3A5870FF, 0x5E3414FF));
            vec![(-4.0, 9.0, 4.0, 11.8, 1.6, back), (-3.6, 6.4, 3.6, 9.0, 1.5, belly), (4.0, 7.4, 6.2, 11.0, 1.2, back), (6.2, 8.2, 7.6, 10.0, 0.8, belly),
                 (4.6, 9.4, 5.6, 10.4, 1.4, 0x101418FF), (-5.8, 8.0, -4.0, 10.6, 0.9, back), (-7.8, 10.2, -5.8, 12.6, 0.5, fin), (-7.8, 6.0, -5.8, 8.4, 0.5, fin),
                 (-6.6, 8.4, -5.8, 10.2, 0.55, fin), (-2.0, 11.8, 2.0, 13.4, 0.4, fin), (-0.5, 5.2, 2.0, 6.4, 0.4, fin), (-0.5, 7.6, 1.5, 8.6, 1.9, fin)] }
        // carne podre: naco disforme, esverdeado, com o osso exposto
        _ => vec![(-5.0, 6.0, 3.0, 11.0, 2.4, 0x8A5A3AFF), (-6.5, 4.5, -1.0, 8.0, 2.0, 0x6E7A34FF), (0.0, 8.0, 5.5, 13.0, 2.0, 0x7A3A30FF), (-3.0, 11.0, 0.0, 12.4, 1.4, 0x8E9A44FF),
                  (1.0, 4.0, 3.5, 6.0, 1.2, 0x5A3A24FF), (5.5, 11.0, 7.5, 12.4, 0.7, bone), (6.8, 12.4, 8.4, 14.0, 0.9, knob), (-2.0, 8.6, 0.0, 10.2, 2.7, 0x4E5A24FF)],
    }
}

/// Armadura: `piece` = capacete, peitoral, calças, botas.
fn armor(material: usize, piece: u16) -> Vec<P> {
    let [hi, mid, lo, rim, gem] = [[0xEEF1F5FF, 0xC3C8D0FF, 0x8B929CFF, 0x565D68FF, 0xC0392BFF], [0xFFF2A0FF, 0xF4C430FF, 0xC28E14FF, 0x7E5608FF, 0x2F74D8FF],
                                  [0xD6FFF8FF, 0x4FE0D4FF, 0x25A89EFF, 0x14605CFF, 0xF4FFFFFF],
                                  [0xC07A3CFF, 0xA0622CFF, 0x7A4820FF, 0x4E2C14FF, 0xE0C090FF]][material];
    match piece {
        // capacete: crista, cúpula, friso, protetor de nariz e faces
        0 => vec![(-1.0, 14.0, 1.0, 16.0, 2.0, gem), (-4.0, 13.0, 4.0, 14.0, 3.2, hi), (-5.5, 10.0, 5.5, 13.0, 4.0, mid), (-5.8, 9.0, 5.8, 10.0, 4.4, rim),
                  (-5.5, 3.0, -3.0, 9.0, 4.0, mid), (3.0, 3.0, 5.5, 9.0, 4.0, mid), (-0.6, 5.0, 0.6, 9.0, 4.3, hi), (-5.5, 2.0, -3.0, 3.0, 4.2, rim), (3.0, 2.0, 5.5, 3.0, 4.2, rim)],
        // peitoral: ombreiras em degraus, placas e joia
        1 => vec![(-8.5, 13.0, -4.5, 15.0, 3.4, hi), (-8.0, 10.5, -4.5, 13.0, 3.0, mid), (-8.0, 9.5, -4.5, 10.5, 3.2, rim), (4.5, 13.0, 8.5, 15.0, 3.4, hi), (4.5, 10.5, 8.0, 13.0, 3.0, mid), (4.5, 9.5, 8.0, 10.5, 3.2, rim),
                  (-4.5, 12.0, -1.8, 15.0, 2.6, mid), (1.8, 12.0, 4.5, 15.0, 2.6, mid), (-4.5, 8.0, -1.2, 12.0, 2.8, hi), (1.2, 8.0, 4.5, 12.0, 2.8, hi), (-1.2, 8.0, 1.2, 10.4, 3.4, gem), (-1.2, 10.4, 1.2, 12.0, 3.0, rim),
                  (-4.5, 4.0, 4.5, 8.0, 2.5, mid), (-4.5, 3.0, 4.5, 4.0, 2.9, rim), (-4.5, 1.0, 4.5, 3.0, 2.4, lo)],
        // calças: cinto com fivela, coxas, joelheiras e canelas
        2 => vec![(-5.0, 13.5, -1.0, 15.5, 2.6, rim), (-1.0, 13.0, 1.0, 15.5, 3.2, gem), (1.0, 13.5, 5.0, 15.5, 2.6, rim), (-5.0, 10.0, 5.0, 13.0, 2.4, mid),
                  (-5.0, 7.0, -1.0, 10.0, 2.4, mid), (1.0, 7.0, 5.0, 10.0, 2.4, mid), (-5.2, 5.0, -0.8, 7.0, 3.2, hi), (0.8, 5.0, 5.2, 7.0, 3.2, hi),
                  (-5.0, 1.0, -1.0, 5.0, 2.4, mid), (1.0, 1.0, 5.0, 5.0, 2.4, mid), (-5.1, 0.0, -0.9, 1.0, 2.8, rim), (0.9, 0.0, 5.1, 1.0, 2.8, rim)],
        // botas: cano, friso, biqueira e sola
        _ => vec![(-6.5, 11.0, -1.3, 12.5, 2.8, gem), (1.3, 11.0, 6.5, 12.5, 2.8, gem), (-6.2, 6.0, -1.5, 11.0, 2.4, mid), (1.5, 6.0, 6.2, 11.0, 2.4, mid),
                  (-7.6, 3.5, -1.5, 6.0, 3.4, hi), (1.5, 3.5, 7.6, 6.0, 3.4, hi), (-7.8, 2.3, -1.3, 3.5, 3.6, rim), (1.3, 2.3, 7.8, 3.5, 3.6, rim)],
    }
}

/// Modelos que não enchem o quadro (o ícone da interface usa margem).
pub(crate) fn compact(id: u16) -> bool { is_bazooka(id) || extras(id).is_some() }

fn is_bazooka(id: u16) -> bool { id == BAZOOKA || id == MEGA_BAZOOKA }

/// Bazuca em caixas: +x = boca, +y = cima, em px. O mesmo modelo vai na mão, no inventário e no chão.
pub(crate) fn bazooka(b: &mut Batch, tf: &dyn Fn(V3) -> V3, id: u16, lvl_of: &dyn Fn(usize, V3) -> usize) {
    let mega = id == MEGA_BAZOOKA;
    let (body, ring, tip) = if mega { (0x606870FF, 0xE8C020FF, 0xFFD820FF) } else { (0x56703CFF, 0x2C3A22FF, 0xFF7010FF) };
    const DARK: u32 = 0x202428FF;
    let fat = if mega { 1.3 } else { 1.0 };
    // (x0, x1, y0, y1, meia largura, cor)
    for (x0, x1, y0, y1, z, c) in [
        (-9.0, 7.0, -2.0, 2.0, 2.0, body), (-8.8, 6.8, -2.5, 2.5, 1.2, body), (-8.6, 6.6, -1.2, 1.2, 2.5, body),   // tubo arredondado
        (7.0, 9.0, -3.0, 3.0, 3.0, DARK), (-11.0, -9.0, -3.2, 3.2, 3.2, DARK),                                     // boca e escape
        (-5.0, -3.8, -2.8, 2.8, 2.8, ring), (3.0, 4.2, -2.8, 2.8, 2.8, ring),                                      // cintas
        (9.0, 11.0, -1.8, 1.8, 1.8, tip), (11.0, 12.5, -1.0, 1.0, 1.0, tip),                                       // ogiva
        (-1.0, 1.0, -6.5, -2.4, 0.8, DARK), (1.0, 2.2, -4.2, -3.6, 0.4, DARK), (4.0, 5.6, -5.8, -2.4, 0.8, DARK),  // cabo, gatilho, apoio
        (-1.0, 3.0, 2.8, 4.2, 0.7, DARK), (-0.2, 0.6, 2.4, 2.8, 0.4, DARK), (3.0, 3.4, 3.0, 4.0, 0.5, 0x60D0FFFF), // luneta
    ] {
        cuboid(b, [x0, y0 * fat, -z * fat], [x1, y1 * fat, z * fat], tf, &|i, n| Some((shade(c, atlas::LEVELS[lvl_of(i, n)]), 0)));
    }
}

/// Peças do item, ou None se ainda não tem modelo (continua como sprite).
fn parts(id: u16) -> Option<Vec<P>> {
    if is_enchanted(id) {   // o mesmo modelo, com o brilho roxo do encantamento
        return parts(base_tool(id)).map(|v| v.into_iter().map(|p| (p.0, p.1, p.2, p.3, p.4, ((p.5 >> 1 & 0x7F7F_7F00) + 0x5830_7F00) | 0xFF)).collect());
    }
    if id == rc_world::block::FISHING_ROD {
        const GOLD: u32 = 0xFCD23BFF; const CORK: u32 = 0xC9955CFF; const RED: u32 = 0xE0303AFF; const LINE: u32 = 0xD8E4ECFF; const STEEL: u32 = 0xB8C0CCFF;
        return Some(vec![
            (-1.15, -1.0, 1.15, 0.0, 1.15, GOLD), (-0.9, 0.0, 0.9, 5.0, 0.9, CORK), (-1.0, 1.4, 1.0, 1.9, 1.0, 0x8A5A30FF), (-1.0, 3.2, 1.0, 3.7, 1.0, 0x8A5A30FF),   // cabo de cortiça
            (-1.05, 5.0, 1.05, 6.0, 1.05, GOLD), (1.05, 5.2, 1.6, 5.8, 0.3, 0x40444CFF), (1.6, 4.0, 3.6, 6.6, 0.8, STEEL), (2.1, 4.5, 3.1, 6.1, 0.95, LINE), (3.6, 4.9, 4.4, 5.5, 0.45, RED),   // molinete
            (-0.55, 6.0, 0.55, 12.0, 0.55, 0x245A9CFF), (-0.42, 12.0, 0.42, 16.5, 0.42, 0x2F74C0FF), (-0.3, 16.5, 0.3, 20.0, 0.3, 0x3A8AD8FF),   // haste afinando
            (-0.7, 8.0, 0.7, 8.5, 0.7, GOLD), (-0.65, 11.6, 0.65, 12.1, 0.65, GOLD), (-0.5, 16.2, 0.5, 16.7, 0.5, GOLD), (-0.4, 20.0, 0.4, 20.6, 0.4, RED),
            (0.4, 20.1, 4.0, 20.4, 0.12, LINE), (3.7, 11.0, 4.0, 20.1, 0.1, LINE), (3.1, 9.6, 4.6, 11.0, 0.7, 0xF4F4F4FF), (3.2, 8.4, 4.5, 9.6, 0.62, RED), (3.7, 7.4, 4.0, 8.4, 0.1, STEEL),   // linha, boia, anzol
        ])
    }
    if id == STICK { return Some(vec![(-0.8, 0.0, 0.8, 7.0, 0.8, WOOD), (-0.6, 7.0, 1.0, 14.0, 0.7, DARK), (0.8, 9.0, 1.8, 10.2, 0.5, WOOD)]) }
    if !(ITEM0..CHICKEN_EGG).contains(&id) && !is_hammer(id) { return None }
    // o martelo entra como um 6º tipo, com as cores do seu material
    let (m, t) = if is_hammer(id) { ((id - HAMMER0) as usize, 5) } else { (((id - ITEM0) / 5) as usize, (id - ITEM0) % 5) };
    // (brilho, médio, sombra): madeira, pedra, ferro, ouro, diamante
    let [hi, mid, lo] = [[0xB8945FFF, 0x987849FF, 0x6B5130FF], [0xA9A9A9FF, 0x858585FF, 0x626262FF], [0xF2F2F2FF, 0xC8C8C8FF, 0x8C8C8CFF],
                         [0xFFF08AFF, 0xFCD23BFF, 0xC88A12FF], [0xC8FFF6FF, 0x4AEDD9FF, 0x21A596FF]][m];
    // cabo com empunhadura enrolada em tiras e ponteira
    let mut v = vec![(-0.8, -0.5, 0.8, 13.0, 0.8, WOOD), (-1.0, -1.0, 1.0, 0.0, 1.0, DARK)];
    for k in 0..3 { let y = 0.8 + k as f32 * 1.3; v.push((-0.95, y, 0.95, y + 0.8, 0.95, WRAP)) }
    match t {
        0 => { // espada: pomo, punho, guarda, lâmina com vinco central e ponta afinada
            v = vec![(-1.3, -1.5, 1.3, 0.5, 1.1, lo), (-0.7, 0.5, 0.7, 4.0, 0.7, WRAP), (-0.85, 1.4, 0.85, 2.0, 0.85, DARK), (-0.85, 2.8, 0.85, 3.4, 0.85, DARK),
                     (-3.6, 4.0, 3.6, 5.3, 1.0, lo), (-4.4, 3.7, -3.4, 5.9, 1.1, mid), (3.4, 3.7, 4.4, 5.9, 1.1, mid),
                     (-1.5, 5.3, 1.5, 17.0, 0.4, mid), (-1.6, 5.25, -0.9, 16.9, 0.5, hi), (0.9, 5.25, 1.6, 16.9, 0.5, hi),
                     (-0.35, 5.2, 0.35, 15.0, 0.65, lo), (-1.0, 17.0, 1.0, 18.3, 0.35, mid), (-0.5, 18.3, 0.5, 19.4, 0.25, hi)];
        }
        1 => v.extend([ // picareta: olho no centro e duas pontas curvadas para baixo
            (-1.6, 11.6, 1.6, 14.8, 1.3, mid), (-0.8, 14.8, 0.8, 15.3, 0.8, hi),
            (-4.2, 12.4, -1.6, 14.6, 0.9, mid), (-6.2, 11.5, -4.2, 13.6, 0.75, mid), (-7.6, 10.0, -6.2, 12.2, 0.55, lo), (-8.4, 8.6, -7.6, 10.6, 0.35, hi),
            (1.6, 12.4, 4.2, 14.6, 0.9, mid), (4.2, 11.5, 6.2, 13.6, 0.75, mid), (6.2, 10.0, 7.6, 12.2, 0.55, lo), (7.6, 8.6, 8.4, 10.6, 0.35, hi)]),
        2 => v.extend([ // machado: olho, nuca chata, face que abre em leque até o fio
            (-1.4, 10.0, 1.4, 14.4, 1.3, mid), (1.4, 10.6, 2.8, 13.8, 1.1, lo),
            (-3.4, 9.8, -1.4, 14.4, 0.9, mid), (-5.0, 8.4, -3.4, 15.2, 0.65, mid), (-6.0, 7.4, -5.0, 15.6, 0.4, hi), (-6.6, 8.4, -6.0, 14.8, 0.2, hi)]),
        3 => v.extend([ // pá: colar, lâmina larga com nervura e ponta arredondada
            (-1.2, 11.0, 1.2, 13.4, 1.2, lo), (-3.0, 13.4, 3.0, 18.0, 0.45, mid), (-2.3, 18.0, 2.3, 19.0, 0.4, mid), (-1.3, 19.0, 1.3, 19.7, 0.35, hi),
            (-3.3, 13.5, -2.6, 17.6, 0.7, hi), (2.6, 13.5, 3.3, 17.6, 0.7, hi), (-0.5, 13.5, 0.5, 17.0, 0.75, lo)]),
        5 => v.extend([ // martelo: olho e um bloco grosso com as duas faces reforçadas
            (-1.4, 10.6, 1.4, 15.8, 1.7, lo), (-4.6, 10.8, -1.4, 15.6, 2.4, mid), (1.4, 10.8, 4.6, 15.6, 2.4, mid),
            (-6.4, 10.0, -4.6, 16.4, 3.0, lo), (4.6, 10.0, 6.4, 16.4, 3.0, lo), (-7.0, 10.8, -6.4, 15.6, 2.4, hi), (6.4, 10.8, 7.0, 15.6, 2.4, hi),
            (-4.2, 15.6, 4.2, 16.0, 1.4, hi)]),
        _ => v.extend([ // enxada: olho, pescoço e lâmina virada para baixo
            (-1.3, 11.8, 1.3, 14.4, 1.2, lo), (-4.6, 12.6, -1.3, 14.0, 0.8, mid),
            (-6.2, 11.8, -4.6, 14.2, 1.6, mid), (-7.0, 9.2, -5.6, 12.2, 1.8, mid), (-7.4, 8.4, -6.2, 9.2, 1.9, hi)]),
    }
    Some(v)
}

/// Item sem modelo próprio: o desenho 2D vira uma placa de cubinhos (cada trecho de mesma cor é uma caixa).
fn extruded(id: u16) -> Option<Vec<P>> {
    if !is_item(id) { return None }
    let px = crate::hud::sprite(id);
    let mut v = vec![];
    for y in 0..16 {
        let mut x = 0;
        while x < 16 {
            let c = px[y * 16 + x];
            let start = x;
            while x < 16 && px[y * 16 + x] == c { x += 1 }
            if c != 0 { let top = 17.0 - y as f32; v.push((start as f32 - 8.0, top - 1.0, x as f32 - 8.0, top, 0.8, c)) }
        }
    }
    (!v.is_empty()).then_some(v)
}

thread_local! {
    static CAST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TIP: std::cell::Cell<Option<V3>> = const { std::cell::Cell::new(None) };
}
/// Antes de montar o corpo do jogador local: com a linha lançada, a vara vai sem a boia pendurada. Zera a ponta.
pub(crate) fn rod_begin(cast: bool) { CAST.set(cast); TIP.set(None) }
/// Depois de montar: ponta da vara no mundo (onde a linha se prende).
/// A ponta acompanha o que o corpo sofre depois de montado (inclinação, passada, câmera).
pub(crate) fn rod_move(f: impl Fn(V3) -> V3) { if let Some(t) = TIP.get() { TIP.set(Some(f(t))) } }
pub(crate) fn rod_end() -> Option<V3> { CAST.set(false); TIP.take() }

/// Jeito de segurar: `Some(true)` = ferramenta (pelo cabo), `Some(false)` = objeto (comida, armadura, gema...), `None` = bloco/planta.
pub(crate) fn grip(id: u16) -> Option<bool> {
    if crate::model::is_tool(id) || id == STICK || id == rc_world::block::FISHING_ROD { return Some(true) }
    (extras(id).is_some() || extruded(id).is_some()).then_some(false)
}

/// Desenha o item no espaço 0..1 do bloco (o mesmo do sprite). `false` = sem modelo.
pub(crate) fn draw(b: &mut Batch, tf: &dyn Fn(V3) -> V3, id: u16, lvl_of: &dyn Fn(usize, V3) -> usize) -> bool {
    if is_bazooka(id) {   // na diagonal, como um sprite
        const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
        bazooka(b, &|q| { let (x, y) = (q[0] - 0.7, q[1] + 1.0); tf([(8.0 + (x - y) * S) / 16.0, (8.0 + (x + y) * S) / 16.0, 0.5 + q[2] / 16.0]) }, id, lvl_of);
        return true
    }
    let Some((v, diagonal)) = extras(id).or_else(|| parts(id).map(|v| (v, true))).or_else(|| extruded(id).map(|v| (v, false))) else { return false };
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    // eixo do cabo: centro do sprite, girado -45° em Z; y 9 do modelo cai no meio
    let tilt = |q: V3| { let (x, y) = (q[0], q[1] - 9.0); let (x, y) = if diagonal { ((x + y) * S, (y - x) * S) } else { (x, y) };
        tf([(8.0 + x) / 16.0, (8.0 + y) / 16.0, 0.5 + q[2] / 16.0]) };
    let mut v = v;
    if id == rc_world::block::FISHING_ROD {
        TIP.set(Some(tilt([0.0, 20.6, 0.0])));
        if CAST.get() { v.truncate(v.len() - 5) }   // tira linha solta, boia e anzol (as 5 últimas peças)
    }
    for (x0, y0, x1, y1, z, c) in v {
        cuboid(b, [x0, y0, -z], [x1, y1, z], &tilt, &|i, n| Some((shade(c, atlas::LEVELS[lvl_of(i, n)]), 0)));
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Nenhuma peça engolida por outra, solta no ar ou com face disputando o z-buffer com cor diferente.
    #[test]
    fn itens_3d_sem_peca_escondida_solta_ou_piscando() {
        for id in 0..2000u16 {
            let Some((v, _)) = extras(id).or_else(|| parts(id).map(|v| (v, true))) else { continue };
            let bx: Vec<([f32; 3], [f32; 3], u32)> = v.iter().map(|&(a, b, c, d, z, col)| ([a, b, -z], [c, d, z], col)).collect();
            let ov = |i: usize, j: usize, k: usize| bx[i].1[k].min(bx[j].1[k]) - bx[i].0[k].max(bx[j].0[k]);
            for i in 0..bx.len() {
                assert!(!(0..bx.len()).any(|j| j != i && (0..3).all(|k| bx[j].0[k] <= bx[i].0[k] && bx[j].1[k] >= bx[i].1[k])), "item {id}: peça {i} escondida");
                assert!((0..bx.len()).any(|j| j != i && (0..3).all(|k| ov(i, j, k) > -1e-3)), "item {id}: peça {i} solta");
                for j in i + 1..bx.len() { for a in 0..3 { for max in [false, true] {
                    let p = |n: usize| if max { bx[n].1[a] } else { bx[n].0[a] };
                    let clash = (p(i) - p(j)).abs() < 1e-4 && bx[i].2 != bx[j].2 && ov(i, j, (a + 1) % 3) > 1e-3 && ov(i, j, (a + 2) % 3) > 1e-3;
                    assert!(!clash, "item {id}: peças {i} e {j} no mesmo plano");
                } } }
            }
        }
    }
}
