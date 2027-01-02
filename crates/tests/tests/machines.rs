use rc_core::BlockPos;
use rc_game::{inv::{Inventory, Stack, CRAFT, OUT}, Game};
use rc_world::block::*;

fn game() -> Game {
    let mut g = Game::new(&[]);
    g.tick();
    for x in 0..8 { for y in 90..96 { for z in 0..4 { g.world.set(BlockPos::new(x, y, z), AIR) } } }
    for x in 0..8 { for z in 0..4 { g.world.set(BlockPos::new(x, 89, z), STONE) } }
    g.player.pos = [6.5, 90.0, 3.5];
    g
}
fn craft(cells: [u16; 9]) -> u16 {
    let mut v = Inventory { wide: true, ..Default::default() };
    for (k, id) in cells.into_iter().enumerate() { if id != 0 { v.s[CRAFT + k] = Stack { id, n: 1, wear: 0 } } }
    v.refresh();
    v.s[OUT].id
}

#[test]
fn recipes() {
    let (p, i, c) = (PLANKS, IRON_INGOT, COBBLE);
    assert_eq!(craft([p, p, p, p, 0, p, p, p, p]), CHEST);
    assert_eq!(craft([i, 0, i, i, CHEST, i, 0, i, 0]), HOPPER0);
    assert_eq!(craft([p, p, p, c, i, c, c, c, c]), PISTON);
    use rc_world::block::*;
    let g = GLASS0;
    assert_eq!(craft([SAND, SAND, 0, GRAVEL, GRAVEL, 0, 0, 0, 0]), CONCRETE0);
    assert_eq!(craft([CONCRETE0, POPPY, 0, 0, 0, 0, 0, 0, 0]), CONCRETE0 + 14);
    assert_eq!(craft([g, g, g, g, g, g, 0, 0, 0]), PANE0);
    assert_eq!(craft([GLOWSTONE, g, g, g, g, 0, 0, 0, 0]), LAMP_OFF);
    assert_eq!(craft([p, p, 0, i, i, 0, 0, 0, 0]), BENCH0);
    assert_eq!(craft([GLOWSTONE, POPPY, 0, 0, 0, 0, 0, 0, 0]), LUMI0 + 14);
    assert_eq!(craft([p, p, 0, g, 0, 0, 0, 0, 0]), COFFEE);
    assert_eq!(craft([p, STICK, 0, i, 0, 0, 0, 0, 0]), STOOL);
    assert_eq!(craft([i, i, i, i, SNOWBALL, 0, 0, 0, 0]), FRIDGE0);
    assert_eq!(craft([p, p, p, p, PAPER, 0, 0, 0, 0]), SHELF0);
    assert_eq!(craft([i, i, i, i, COBBLE, COBBLE, 0, 0, 0]), STOVE0);
    assert_eq!(craft([i, i, p, p, p, 0, 0, 0, 0]), SINK0);
    assert_eq!(craft([i, i, g, STICK, STICK, 0, 0, 0, 0]), PC0);
    assert_eq!(craft([COBBLE, COBBLE, COBBLE, COBBLE, LOG, 0, 0, 0, 0]), FIREPLACE0);
    assert_eq!(craft([COBBLE, COBBLE, i, 0, 0, 0, 0, 0, 0]), TOILET0);
    assert_eq!(craft([COBBLE, COBBLE, COBBLE, i, i, i, 0, 0, 0]), BATH0);
    assert_eq!(craft([p, p, p, i, g, 0, 0, 0, 0]), CLOCK0);
    assert_eq!(craft([p, p, p, p, p, p, STICK, STICK, 0]), WARDROBE0);
    assert_eq!(craft([TERRACOTTA, DANDELION, 0, 0, 0, 0, 0, 0, 0]), POT);
    assert_eq!(craft([STICK, STICK, GLOWSTONE, PAPER, 0, 0, 0, 0, 0]), FLOOR_LAMP);
    assert_eq!(craft([i, i, i, g, 0, 0, 0, 0, 0]), TV0);
    assert_eq!(craft([p, p, p, p, STICK, STICK, 0, 0, 0]), DRESSER0);
    assert_eq!(craft([STICK, STICK, STICK, STICK, WOOL0, 0, 0, 0, 0]), PAINTING0);
    assert_eq!(craft([WOOL0 + 14, WOOL0 + 14, 0, 0, 0, 0, 0, 0, 0]), RUG0 + 14);
}

#[test]
fn hopper_moves_items_between_chests() {
    let mut g = game();
    let (top, mid, low) = (BlockPos::new(2, 92, 1), BlockPos::new(2, 91, 1), BlockPos::new(2, 90, 1));
    g.world.set(top, CHEST); g.world.set(mid, HOPPER0); g.world.set(low, CHEST);
    let mut c = [Stack::default(); 27];
    c[3] = Stack { id: COBBLE, n: 3, wear: 0 };
    g.chests.insert((top.x, top.y, top.z), c);
    g.chests.insert((mid.x, mid.y, mid.z), [Stack::default(); 27]);
    for _ in 0..80 { g.tick() }
    assert_eq!(g.chests[&(low.x, low.y, low.z)][0], Stack { id: COBBLE, n: 3, wear: 0 });
}

#[test]
fn piston_pushes_and_retracts() {
    let mut g = game();
    let p = BlockPos::new(1, 90, 1);
    let at = |x| BlockPos::new(x, 90, 1);
    g.world.set(p, PISTON0 + 5);
    g.world.set(at(2), STONE);
    assert!(g.toggle_piston(p));
    assert_eq!((g.world.get(at(2)), g.world.get(at(3))), (HEAD0 + 5, STONE));
    assert!(g.toggle_piston(p));
    assert_eq!((g.world.get(p), g.world.get(at(2))), (PISTON0 + 5, AIR));
    g.world.set(at(2), BEDROCK);
    assert!(!g.toggle_piston(p));
}

#[test]
fn bau_duplo_nao_vira_triplo() {
    use rc_world::block::{boxes_in, CHEST};
    let (b, _) = boxes_in(CHEST, |x, z| if (x, z) == (1, 0) { CHEST } else { 0 });
    assert_eq!((b[0][0], b[0][3]), (0.0625, 1.0));
    let (b, _) = boxes_in(CHEST, |x, _| if x != 0 { CHEST } else { 0 });
    assert_eq!((b[0][0], b[0][3]), (0.0625, 0.9375));
}
