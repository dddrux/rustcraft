//! Itens como modelos 3D de caixas ("minecraftzados"). Unidades: pixels (16 = 1 bloco).
//! O modelo é desenhado em pé (cabo no eixo Y) e inclinado 45° para a diagonal do sprite,
//! assim as transformações de mão existentes continuam valendo.
use crate::mesh::shade;
use crate::model::cuboid;
use rc_gfx::{atlas, Batch};
use rc_world::block::{CHICKEN_EGG, ITEM0, STICK};

type V3 = [f32; 3];
/// (x0, y0, x1, y1, meia espessura, cor); x e z relativos ao eixo do cabo.
type P = (f32, f32, f32, f32, f32, u32);

const WOOD: u32 = 0x8A6432FF;
const DARK: u32 = 0x5A4019FF;
const WRAP: u32 = 0x4A2E22FF;

/// Peças do item, ou None se ainda não tem modelo (continua como sprite).
fn parts(id: u16) -> Option<Vec<P>> {
    if id == STICK { return Some(vec![(-0.8, 0.0, 0.8, 7.0, 0.8, WOOD), (-0.6, 7.0, 1.0, 14.0, 0.7, DARK), (0.8, 9.0, 1.8, 10.2, 0.5, WOOD)]) }
    if !(ITEM0..CHICKEN_EGG).contains(&id) { return None }
    let (m, t) = (((id - ITEM0) / 5) as usize, (id - ITEM0) % 5);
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
                     (-1.5, 5.3, 1.5, 17.0, 0.4, mid), (-1.5, 5.3, -0.9, 17.0, 0.25, hi), (0.9, 5.3, 1.5, 17.0, 0.25, hi),
                     (-0.35, 5.3, 0.35, 15.0, 0.65, lo), (-1.0, 17.0, 1.0, 18.3, 0.35, mid), (-0.5, 18.3, 0.5, 19.4, 0.25, hi)];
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
            (-3.3, 13.4, -2.6, 17.6, 0.7, hi), (2.6, 13.4, 3.3, 17.6, 0.7, hi), (-0.5, 13.4, 0.5, 17.0, 0.75, lo)]),
        _ => v.extend([ // enxada: olho, pescoço e lâmina virada para baixo
            (-1.3, 11.8, 1.3, 14.4, 1.2, lo), (-4.6, 12.6, -1.3, 14.0, 0.8, mid),
            (-6.2, 11.8, -4.6, 14.2, 1.6, mid), (-7.0, 9.2, -5.6, 12.2, 1.8, mid), (-7.4, 8.4, -6.2, 9.2, 1.9, hi)]),
    }
    Some(v)
}

/// Desenha o item no espaço 0..1 do bloco (o mesmo do sprite). `false` = sem modelo.
pub(crate) fn draw(b: &mut Batch, tf: &dyn Fn(V3) -> V3, id: u16, lvl_of: &dyn Fn(usize, V3) -> usize) -> bool {
    let Some(v) = parts(id) else { return false };
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    // eixo do cabo: centro do sprite, girado -45° em Z; y 9 do modelo cai no meio
    let tilt = |q: V3| { let (x, y) = (q[0], q[1] - 9.0); tf([(8.0 + (x + y) * S) / 16.0, (8.0 + (y - x) * S) / 16.0, 0.5 + q[2] / 16.0]) };
    for (x0, y0, x1, y1, z, c) in v {
        cuboid(b, [x0, y0, -z], [x1, y1, z], &tilt, &|i, n| Some((shade(c, atlas::LEVELS[lvl_of(i, n)]), 0)));
    }
    true
}
