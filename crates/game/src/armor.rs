//! Armadura no corpo: placas com bisel, friso, rebites e peças em relevo (crista, ombreiras, joelheiras).
use crate::{inv::ARMOR, model::paint, player::Player};
use rc_gfx::Batch;
use rc_world::block::{is_armor, ARMOR0};

type V = [f32; 3];
/// (claro, base, sombra, friso, detalhe) de ferro, ouro e diamante.
const PAL: [[u32; 5]; 3] = [
    [0xEEF1F5FF, 0xC3C8D0FF, 0x8B929CFF, 0x565D68FF, 0xC0392BFF],
    [0xFFF2A0FF, 0xF4C430FF, 0xC28E14FF, 0x7E5608FF, 0x2F74D8FF],
    [0xD6FFF8FF, 0x4FE0D4FF, 0x25A89EFF, 0x14605CFF, 0xF4FFFFFF],
];

/// Material da peça vestida no slot (0 capacete, 1 peitoral, 2 calças, 3 botas).
pub(crate) fn worn(p: &Player, slot: usize) -> Option<usize> {
    let id = p.hotbar.inv.s[ARMOR + slot].id;
    is_armor(id).then(|| ((id - ARMOR0) / 4) as usize)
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
