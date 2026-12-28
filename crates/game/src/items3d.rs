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
    if (MEAT0..MEAT0 + 2 * CUTS_N).contains(&id) { let n = id - MEAT0; return Some((steak((n % CUTS_N) as usize, n >= CUTS_N), false)) }
    if is_armor(id) { let n = id - ARMOR0; return Some((armor((n / 4) as usize, n % 4), false)) }
    let v = match id {
        rc_world::block::DUCK_MEAT => (steak(2, false), false),
        rc_world::block::COOKED_DUCK => (steak(2, true), false),
        MUTTON => (steak(5, false), false),
        COOKED_MUTTON => (steak(5, true), false),
        CAVY_MEAT => (steak(1, false), false),
        COOKED_CAVY => (steak(1, true), false),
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

/// Carne: fatia com capa de gordura (crua) ou marcas de grelha (assada). `cut` segue a ordem de `MEAT0`.
fn steak(cut: usize, done: bool) -> Vec<P> {
    let (w, h) = [(6.5, 4.5), (5.0, 5.0), (7.0, 3.5), (7.0, 2.5), (5.5, 3.5), (5.0, 6.0), (7.0, 3.0)][cut];
    let (mid, lo, top) = if done { (0x8A4A22FF, 0x5E3014FF, 0xA8622EFF) } else { (0xD0454AFF, 0x9C2C34FF, 0xF2E4D8FF) };
    let mut v = vec![(-w, 9.0 - h * 0.6, w, 9.0 + h * 0.6, 1.8, mid), (-w * 0.75, 9.0 - h, w * 0.75, 9.0 - h * 0.6, 1.5, lo), (-w * 0.75, 9.0 + h * 0.6, w * 0.75, 9.0 + h, 1.5, top)];
    // grelha na assada; veios de gordura na crua (o bacon, listrado, ganha mais)
    let mark = if done { 0x3C1C0AFF } else { 0xF2C8C0FF };
    for k in 0..if cut == 6 { 4 } else { 2 } {
        let x = -w * 0.6 + k as f32 * w * if cut == 6 { 0.36 } else { 0.9 };
        v.push((x, 9.0 - h * 0.45, x + 0.9, 9.0 + h * 0.45, 2.0, mark));
    }
    v
}

/// Armadura: `piece` = capacete, peitoral, calças, botas.
fn armor(material: usize, piece: u16) -> Vec<P> {
    let [hi, mid, lo, rim, gem] = [[0xEEF1F5FF, 0xC3C8D0FF, 0x8B929CFF, 0x565D68FF, 0xC0392BFF], [0xFFF2A0FF, 0xF4C430FF, 0xC28E14FF, 0x7E5608FF, 0x2F74D8FF],
                                  [0xD6FFF8FF, 0x4FE0D4FF, 0x25A89EFF, 0x14605CFF, 0xF4FFFFFF]][material];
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
    if id == rc_world::block::FISHING_ROD { return Some(vec![(-0.8, 0.0, 0.8, 7.0, 0.8, DARK), (-0.5, 7.0, 0.5, 19.0, 0.5, WOOD), (-0.2, 18.8, 4.0, 19.2, 0.2, 0xD8D8D8FF), (3.8, 9.0, 4.1, 19.0, 0.15, 0xD8D8D8FF), (3.2, 7.5, 4.7, 9.0, 0.7, 0xD8303AFF)]) }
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
