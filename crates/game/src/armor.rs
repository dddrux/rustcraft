//! Armadura no corpo: placas com bisel, friso, rebites e peças em relevo (crista, ombreiras, joelheiras).
use crate::{inv::ARMOR, model::{grow, paint}, player::Player};
use rc_gfx::Batch;
use rc_world::block::armor_of;

type V = [f32; 3];
/// (claro, base, sombra, friso, detalhe) de ferro, ouro e diamante.
const PAL: [[u32; 5]; 4] = [
    [0xEEF1F5FF, 0xC3C8D0FF, 0x8B929CFF, 0x565D68FF, 0xC0392BFF],
    [0xFFF2A0FF, 0xF4C430FF, 0xC28E14FF, 0x7E5608FF, 0x2F74D8FF],
    [0xD6FFF8FF, 0x4FE0D4FF, 0x25A89EFF, 0x14605CFF, 0xF4FFFFFF],
    [0xC07A3CFF, 0xA0622CFF, 0x7A4820FF, 0x4E2C14FF, 0xE0C090FF],
];

/// Material da peça vestida no slot (0 capacete, 1 peitoral, 2 calças, 3 botas).
pub(crate) fn worn(p: &Player, slot: usize) -> Option<usize> {
    let id = p.hotbar.inv.s[ARMOR + slot].id;
    armor_of(id).map(|a| a.0)
}

/// Caixa de metal; `tf` já leva o ponto (em px do modelo) ao mundo. `cut` abre buracos (visor, pescoço).
pub(crate) fn plate(b: &mut Batch, m: usize, min: V, max: V, tf: &dyn Fn(V) -> V, lit: &dyn Fn(V) -> f32, cut: &dyn Fn(V) -> bool) {
    let c = PAL[m];
    paint(b, min, max, tf, lit, &|_, p| {
        if cut(p) { return 0 }
        let edges = (0..3).filter(|&i| p[i] - min[i] < 0.9 || max[i] - p[i] < 0.9).count();
        if edges >= 3 { return c[0] }   // rebite em cada canto
        if edges == 2 { return c[3] }   // friso liso
        let h = (p[1] - min[1]) / (max[1] - min[1]).max(0.01);   // y cresce para baixo
        if h < 0.25 { c[0] } else if h > 0.75 { c[2] } else { c[1] }
    });
}
/// Peça lisa em relevo (crista, joia, fivela).
pub(crate) fn detail(b: &mut Batch, m: usize, col: usize, min: V, max: V, tf: &dyn Fn(V) -> V, lit: &dyn Fn(V) -> f32) {
    paint(b, min, max, tf, lit, &|_, _| PAL[m][col]);
}

type Tf<'a> = &'a dyn Fn(V) -> V;
type Lit<'a> = &'a dyn Fn(V) -> f32;

// As peças abaixo são usadas no corpo e no ícone; `at` leva o espaço do membro (px) ao destino.
pub(crate) fn torso(b: &mut Batch, m: usize, at: Tf, lit: Lit) {
    let tf = |q: V| at(grow(q, [0.0, 6.0, 0.0], [1.14, 1.02, 1.34]));
    plate(b, m, [-4.0, 0.0, -2.0], [4.0, 10.0, 2.0], &tf, lit, &|q| q[1] < 2.0 && q[0].abs() < 2.0);
    detail(b, m, 3, [-2.0, 3.0, -3.2], [2.0, 7.0, -2.4], at, lit);
    detail(b, m, 4, [-1.0, 4.0, -3.6], [1.0, 6.0, -3.0], at, lit);
}
pub(crate) fn arm(b: &mut Batch, m: usize, x0: f32, upper: bool, at: Tf, lit: Lit) {
    let side = if x0 < -2.0 { -1.0 } else { 1.0 };
    let cx = x0 + 2.0;
    let tf = |q: V| at(grow(q, [cx, 4.0, 0.0], [1.22, 1.0, 1.22]));
    if upper {   // ombreira em dois degraus
        plate(b, m, [x0, -2.6, -2.0], [x0 + 4.0, 2.0, 2.0], &tf, lit, &|_| false);
        let o = cx + side * 1.6;
        plate(b, m, [o - 1.2, -3.8, -2.4], [o + 1.2, -0.6, 2.4], &tf, lit, &|_| false);
    } else {
        plate(b, m, [x0, 5.5, -2.0], [x0 + 4.0, 10.2, 2.0], &tf, lit, &|_| false);
    }
}
pub(crate) fn hips(b: &mut Batch, m: usize, at: Tf, lit: Lit) {
    let tf = |q: V| at(grow(q, [0.0, 11.0, 0.0], [1.11, 1.0, 1.24]));
    plate(b, m, [-4.0, 10.0, -2.0], [4.0, 12.0, 2.0], &tf, lit, &|_| false);
    detail(b, m, 0, [-1.0, 10.0, -3.0], [1.0, 12.0, -2.4], at, lit);
}
/// `y0` = 0 na coxa, 6 na canela.
pub(crate) fn leg(b: &mut Batch, m: usize, y0: f32, at: Tf, lit: Lit) {
    let tf = |q: V| at(grow(q, [0.0, 6.0, 0.0], [1.17, 1.0, 1.17]));
    plate(b, m, [-2.0, y0, -2.0], [2.0, if y0 == 0.0 { 6.0 } else { 9.0 }, 2.0], &tf, lit, &|_| false);
    if y0 > 0.0 { detail(b, m, 0, [-1.4, 6.0, -3.0], [1.4, 8.0, -2.2], &tf, lit) }
}
pub(crate) fn boot(b: &mut Batch, m: usize, at: Tf, lit: Lit) {
    let tf = |q: V| at(grow(q, [0.0, 6.0, 0.0], [1.28, 1.01, 1.28]));
    plate(b, m, [-2.0, 8.0, -2.0], [2.0, 12.0, 2.0], &tf, lit, &|_| false);
    plate(b, m, [-2.0, 10.0, -3.0], [2.0, 12.0, -2.0], &tf, lit, &|_| false);
    detail(b, m, 4, [-2.3, 8.0, -2.3], [2.3, 8.8, 2.3], &tf, lit);
}
pub(crate) fn helmet(b: &mut Batch, m: usize, at: Tf, lit: Lit) {
    let big = |q: V| at(grow(q, [0.0, -4.0, 0.0], [1.22; 3]));
    // rosto aberto em T: olhos e boca aparecem, com protetor de nariz
    plate(b, m, [-4.0, -8.0, -4.0], [4.0, 0.0, 4.0], &big, lit, &|q| (q[2] < -3.0 && ((q[1] > -5.0 && q[1] < -3.0 && q[0].abs() < 3.0) || (q[1] >= -3.0 && q[0].abs() < 2.0))) || q[1] > -0.9);
    detail(b, m, 4, [-0.6, -11.2, -3.0], [0.6, -8.8, 4.2], at, lit);
    for x in [-5.6, 4.8] { detail(b, m, 3, [x, -6.0, -1.0], [x + 0.8, -3.0, 1.0], at, lit) }
    detail(b, m, 0, [-0.5, -5.8, -5.4], [0.5, -3.4, -4.8], at, lit);
}

/// Peça parada, como no corpo em pé, para o ícone (y para cima, frente em +z).
pub(crate) fn icon(b: &mut Batch, id: u16) {
    let Some((m, piece)) = armor_of(id) else { return };
    let lit = |o: V| if o[1] > o[0].abs().max(o[2].abs()) { 1.0 } else if o[2].abs() > o[0].abs() { 0.88 } else { 0.68 };
    let at = |x: f32, y: f32| move |q: V| [q[0] + x, -(q[1] + y), -q[2]];
    match piece {
        0 => helmet(b, m, &at(0.0, 0.0), &lit),
        1 => {
            torso(b, m, &at(0.0, 0.0), &lit);
            for (px, x0) in [(-5.0, -3.0), (5.0, -1.0)] { for upper in [true, false] { arm(b, m, x0, upper, &at(px, 2.0), &lit) } }
        }
        2 => {
            hips(b, m, &at(0.0, 0.0), &lit);
            for x in [-1.9, 1.9] { for y0 in [0.0, 6.0] { leg(b, m, y0, &at(x, 12.0), &lit) } }
        }
        _ => for x in [-1.9, 1.9] { boot(b, m, &at(x, 12.0), &lit) },
    }
}
