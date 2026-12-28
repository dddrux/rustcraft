use rc_game::inv::Stack;
use rc_core::BlockPos;
use rc_game::{people::{Person, HOUSE}, Game};
use rc_world::block::*;

/// Pessoa adulta com a casa pronta e a profissão pedida, em mundo plano.
fn worker(trade: u32) -> (Game, BlockPos) {
    let mut g = Game::new(&[]);
    g.world = rc_world::World::flat(2);
    g.player.pos = [10.0, 4.0, -18.0];
    let c = BlockPos::new(4, 4, 4);
    let mut p = Person::new([6.5, 4.0, 1.5], false, trade * 7 + 1);
    (p.age, p.site, p.village, p.built) = (rc_game::people::ADULT, Some(c), Some(BlockPos::new(12, 4, 6)), HOUSE);
    for (q, id) in rc_game::people::plan(c) { g.world.set(q, id) }
    for (q, id) in rc_game::people::well(rc_game::people::well_at(p.village.unwrap())) { g.world.set(q, id) }
    g.people.push(p);
    (g, c)
}

fn run(g: &mut Game, ticks: u32, time: u64) { for _ in 0..ticks { g.world.time = time; g.tick(); g.people.truncate(1) } }

#[test]
fn lavrador_planta_e_colhe() {
    let (mut g, c) = worker(3);
    run(&mut g, 1500, 1000);
    assert!(Person::plot(c).all(|q| is_crop(g.world.get(q))), "canteiro incompleto");
    for q in Person::plot(c) { g.world.set(q, CROP_RIPE) }
    run(&mut g, 1500, 1000);
    assert!(g.people[0].inv.s.iter().any(|s| !s.is_empty() && s.id == WHEAT), "não colheu");
}

#[test]
fn minerador_cava_escada() {
    let (mut g, c) = worker(4);
    for x in 0..9 { for z in 9..22 { for y in -12..3 { g.world.set(BlockPos::new(x, y, z), STONE) } } }
    run(&mut g, 3000, 1000);
    let dug = (0..8).filter(|i| g.world.get(BlockPos::new(c.x, c.y - 1 - i, c.z + 7 + i)) == AIR).count();
    assert!(dug >= 3, "cavou {dug} degraus, pos {:?}", g.people[0].body.pos);
}

#[test]
fn guarda_patrulha_a_noite() {
    let (mut g, _) = worker(2);
    let mut far = 0.0f32;
    let start = g.people[0].body.pos;
    for _ in 0..60 {
        run(&mut g, 20, 14000);
        g.zombies.clear();
        let p = g.people[0].body.pos;
        far = far.max((p[0] - start[0]).hypot(p[2] - start[2]));
        assert_eq!(g.people[0].body.pose, 0, "guarda dormiu");
    }
    assert!(far > 8.0, "andou só {far}");
}

#[test]
fn construtor_abre_estrada() {
    let (mut g, c) = worker(1);
    let v = g.people[0].village.unwrap();
    run(&mut g, 3000, 1000);
    let done = Person::road(c, v).filter(|&q| g.world.get(q) == GRAVEL).count();
    assert!(done >= 4, "calçou {done}, pos {:?}", g.people[0].body.pos);
}

#[test]
fn lenhador_estoca_troncos() {
    let (mut g, _) = worker(0);
    for y in 4..8 { g.world.set(BlockPos::new(-6, y, 2), LOG) }
    g.world.set(BlockPos::new(-6, 8, 2), LEAVES);
    run(&mut g, 3000, 1000);
    assert!(g.people[0].inv.s.iter().any(|s| !s.is_empty() && is_log(s.id)), "sem troncos, pos {:?}", g.people[0].body.pos);
}

#[test]
fn minerador_guarda_no_bau_e_o_jogador_retira() {
    let (mut g, c) = worker(4);
    for x in 0..9 { for z in 9..22 { for y in -12..3 { g.world.set(BlockPos::new(x, y, z), STONE) } } }
    run(&mut g, 6000, 1000);
    let q = Person::chest(c);
    assert_eq!(g.world.get(q), CHEST, "sem baú, pos {:?}", g.people[0].body.pos);
    let stored: u32 = g.chests[&(q.x, q.y, q.z)].iter().map(|s| s.n as u32).sum();
    assert!(stored >= 3, "guardou {stored}");
    assert!(g.take_chest(q), "não retirou");
    assert!(g.player.hotbar.inv.s.iter().any(|s| !s.is_empty() && s.id == COBBLE));
}

#[test]
fn beterraba_planta_colhe_e_o_lavrador_replanta() {
    let (mut g, c) = worker(3);
    for q in Person::plot(c) { g.world.set(BlockPos::new(q.x, q.y - 1, q.z), FARMLAND); g.world.set(q, BEET_RIPE) }
    run(&mut g, 1500, 1000);
    assert!(g.people[0].inv.s.iter().any(|s| !s.is_empty() && s.id == BEETROOT), "não colheu");
    assert!(Person::plot(c).any(|q| (BEET0..=BEET_RIPE).contains(&g.world.get(q))), "não replantou");
    assert!(vanilla().id("beet_2") == Some(BEET_RIPE) && vanilla().id("chest") == Some(CHEST));
}

#[test]
fn bau_e_beterraba_sobrevivem_ao_salvar() {
    let dir = std::env::temp_dir().join(format!("rc-bau-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (q, b) = (BlockPos::new(2, 4, 2), BlockPos::new(3, 4, 2));
    let mut g = Game::new(&[]);
    g.open_save(dir.clone());
    g.world.set(q, CHEST);
    g.world.set(b, BEET_RIPE);
    let mut c = [Stack::default(); 27];
    (c[0], c[5]) = (Stack { id: COBBLE, n: 64, wear: 0 }, Stack { id: COBBLE, n: 6, wear: 0 });
    g.chests.insert((q.x, q.y, q.z), c);
    g.save();
    let mut h = Game::new(&[]);
    h.open_save(dir.clone());
    assert_eq!((h.world.get(q), h.world.get(b)), (CHEST, BEET_RIPE));
    assert_eq!(h.chests[&(q.x, q.y, q.z)], c);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cenoura_e_batata_plantam_e_salvam() {
    use rc_world::block::*;
    for (item, first) in [(CARROT, CARROT0), (POTATO, POTATO0)] {
        assert_eq!(crop_of(item), Some(first));
        assert!(is_crop(first) && is_ripe(first + 2) && !is_ripe(first + 1));
        assert_eq!(crop_drop(first + 2), item);
    }
    assert!(vanilla().id("carrot_0") == Some(CARROT0) && vanilla().id("potato_2") == Some(POTATO_RIPE));
}

#[test]
fn magia_de_folego_devolve_o_ar() {
    let mut p = rc_game::player::Player::default();
    p.vit.air = 1;
    assert!(p.breath_spell() && p.vit.air > 1 && p.vit.mana == 16);
    assert!(!p.breath_spell(), "cheio não gasta mana");
}
