use rc_core::BlockPos;
use std::path::Path;

/// core: (x,y,z) -> (chunkX, chunkZ, localX, localZ). Cobre negativos e bordas.
#[test] fn core_pos() {
    for (p, c, l) in [((0,0,0),(0,0),(0,0)), ((15,5,15),(0,0),(15,15)), ((16,5,-1),(1,-1),(0,15)),
                      ((-16,1,-17),(-1,-2),(0,15)), ((-1,255,31),(-1,1),(15,15))] {
        let b = BlockPos::new(p.0, p.1, p.2);
        assert_eq!((b.chunk().x, b.chunk().z), c, "{p:?}");
        let (lx, _, lz) = b.local(); assert_eq!((lx, lz), l, "{p:?}");
    }
}

/// world: set/get em várias alturas + fora do mundo + registro de blocos.
#[test] fn world_chunk_blocks() {
    let mut c = rc_world::Chunk::default();
    for y in [0, 15, 16, 128, 255] { let p = BlockPos::new(3, y, -5); c.set(p, 7); assert_eq!(c.get(p), 7, "y={y}"); }
    c.set(BlockPos::new(0, 300, 0), 1); assert_eq!(c.get(BlockPos::new(0, 300, 0)), 0);
    let b = rc_world::block::vanilla();
    assert_eq!((b.id("air"), b.id("stone"), b.id("nada")), (Some(0), Some(1), None));
}

/// audio: wav válido e determinístico; sons diferentes são diferentes.
#[test] fn audio_synth() {
    use rc_audio::synth::*;
    let a = hit(90., 0.8, 0.1, 1);
    assert_eq!(a, hit(90., 0.8, 0.1, 1)); assert_ne!(a, hit(90., 0.8, 0.1, 2));
    let w = wav(&a); assert_eq!(&w[..4], b"RIFF"); assert_eq!(w.len(), 44 + a.len() * 2);
}

/// gfx: backend soft conta triângulos; troca de tamanho não quebra.
#[test] fn gfx_soft() {
    use rc_gfx::*;
    let mut g = create(64, 48);
    let mut l = DrawList::default();
    l.batches.push(Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![0, 1, 2, 2, 3, 0] });
    assert_eq!(g.render(&l), 2); g.resize(32, 32); assert_eq!(g.render(&DrawList::default()), 0);
}

/// entity: goal de prioridade alta (menor número) preempta e tudo termina limpo.
#[test] fn entity_goals() {
    use rc_entity::*;
    struct G(u8, u8, bool); // prio, restante, ativo
    impl Goal for G {
        fn priority(&self) -> u8 { self.0 }
        fn can_start(&mut self, _: &Ctx) -> bool { self.1 = 2; self.2 = true; true }
        fn tick(&mut self, _: &Ctx) { self.1 -= 1; if self.1 == 0 { self.2 = false } }
        fn running(&self) -> bool { self.2 }
    }
    let w = rc_world::Chunk::default(); let mut s = GoalSelector::default();
    s.add(Box::new(G(5, 0, false))); s.add(Box::new(G(1, 0, false)));
    for t in 0..20 { s.tick(&Ctx { world: &w, tick: t }) }
}

/// mods + game: mod registra bloco; loop headless termina e roda ticks.
#[test] fn game_and_mods() {
    let mut g = rc_game::Game::new(&[Box::new(rc_modapi::Example)]);
    assert_eq!(g.block_count(), 8);
    let mut gfx = rc_gfx::create(16, 16);
    g.run(&mut rc_platform::headless::Headless::new(5), gfx.as_mut());
}

/// REGRA: projeto 100% Rust. Falha se aparecer código de outra linguagem (ver docs/RUST_ONLY.md).
#[test] fn rust_only() {
    const BAD: &[&str] = &["c","h","cpp","cc","hpp","java","kt","js","ts","py","go","cs","swift","m","mm","lua","glsl","cmake"];
    fn walk(d: &Path, bad: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path(); let n = e.file_name().to_string_lossy().to_string();
            if p.is_dir() { if !["target", ".git", "assets", "docs"].contains(&n.as_str()) { walk(&p, bad) } }
            else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| BAD.contains(&x)) { bad.push(p.display().to_string()) }
        }
    }
    let mut bad = vec![]; walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), &mut bad);
    assert!(bad.is_empty(), "código não-Rust proibido: {bad:?}");
}

/// mundo plano + raycast + quebrar (18 ticks na grama) + colocar + hotbar + hud + assets 1.12.2.
#[test] fn gameplay() {
    use rc_world::{block::*, World};
    use rc_game::{hud::hud, player::Player};
    let mut w = World::flat(0); let b = vanilla();
    for (y, id) in [(0, BEDROCK), (1, DIRT), (3, GRASS), (4, AIR)] { assert_eq!(w.get(BlockPos::new(5, y, 5)), id, "y={y}"); }
    let (down, side) = ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    let h = w.raycast([0.5, 10.0, 0.5], down, 20.0).unwrap();
    assert_eq!((h.pos.y, h.prev.y), (3, 4)); assert!(w.raycast([0.5, 10.0, 0.5], side, 8.0).is_none());
    let mut p = Player::default(); p.pitch = 1.5707; // olhando p/ baixo
    let n = (1..40).find(|_| p.tick_break(&mut w, &b, true)).unwrap();
    assert_eq!(w.get(BlockPos::new(0, 3, 0)), AIR); assert_eq!(n, 18);
    assert!(p.place(&mut w)); assert_eq!(w.get(BlockPos::new(0, 3, 0)), STONE);
    assert!(b.get(BEDROCK).hardness < 0.0);
    for (d, s) in [(1, 8), (-1, 1)] { p.hotbar.select(0); p.hotbar.scroll(d); assert_eq!(p.hotbar.sel, s % 9); }
    let hb = hud(854, 480, 2, &p.hotbar.slots);
    assert!(hb.indices.len() / 3 > 20 && hb.indices.iter().all(|&i| (i as usize) < hb.vertices.len()));
    for t in ["stone", "dirt", "grass_top", "cobblestone", "planks_oak", "bedrock"] {
        let png = std::fs::read(format!("{}/../../assets/minecraft/textures/blocks/{t}.png", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert_eq!(&png[1..4], b"PNG", "{t}");
    }
}
