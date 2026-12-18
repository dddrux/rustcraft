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
    // raster: quad de UI 100% opaco pinta só o seu retângulo; meio-transparente mistura com o céu.
    let quad = |rgba: u32| { let v = |x, y| Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba };
        Batch { pipeline: Pipeline::Ui, vertices: vec![v(4., 4.), v(12., 4.), v(12., 12.), v(4., 12.)], indices: vec![0, 1, 2, 0, 2, 3] } };
    for (c, dentro, fora) in [(0xFF0000FF, 0xFFFF0000, 0xFF78A7FF), (0x000000FF, 0xFF000000, 0xFF78A7FF), (0x00000080, 0xFF3C537F, 0xFF78A7FF)] {
        let mut g = create(16, 16); let mut l = DrawList::default(); l.batches.push(quad(c)); g.render(&l);
        let fb = g.framebuffer().unwrap().2; assert_eq!((fb[8 * 16 + 8], fb[0]), (dentro, fora), "{c:#x}");
    }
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

/// platform (puro, roda em qualquer máquina): DISPLAY, Xauthority, keysym/Android -> código neutro.
#[test] fn platform_tables() {
    use rc_platform::{keys::*, x11::*};
    for (s, d) in [(":0", Some(0)), (":1.0", Some(1)), ("unix:2", Some(2)), (":10.1", Some(10)), ("host:0", None), ("", None)] { assert_eq!(parse_display(s), d, "{s}"); }
    let ent = |fam: u16, a: &[u8], n: &[u8], nm: &[u8], d: &[u8]| { let mut v = fam.to_be_bytes().to_vec();
        for f in [a, n, nm, d] { v.extend((f.len() as u16).to_be_bytes()); v.extend(f) } v };
    let xa = [ent(256, b"outro", b"0", b"MIT-MAGIC-COOKIE-1", b"ruim"), ent(256, b"pc", b"1", b"MIT-MAGIC-COOKIE-1", b"d1"), ent(256, b"pc", b"0", b"MIT-MAGIC-COOKIE-1", b"d0")].concat();
    for (h, n, r) in [("pc", 0, Some(&b"d0"[..])), ("pc", 1, Some(&b"d1"[..])), ("pc", 7, None), ("x", 0, None)] { assert_eq!(find_cookie(&xa, h, n).as_deref(), r, "{h}:{n}"); }
    for (sym, k) in [(0x31, 49), (0x61, 65), (0x5a, 90), (0x20, SPACE), (0xff1b, ESC), (0xffe1, SHIFT), (0xff51, LEFT), (0xffbe, F1), (0xffb5, 53), (0xfe03, 0)] { assert_eq!(from_keysym(sym), k, "{sym:#x}"); }
    for (a, k) in [(8, 49), (29, 65), (54, 90), (62, SPACE), (4, ESC), (21, LEFT), (131, F1), (24, 0)] { assert_eq!(from_android(a), k, "{a}"); }
}

/// platform: a ponte C entrega eventos ao jogo, recebe os quadros (blit) e encerra no Quit.
#[test] fn platform_bridge() {
    use rc_platform::{ffi::*, Platform};
    #[derive(Default)] struct S { polls: u32, blits: u32, size: (u32, u32) }
    extern "C" fn poll(u: *mut std::ffi::c_void, e: *mut RawEvent) -> i32 {
        let s = unsafe { &mut *(u as *mut S) }; s.polls += 1;
        let k = match s.polls { 1 => RawEvent { kind: 6, a: 32, b: 24, ..Default::default() }, 2 => RawEvent { kind: 2, a: 49, b: 1, ..Default::default() },
                                7 => RawEvent { kind: 1, ..Default::default() }, _ => return 0 };
        unsafe { *e = k }; 1
    }
    extern "C" fn now(u: *mut std::ffi::c_void) -> f64 { unsafe { (*(u as *mut S)).polls as f64 * 0.05 } }
    extern "C" fn blit(u: *mut std::ffi::c_void, w: u32, h: u32, p: *const u32) { let s = unsafe { &mut *(u as *mut S) }; s.blits += 1; s.size = (w, h); assert!(!p.is_null()) }
    let mut s = S::default();
    let mut b = Bridge(Host { user: &mut s as *mut S as *mut _, poll, now, blit });
    let mut gfx = rc_gfx::create(64, 48);
    rc_game::Game::new(&[]).run(&mut b, gfx.as_mut());
    assert_eq!((s.size, s.blits >= 3), ((32, 24), true));       // Resize chegou ao gfx; blit a cada quadro
}

/// platform X11 ao vivo (precisa de DISPLAY/Xvfb; senão pula): abre, recebe Resize inicial, desenha, fecha.
#[test] fn platform_x11_live() {
    use rc_platform::{x11::X11, Event, Platform};
    if std::env::var_os("DISPLAY").is_none() { eprintln!("platform_x11_live: sem DISPLAY, pulado"); return }
    let Ok(mut x) = X11::open("teste", 64, 48) else { eprintln!("platform_x11_live: sem servidor X, pulado"); return };
    assert_eq!(x.poll(), vec![Event::Resize { w: 64, h: 48 }]);
    x.blit(64, 48, &vec![0xff12_3456; 64 * 48]); x.present();
    std::thread::sleep(std::time::Duration::from_millis(50)); x.poll();
}
