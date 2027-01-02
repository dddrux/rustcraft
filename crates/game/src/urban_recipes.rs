//! Receitas de sobrevivência (sem formato) dos blocos urbanos, vidros, lâmpada, cores, luzes coloridas e móveis.
use rc_world::block::*;

/// (ingredientes com quantidade, saída, quantas).
pub(crate) type Mix = (Vec<(u16, u8)>, u16, u8);

pub(crate) fn table() -> &'static [Mix] {
    static T: std::sync::OnceLock<Vec<Mix>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t: Vec<Mix> = vec![
            (vec![(GRAVEL, 2), (COAL, 2)], ASPHALT, 4),
            (vec![(ASPHALT, 1), (BONE_MEAL, 1)], LINE_X, 1),
            (vec![(LINE_X, 1)], LINE_Z, 1),
            (vec![(LINE_Z, 1)], LINE_X, 1),
            (vec![(COBBLE, 2), (SAND, 2)], SIDEWALK, 4),
            (vec![(SAND, 2), (GRAVEL, 2)], CONCRETE0, 4),
            (vec![(IRON_INGOT, 2), (COBBLE, 1)], STREET_POST, 4),
            (vec![(STREET_POST, 1), (GLOWSTONE, 1)], STREET_LAMP, 1),
            (vec![(PLANKS, 2), (IRON_INGOT, 2)], BENCH0, 1),
            (vec![(GLOWSTONE, 1), (GLASS0, 4)], LAMP_OFF, 1),
            (vec![(PLANKS, 2), (GLASS0, 1)], COFFEE, 1),
            (vec![(PLANKS, 1), (STICK, 1), (IRON_INGOT, 1)], STOOL, 1),
            (vec![(IRON_INGOT, 4), (SNOWBALL, 1)], FRIDGE0, 1),
            (vec![(PLANKS, 4), (PAPER, 1)], SHELF0, 1),
            (vec![(TERRACOTTA, 1), (DANDELION, 1)], POT, 1),
            (vec![(STICK, 2), (GLOWSTONE, 1), (PAPER, 1)], FLOOR_LAMP, 1),
            (vec![(IRON_INGOT, 3), (GLASS0, 1)], TV0, 1),
            (vec![(PLANKS, 4), (STICK, 2)], DRESSER0, 1),
            (vec![(STICK, 4), (WOOL0, 1)], PAINTING0, 1),
            (vec![(IRON_INGOT, 4), (COBBLE, 2)], STOVE0, 1),
            (vec![(IRON_INGOT, 2), (PLANKS, 3)], SINK0, 1),
            (vec![(IRON_INGOT, 2), (GLASS0, 1), (STICK, 2)], PC0, 1),
            (vec![(COBBLE, 4), (LOG, 1)], FIREPLACE0, 1),
            (vec![(COBBLE, 2), (IRON_INGOT, 1)], TOILET0, 1),
            (vec![(COBBLE, 3), (IRON_INGOT, 3)], BATH0, 1),
            (vec![(PLANKS, 3), (IRON_INGOT, 1), (GLASS0, 1)], CLOCK0, 1),
            (vec![(PLANKS, 6), (STICK, 2)], WARDROBE0, 1),
        ];
        // vidro vira painel (6 → 16), incolor e colorido
        for c in 0..17 { t.push((vec![(GLASS0 + c, 6)], PANE0 + c, 16)) }
        for c in 0..16 { t.push((vec![(WOOL0 + c, 2)], RUG0 + c, 3)) }
        // um corante por cor (ordem vanilla: branco … preto)
        let f = |i: u16| FLOWER0 + i;
        let dyes = [BONE_MEAL, f(4), f(1), f(0), DANDELION, WHEAT, f(6), f(5), f(2), CANE, f(9), f(8), DIRT, LEAVES, POPPY, COAL];
        for (c, d) in dyes.into_iter().enumerate() {
            let c = c as u16;
            t.push((vec![(GLOWSTONE, 1), (d, 1)], LUMI0 + c, 1));
            t.push((vec![(GLASS0, 1), (d, 1)], GLASS0 + 1 + c, 1));
            if c > 0 { for base in [CONCRETE0, WOOL0] { t.push((vec![(base, 1), (d, 1)], base + c, 1)) } }
        }
        t
    })
}

/// Saída para os itens soltos na grade (qualquer tábua vale como tábua).
pub(crate) fn find(g: &[u16]) -> Option<(u16, u8)> {
    let g: Vec<u16> = g.iter().map(|&i| if is_planks(i) { PLANKS } else { i }).collect();
    table().iter().find(|(need, ..)| need.iter().map(|n| n.1 as usize).sum::<usize>() == g.len()
        && need.iter().all(|&(id, n)| g.iter().filter(|&&i| i == id).count() == n as usize)).map(|m| (m.1, m.2))
}
