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
    let mut g = create(64, 48, None);
    let mut l = DrawList::default();
    l.batches.push(Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![0, 1, 2, 2, 3, 0], id: 0 });
    assert_eq!(g.render(&l), 2); g.resize(32, 32); assert_eq!(g.render(&DrawList::default()), 0);
    // raster: quad de UI 100% opaco pinta só o seu retângulo; meio-transparente mistura com o céu.
    let quad = |rgba: u32| { let v = |x, y| Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 };
        Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![v(4., 4.), v(12., 4.), v(12., 12.), v(4., 12.)], indices: vec![0, 1, 2, 0, 2, 3], id: 0 } };
    for (c, dentro, fora) in [(0xFF0000FF, 0xFFFF0000, 0xFF78A7FF), (0x000000FF, 0xFF000000, 0xFF78A7FF), (0x00000080, 0xFF3C537F, 0xFF78A7FF)] {
        let mut g = create(16, 16, None); let mut l = DrawList::default(); l.batches.push(quad(c)); g.render(&l);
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
    assert_eq!(g.block_count(), rc_world::block::DECOR_END as usize + 1);   // +1 do mod de exemplo
    let mut gfx = rc_gfx::create(16, 16, None);
    g.run(&mut rc_platform::headless::Headless::new(5), gfx.as_mut());
}

/// REGRA: projeto 100% Rust. Falha se aparecer código de outra linguagem (ver docs/RUST_ONLY.md).
#[test] fn rust_only() {
    const BAD: &[&str] = &["c","h","cpp","cc","hpp","java","kt","js","ts","py","go","cs","swift","m","mm","lua","glsl","cmake"];
    fn walk(d: &Path, bad: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path(); let n = e.file_name().to_string_lossy().to_string();
            if p.is_dir() { if !["target", ".git", "assets", "docs"].contains(&n.as_str()) { walk(&p, bad) } }
            else if p.ends_with("web/rc.js") { }   // único JS permitido: carregador mínimo da versão web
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
    let mut p = Player::default(); p.hotbar.inv = rc_game::inv::Inventory::filled(); p.hotbar.sync(); p.pitch = 1.5707; // olhando p/ baixo
    let n = (1..40).find(|_| p.tick_break(&mut w, &b, true)).unwrap();
    assert_eq!(w.get(BlockPos::new(0, 3, 0)), AIR); assert_eq!(n, 18);
    assert!(p.place(&mut w)); assert_eq!(w.get(BlockPos::new(0, 3, 0)), STONE);
    assert!(b.get(BEDROCK).hardness < 0.0);
    for (d, s) in [(1, 8), (-1, 1)] { p.hotbar.select(0); p.hotbar.scroll(d); assert_eq!(p.hotbar.sel, s % 9); }
    let hb = hud(854, 480, 2, &p.hotbar.slots, &b);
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
    use rc_platform::ffi::*;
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
    let mut gfx = rc_gfx::create(64, 48, None);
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

/// game/mesh: o mesher guloso cobre exatamente as faces expostas (área total igual à contagem bruta) com bem menos quadrados.
#[test] fn mesh_greedy() {
    use rc_core::{BlockPos, ChunkPos};
    let (bl, mut w) = (rc_world::block::vanilla(), rc_world::World::terrain(2, 7));
    // galhos são caixas finas, fora do mesher guloso
    for x in -48..48 { for z in -48..48 { for y in 0..192 { let p = BlockPos::new(x, y, z); if rc_world::block::is_branch(w.get(p)) { w.set(p, 0); } } } }
    for (cx, cz) in [(0, 0), (1, -1), (-2, 2)] {
        let cp = ChunkPos { x: cx, z: cz };
        let b = rc_game::mesh::chunk(&w, &bl, cp);
        let area: f32 = b.vertices.chunks(4).filter(|q| q[0].tile == 0 || !planta(q[0].tile)).map(|q| { let d: Vec<f32> = (0..3).map(|i| (q[2].pos[i] - q[0].pos[i]).abs()).filter(|&v| v > 0.0).collect(); d.iter().product::<f32>() }).sum();
        let mut faces = 0;
        for y in 0..w.chunk_top(cp) { for z in 0..16 { for x in 0..16 {
            let p = BlockPos::new(cx * 16 + x, y, cz * 16 + z);
            // água tem malha própria (`mesh::water`), fora desta
            if w.get(p) == 0 || w.get(p) == rc_world::block::WATER || rc_world::block::is_plant(w.get(p)) { continue }
            for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                let n = BlockPos::new(p.x + dx, p.y + dy, p.z + dz);
                let folha = |q: BlockPos| rc_world::block::is_leaves(w.get(q));
                let tapa = |q: BlockPos| q.y < 0 || (!folha(q) && bl.get(w.get(q)).opaque);
                // folha contra folha enterrada não gera face (patch 324)
                let enterrada = folha(p) && folha(n) && (cx * 16..cx * 16 + 16).contains(&n.x) && (cz * 16..cz * 16 + 16).contains(&n.z) && n.y >= 0 && n.y < w.chunk_top(cp) as i32
                    && [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().all(|&(a, b, c)| { let q = BlockPos::new(n.x + a, n.y + b, n.z + c); folha(q) || tapa(q) });
                if !tapa(n) && !enterrada { faces += 1 }
            }
        } } }
        assert_eq!(area as usize, faces, "chunk {cx},{cz}");
        let plants = b.vertices.iter().filter(|v| v.tile != 0 && planta(v.tile)).count() / 4;
        assert!(b.vertices.len() / 4 - plants < faces * 23 / 25, "chunk {cx},{cz}: {} quadrados p/ {faces} faces", b.vertices.len() / 4);
    }
}

/// gfx/atlas: toda textura existe, tem >= 3 cores (não é lisa) e o rasterizador devolve exatamente os texels (1 texel = 1 pixel, mip 0).
#[test] fn gfx_atlas() {
    use rc_gfx::{atlas, *};
    for (i, n) in atlas::NAMES.iter().enumerate() {
        let b = atlas::base(n).unwrap();
        let mut c = b.to_vec(); c.sort(); c.dedup();
        assert!(c.len() >= 3 && atlas::tile(n, 0) as usize == i * 4 + 1, "{n}");
    }
    assert_eq!(atlas::tile("nada", 0), 0);
    let (t, base) = (atlas::tile("planks_oak", 2), atlas::base("planks_oak").unwrap());
    let v = |x: f32, y: f32, u: u16, w: u16| Vertex { pos: [x, y, 0.5], uv: [u, w], rgba: 0xFFFF_FFFF, tile: t };
    for idx in [[0, 1, 2, 0, 2, 3], [0, 2, 1, 0, 3, 2]] {   // um dos dois enrolamentos é a face da frente
        let mut g = create(16, 16, None);
        let mut l = DrawList { view_proj: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]], hand_proj: Default::default(), batches: vec![], fog: [0.0, 0.0], fog_rgb: [0.0; 3], day: 1.0, sun: [0.0; 3], fx: 0.0, casters: vec![], lamps: Default::default(), weather: [0.0; 2] };
        l.batches.push(Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Opaque, vertices: vec![v(-1., -1., 0, 256), v(1., -1., 256, 256), v(1., 1., 256, 0), v(-1., 1., 0, 0)], indices: idx.to_vec(), id: 0 });
        g.render(&l);
        let fb = g.framebuffer().unwrap().2;
        let k = atlas::LEVELS[2];
        let sh = |c: u32| { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; 0xFF00_0000 | f(16) << 16 | f(8) << 8 | f(0) };
        if fb.iter().zip(base.iter()).all(|(a, b)| *a == sh(*b)) { return }
    }
    panic!("quad texturizado não reproduz o atlas");
}

/// game/player: física por ticks com as constantes do vanilla 1.12.2 (andar 4.317 b/s, correr 5.612 b/s, pulo 1.25 bloco, queda terminal 3.92 b/tick, parede de 1 bloco).
#[test] fn player_physics() {
    use rc_game::player::Player;
    use rc_world::{block::*, World};
    let (mut w, b) = (World::flat(2), vanilla());
    w.set(rc_core::BlockPos::new(0, 4, 3), STONE);   // parede de 1 bloco a +z
    // (nome, teclas, ticks, o que medir, esperado, tolerância)
    for (nome, keys, ticks, esperado, tol) in [("andar", vec![87], 60, 0.2159, 0.002), ("correr", vec![87, 17], 60, 0.2806, 0.003), ("pulo", vec![32], 25, 1.2532, 0.02), ("queda", vec![], 250, -3.92, 0.04)] {
        let mut p = Player::default(); let mut k = [false; 256];
        if nome == "queda" { p.pos[1] = 1000.0 } else { p.pos[2] = -30.0 }
        for _ in 0..5 { p.tick_move(&w, &b, &k) }
        for c in &keys { k[*c as usize] = true }
        let (y0, mut maxy, mut last) = (p.pos[1], 0f32, 0f32);
        for i in 0..ticks {
            let z = p.pos[2]; p.tick_move(&w, &b, &k); last = p.pos[2] - z;
            if nome == "pulo" { k[32] = false; maxy = maxy.max(p.pos[1] - y0) }
            if nome == "queda" && i == ticks - 1 { last = p.vel[1] }
        }
        let got = match nome { "pulo" => maxy, "queda" => last, _ => last };
        assert!((got - esperado).abs() <= tol, "{nome}: {got} != {esperado}");
    }
    let mut p = Player::default(); p.pos = [0.5, 4.0, 1.0]; let mut k = [false; 256]; k[87] = true;
    for _ in 0..40 { p.tick_move(&w, &b, &k) }
    assert!(p.pos[2] < 2.75 && p.ground, "não pode atravessar/subir parede de 1 bloco: z={}", p.pos[2]);
}

/// game/anim: golpe dura 6 ticks e volta a 0; trocar de item baixa a mão e sobe com o novo; andar gera amplitude de balanço.
#[test] fn anim_vanilla() {
    use rc_game::{anim::Anim, player::Player};
    let mut p = Player::default(); let mut a = Anim::new(&p);
    a.punch(); let mut max = 0f32;
    for _ in 0..8 { a.tick(&p, false); max = max.max(a.cur.swing) }
    assert!(max > 0.5 && a.cur.swing == 0.0 && !a.swinging(), "golpe: max={max}");
    a.slash(); for _ in 0..5 { a.tick(&p, false) }
    assert!(a.cur.combo == 1 && a.cur.guard > 0.5, "combo e guarda de espada");
    for _ in 0..90 { a.tick(&p, false) }
    assert!(a.cur.combo == 0 && a.cur.guard < 0.05, "guarda abaixa depois da luta");
    p.hotbar.inv = rc_game::inv::Inventory::filled(); p.hotbar.sync(); p.hotbar.select(3); let mut baixo = 1f32;
    for _ in 0..12 { a.tick(&p, false); baixo = baixo.min(a.cur.equip) }
    assert!(baixo < 0.5 && a.cur.equip > 0.99 && a.shown == p.hotbar.held(), "equip: min={baixo} fim={}", a.cur.equip);
    for _ in 0..10 { p.prev = p.pos; p.pos[2] += 0.3; p.ground = true; a.tick(&p, false) }
    assert!(a.cur.amt > 0.9 && a.cur.limb > 3.0, "balanço: amt={}", a.cur.amt);
}

/// game/model+hand: toda geometria finita, triângulos válidos; mão usa o pipeline Hand e corpo tem ~100 triângulos (barato).
#[test] fn corpo_e_mao() {
    use rc_game::{anim::Anim, hand, model, player::Player};
    use rc_gfx::Pipeline;
    let (mut p, bl) = (Player::default(), rc_world::block::vanilla());
    p.pitch = 0.4; let a = Anim::new(&p).at(0.5);
    for (nome, b) in [("corpo", model::player(&p, &a, false)), ("agachado", model::player(&p, &a, true)), ("braço", hand::hand(&p, p.eye(), &a, 0, &bl)), ("bloco", hand::hand(&p, p.eye(), &a, rc_world::block::GRASS, &bl))] {
        assert!(!b.indices.is_empty() && b.indices.len() % 3 == 0, "{nome}");
        assert!(b.indices.iter().all(|&i| (i as usize) < b.vertices.len()), "{nome}: índice fora");
        assert!(b.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite())), "{nome}: NaN");
        assert_eq!(b.pipeline == Pipeline::Hand, nome == "braço" || nome == "bloco", "{nome}");
    }
    assert!(model::player(&p, &a, false).indices.len() / 3 < 3000);   // skin detalhada + 2ª camada
}

/// gfx: lote Hand sempre à frente do mundo, mesmo colado numa parede (profundidade espremida), e some atrás do plano near.
#[test] fn mao_na_frente() {
    use rc_gfx::*;
    let v = |x: f32, y: f32, z: f32, c: u32| Vertex { pos: [x, y, z], uv: [0, 0], rgba: c, tile: 0 };
    let quad = |p: Pipeline, z: f32, c: u32| Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: p, vertices: vec![v(-5., -5., z, c), v(5., -5., z, c), v(5., 5., z, c), v(-5., 5., z, c)], indices: vec![0, 1, 2, 0, 2, 3], id: 0 };
    // câmera na origem olhando +z, projeção simples: x/y/w = z, z_ndc = (z - 0.05) / z
    let vp = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., -0.05], [0., 0., 1., 0.]];
    let mut g = create(16, 16, None);
    let mut l = DrawList { view_proj: vp, hand_proj: rc_game::hand::hand_proj(&vp), batches: vec![], fog: [0.0, 0.0], fog_rgb: [0.0; 3], day: 1.0, sun: [0.0; 3], fx: 0.0, casters: vec![], lamps: Default::default(), weather: [0.0; 2] };
    for (p, z, c) in [(Pipeline::Opaque, 0.2, 0xFF0000FFu32), (Pipeline::Hand, 0.5, 0x00FF00FF)] { l.batches.push(quad(p, z, c)) }
    for pass in 0..2 {   // a ordem dos lotes não importa
        if pass == 1 { l.batches.reverse() }
        g.render(&l);
        let px = g.framebuffer().unwrap().2[16 * 8 + 8];
        assert_eq!(px & 0x00FF_FFFF, 0x00FF00, "pass {pass}: mão deveria cobrir a parede, got {px:08x}");
    }
}

/// patch 1: câmera e movimento como no vanilla 1.12.2 (mouse 0.15°/px, balanço, FOV, agachar/borda, corrida, voo por 2 toques).
#[test] fn camera_e_movimento_vanilla() {
    use rc_game::player::Player;
    use rc_world::{block::*, World};
    let (mut w, b) = (World::flat(2), vanilla());
    let mut p = Player::default(); p.look(100.0, 0.0);
    assert!((p.yaw.to_degrees() - 15.0).abs() < 0.01, "mouse: {}", p.yaw.to_degrees());
    p.look(0.0, 1e6); assert!((p.pitch.to_degrees() - 90.0).abs() < 0.01);
    let (e, a) = ([1.0, 5.0, 2.0], 16.0 / 9.0);
    assert_eq!(Player::view_proj_ex(a, e, 0.3, 0.2, 70.0, [0.0; 3]), Player::view_proj_from(a, e, 0.3, 0.2));
    let bob = Player::view_proj_ex(a, e, 0.3, 0.2, 70.0, [2.3, 0.1, 1.0]);
    assert!(bob != Player::view_proj_from(a, e, 0.3, 0.2) && bob.iter().flatten().all(|v| v.is_finite()), "balanço");
    // chão plano (topo y=3); plataforma com borda em x=1
    for x in 1..8 { for z in -4..4 { for y in 0..4 { w.set(rc_core::BlockPos::new(x, y, z), AIR) } } }
    let run = |keys: &[usize], n: usize, w: &World| { let mut p = Player::default(); p.pos = [0.5, 4.0, 0.5]; p.prev = p.pos; let mut k = [false; 256];
        for _ in 0..5 { p.tick_move(w, &b, &k) } for c in keys { k[*c] = true } for _ in 0..n { p.tick_move(w, &b, &k) } p };
    let s = run(&[16, 65], 60, &w);   // Shift + A (anda p/ +x): não cai da borda
    assert!(s.pos[0] < 1.31 && s.pos[1] > 3.9 && s.ground && s.h == 1.65 && (s.eye_h() - 1.54).abs() < 1e-6, "borda: x={} y={}", s.pos[0], s.pos[1]);
    let f = run(&[65], 20, &w); assert!(f.pos[1] < 3.0, "sem Shift cai: y={}", f.pos[1]);
    assert!(run(&[87, 17], 8, &w).sprint && !run(&[17], 8, &w).sprint && !run(&[87, 17, 16], 8, &w).sprint, "corrida");
    assert!(run(&[87, 17], 20, &w).fov(1.0) > 70.0 * 1.14, "fov de corrida");
    // 2 toques no Espaço no ar ligam o voo; 1 toque só pula
    let (mut p, mut k) = (Player::default(), [false; 256]); p.pos = [0.5, 4.0, 0.5]; p.prev = p.pos; p.creative = true; p.creative = true;
    for _ in 0..5 { p.tick_move(&w, &b, &k) }
    for s in [true, false, true] { k[32] = s; p.tick_move(&w, &b, &k) }
    assert!(p.flying, "voo por duplo toque");
}

/// platform/x11: pedido de tela cheia = SendEvent de 44 bytes (opcode 25, ClientMessage 33, formato 32) com o estado pedido.
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))]
#[test] fn tela_cheia_x11() {
    let r = rc_platform::x11::fullscreen_req(0x11, 0x22, 0x33, 0x44, true);
    assert_eq!((r.len(), r[0], u16::from_le_bytes([r[2], r[3]]), r[12], r[13]), (44, 25, 11, 33, 32));
    let w = |o: usize| u32::from_le_bytes([r[o], r[o + 1], r[o + 2], r[o + 3]]);
    assert_eq!([w(4), w(16), w(20), w(24), w(28)], [0x11, 0x22, 0x33, 1, 0x44]);
    assert_eq!(rc_platform::x11::fullscreen_req(0x11, 0x22, 0x33, 0x44, false)[24], 0);
}

/// game/model: em 3ª pessoa o bloco da hotbar aparece na mão direita (+12 triângulos, finito, ao lado do corpo na altura da cintura/peito).
#[test] fn bloco_na_mao_3a_pessoa() {
    use rc_game::{anim::Anim, model, player::Player};
    let (mut p, bl) = (Player::default(), rc_world::block::vanilla());
    p.cam = [0.0, 10.0, 0.0]; let a = Anim::new(&p).at(0.5);
    let (sem, com) = (model::player(&p, &a, false), model::player_with(&p, &a, false, rc_world::block::GRASS, &bl));
    assert_eq!(com.indices.len(), sem.indices.len() + 36, "bloco = 6 faces");
    let novos = &com.vertices[sem.vertices.len()..];
    assert!(novos.iter().all(|v| v.pos.iter().all(|c| c.is_finite())));
    let c: Vec<f32> = (0..3).map(|i| novos.iter().map(|v| v.pos[i]).sum::<f32>() / novos.len() as f32).collect();
    assert!(c[1] > 10.4 && c[1] < 11.6 && c[0].hypot(c[2]) < 1.2 && c[0].hypot(c[2]) > 0.2, "posição do bloco: {c:?}");
    assert_eq!(model::player_with(&p, &a, false, 0, &bl).indices.len(), sem.indices.len(), "mão vazia não ganha bloco");
}

/// gfx/gl: layout de `Vertex` = offsets dos atributos GL; matriz sobe em ordem de coluna; GLSL gerado em Rust p/ desktop (1.20) e ES (1.00).
#[test] fn gfx_gpu_info() {
    assert!(rc_gfx::is_software("llvmpipe (LLVM 15.0.7, 256 bits) | 4.5 (Compatibility Profile) Mesa 23.2"));
    assert!(!rc_gfx::is_software("AMD OLAND (LLVM 15.0.7, DRM 2.50.0) | 4.5 (Compatibility Profile) Mesa 23.2"));
    assert_eq!(rc_gfx::short("AMD MARS (LLVM 15, DRM 2.50) | 4.5", 40), "AMD MARS  LLVM 15, DRM 2.50  | 4.5");   // () viram espaço
    assert_eq!(rc_gfx::short("abcdef", 3), "abc");
}
#[test] fn gfx_gl_layout() {
    use rc_gfx::{gl, Vertex};
    let (v, o) = (Vertex::default(), |p: usize, b: usize| p - b);
    let b = &v as *const _ as usize;
    let off = [o(&v.pos as *const _ as usize, b), o(&v.uv as *const _ as usize, b), o(&v.rgba as *const _ as usize, b), o(&v.tile as *const _ as usize, b)];
    assert_eq!((std::mem::size_of::<Vertex>(), off), gl::VERTEX_LAYOUT);
    let mut m = [[0.0f32; 4]; 4]; m[0][3] = 7.0; m[3][0] = 9.0;
    let c = gl::colmajor(&m); assert_eq!((c[12], c[3]), (7.0, 9.0));
    for (es, ui) in [(false, false), (false, true), (true, false), (true, true)] {
        let (v, f) = gl::sources(es, ui, (128, 64));
        assert!(v.contains("gl_Position") && f.contains("gl_FragColor") && f.contains("128.0"), "es={es} ui={ui}");
        assert_eq!(v.starts_with("#version 120"), !es); assert_eq!(f.contains("precision"), es);
    }
}

/// gfx/spirv: módulos bem formados (magic, limite de ids, tamanho de cada instrução). `RC_SPV_OUT=dir` grava `vs.spv`/`fs.spv` p/ `spirv-val`.
#[test] fn gfx_spirv_wellformed() {
    use rc_gfx::spirv;
    for (nome, w) in [("vs", spirv::vertex()), ("fs", spirv::fragment((128, 64)))] {
        assert_eq!(w[0], 0x0723_0203); let bound = w[3];
        let mut i = 5; while i < w.len() { let (n, op) = ((w[i] >> 16) as usize, w[i] & 0xFFFF); assert!(n >= 1 && i + n <= w.len(), "{nome}: op {op} @ {i}"); i += n }
        assert!(bound > 10 && bound < 400, "{nome}: bound {bound}");
        if let Ok(d) = std::env::var("RC_SPV_OUT") { std::fs::write(format!("{d}/{nome}.spv"), w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap() }
    }
}

/// world: terreno infinito — gen_chunk determinístico, stream gera perto/ drop_far descarrega longe (menos editados), blocos novos aparecem.
#[test] fn mundo_infinito() {
    use rc_core::{BlockPos, ChunkPos};
    use rc_world::{block::*, World};
    let k = ChunkPos { x: 1000, z: -777 };
    let (a, b) = (World::gen_chunk(5, k), World::gen_chunk(5, k));
    assert!((0..40).all(|y| a.get(BlockPos::new(16000 + 3, y, -777 * 16 + 5)) == b.get(BlockPos::new(16000 + 3, y, -777 * 16 + 5))) && a.top() > 0);
    let mut w = World::default();
    w.stream(1, ChunkPos { x: 0, z: 0 }, 3, 1000);
    assert!(w.has(ChunkPos { x: 3, z: 0 }) && !w.has(ChunkPos { x: 3, z: 3 }));
    w.set(BlockPos::new(0, 60, 0), STONE);   // chunk editado sai da malha, mas volta com a edição
    let gone = w.drop_far(ChunkPos { x: 40, z: 0 }, 2);
    assert!(gone.len() > 20 && !w.has(ChunkPos { x: 0, z: 0 }) && !w.has(ChunkPos { x: 1, z: 0 }));
    w.drop_far(ChunkPos { x: 0, z: 0 }, 2); assert_eq!(w.get(BlockPos::new(0, 60, 0)), STONE);
    let (mut seen, mut air, mut sub, mut bio) = (std::collections::HashSet::new(), 0u32, 0u32, std::collections::HashSet::new());
    for cx in (-60..60).step_by(3) { for cz in (-60..60).step_by(7) {
        let c = World::gen_chunk(1337, ChunkPos { x: cx, z: cz });
        bio.insert(World::biome(1337, cx * 16, cz * 16));
        for x in 0..16 { for z in 0..16 { let h = World::height(1337, cx * 16 + x, cz * 16 + z); for y in 0..h + 8 {
            let id = c.get(BlockPos::new(cx * 16 + x, y, cz * 16 + z)); seen.insert(id);
            if y > 5 && y < h - 4 { sub += 1; if id == AIR { air += 1 } }
        } } }
    } }
    for id in [GRASS, SAND, STONE, GRAVEL, COAL_ORE, IRON_ORE, GOLD_ORE, DIAMOND_ORE, LOG, LEAVES, BEDROCK] { assert!(seen.contains(&id), "bloco {id} não gerado"); }
    assert!(bio.len() >= 8, "biomas: {bio:?}");
    let f = air as f32 / sub as f32; assert!(f > 0.003 && f < 0.1, "fração de caverna {f}");
}

/// game/inv: cliques do vanilla (pegar/juntar/dividir/trocar/shift/número/duplo), criação log→4 tábuas, fechar devolve a grade, colocar consome, quebrar dropa, GUI.
#[test] fn inventario() {
    use rc_game::inv::*; use rc_world::block::*;
    let mut v = Inventory::filled();
    v.click(0, false, false); assert_eq!((v.cursor, v.s[0].n), (Stack { id: STONE, n: 64, wear: 0 }, 0));   // pega tudo
    v.click(20, true, false); v.click(20, true, false); assert_eq!((v.s[20], v.cursor.n), (Stack { id: STONE, n: 2, wear: 0 }, 62));   // dir: 1 por clique
    v.click(1, false, false); assert_eq!((v.cursor.id, v.s[1].id), (DIRT, STONE));   // troca
    v.click(2, false, false); v.click(5, false, false);   // dirt(cursor) vs grass → troca; depois solta no vazio
    let mut v = Inventory::filled();
    v.click(3, true, false); assert_eq!((v.cursor.n, v.s[3].n), (32, 32));   // metade
    v.click(36, false, false); assert_eq!(v.s[36], Stack::default());   // armadura não aceita
    v.click(3, false, false); assert_eq!(v.s[3].n, 64);
    v.click(0, false, true); assert_eq!((v.s[0].n, v.s[11].id), (0, STONE));   // shift: hotbar → principal
    v.s[CRAFT] = Stack { id: LOG, n: 3, wear: 0 }; v.refresh(); assert_eq!(v.s[OUT], Stack { id: PLANKS, n: 4, wear: 0 });
    v.click(OUT, false, false); assert_eq!((v.cursor, v.s[CRAFT].n), (Stack { id: PLANKS, n: 4, wear: 0 }, 2));
    v.click(OUT, false, true); v.click(OUT, false, true); assert_eq!(v.s[OUT], Stack::default());   // grade vazia, 2 shift-crafts já gastaram os toras
    v.s[CRAFT] = Stack { id: LOG, n: 5, wear: 0 }; v.refresh(); v.close(); assert!(v.s[CRAFT].is_empty() && v.s[..36].iter().any(|s| s.id == LOG));
    let mut v = Inventory::filled(); v.swap_hotbar(9 + 3, 0); assert_eq!(v.s[12].id, STONE);
    let mut v = Inventory::filled(); v.s[5] = Stack::default(); v.s[20] = Stack { id: SAND, n: 5, wear: 0 }; v.s[21] = Stack { id: SAND, n: 7, wear: 0 }; v.cursor = Stack { id: SAND, n: 1, wear: 0 }; v.collect(); assert_eq!(v.cursor.n, 13);
    // colocar consome 1 / quebrar dropa
    let (mut p, mut w) = (rc_game::player::Player::default(), rc_world::World::flat(0));
    p.hotbar.inv = Inventory::filled(); p.hotbar.sync(); p.pos = [0.5, 6.0, 0.5]; p.pitch = 1.5707; let antes = p.hotbar.inv.s[0].n;
    assert!(p.place(&mut w) && p.hotbar.inv.s[0].n == antes - 1);
    p.hotbar.inv.s[0] = Stack::default(); p.hotbar.sync(); assert_eq!(p.hotbar.held(), 0);
    assert_eq!(drop_of(STONE), Some(COBBLE)); assert_eq!(drop_of(LEAVES), None);
    // GUI: cada slot é achado no próprio centro; lote válido
    let (sw, sh) = (854u32, 480u32);
    for table in [0, 1, 2] { for i in 0..N { let Some((x, y)) = slot_xy(i, table) else { continue }; let s = scale(sh); let (ox, oy) = ((sw as f32 - 176.0 * s) / 2.0, (sh as f32 - 166.0 * s) / 2.0);
        assert_eq!(slot_at(sw, sh, ox + (x as f32 + 9.0) * s, oy + (y as f32 + 9.0) * s, table), Some(i), "slot {i}"); } }
    let g = gui(sw, sh, &Inventory::default(), (400.0, 240.0), &vanilla(), false, 0, (0.0, 0.0));
    assert!(g.indices.len() > 300 && g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
}

/// game/menu + core/settings: ESC navega pausa→options→jogo, botões acham o clique no centro, lote válido, opções limitadas e grava/lê texto.
#[test] fn menu_e_opcoes() {
    use rc_core::settings::Settings; use rc_game::menu::*;
    let mut g = rc_game::Game::new(&[]);
    assert_eq!(g.menu, 0); g.esc(); assert_eq!(g.menu, PAUSE); g.menu = GRAPHICS; g.esc(); assert_eq!(g.menu, OPTIONS); g.esc(); assert_eq!(g.menu, PAUSE); g.esc(); assert_eq!(g.menu, 0);
    let st = Settings::default();
    for m in [PAUSE, OPTIONS, GRAPHICS, CONTROLS] { for b in buttons(m, &st, 854, 480) { assert_eq!(hit(m, &st, 854, 480, b.x + b.w / 2.0, b.y + b.h / 2.0), Some(b.id), "{m} {}", b.label); } }
    assert!(buttons(PAUSE, &st, 854, 480).iter().all(|b| b.frac.is_none()));
    assert_eq!((buttons(PAUSE, &st, 854, 480).len(), buttons(OPTIONS, &st, 854, 480).len(), buttons(GRAPHICS, &st, 854, 480).len()), (11, 11, 17));
    assert_eq!(buttons(PERKS, &st, 854, 480).len(), 6);
    assert!(!draw(PERKS, false, &st, 854, 480, (0.0, 0.0)).vertices.is_empty());
    let mut f = Settings::default(); f.step(23, 1); assert_eq!(label(23, &f), "Mostrar FPS: Sim"); assert!(Settings::parse(&f.to_text()).show_fps);
    let mut t = Settings::default(); slide(1, &mut t, 1.0); slide(0, &mut t, 0.0); slide(2, &mut t, 0.5); assert_eq!((t.fov, t.view, t.sens), (110, 2, 125));
    let d = draw(OPTIONS, false, &st, 854, 480, (10.0, 10.0));
    assert!(d.indices.len() > 500 && d.indices.iter().all(|&i| (i as usize) < d.vertices.len()));
    let mut s = Settings::default(); for _ in 0..40 { s.step(0, 1); s.step(2, -1) } assert_eq!((s.view, s.sens), (46, 25));
    s.step(3, 1); assert_eq!(label(3, &s), "FPS máx.: 30"); s.step(6, 1); assert_eq!(label(6, &s), "Gráficos*: OpenGL");
}

/// world: geração em threads (terrain paralelo e `Gen`) é idêntica à síncrona `gen_chunk`.
#[test] fn world_gen_parallel() {
    use rc_core::{BlockPos, ChunkPos};
    use rc_world::{Gen, World};
    let same = |a: &rc_world::Chunk, b: &rc_world::Chunk| (0..16).all(|x| (0..16).all(|z| (0..128).all(|y| { let p = BlockPos::new(x, y, z); a.get(p) == b.get(p) })));
    let w = World::terrain(3, 11);
    let g = Gen::new(11, 3);
    let want: Vec<ChunkPos> = (-2..=2).map(|x| ChunkPos { x, z: 1 }).collect();
    g.request(&want);
    let mut got = 0;
    for _ in 0..2000 { while let Some((cp, c)) = g.try_recv() { assert!(same(&c, &World::gen_chunk(11, cp))); got += 1 } if got == want.len() { break } std::thread::sleep(std::time::Duration::from_millis(5)) }
    assert_eq!(got, want.len());
    for k in [ChunkPos { x: 0, z: 0 }, ChunkPos { x: -3, z: 3 }] { for (dx, dz) in [(1, 1), (7, 9)] { let p = BlockPos::new(k.x * 16 + dx, 70, k.z * 16 + dz); assert_eq!(w.get(p), World::gen_chunk(11, k).get(p)) } }
    assert!(w.has(ChunkPos { x: 3, z: -3 }) && !w.has(ChunkPos { x: 4, z: 0 }));
}

/// game/font: fonte proporcional com minúsculas e acentos; letras estreitas ocupam menos que largas e todo lote é válido.
#[test] fn fonte_proporcional() {
    use rc_game::hud::put_text;
    let mk = |t: &str| { let mut b = rc_gfx::Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 }; put_text(&mut b, 0.0, 0.0, 1.0, t, 0xFFFFFFFF); b };
    let (a, mx) = (mk("a"), |b: &rc_gfx::Batch| b.vertices.iter().map(|v| v.pos[0] as i32).max().unwrap_or(0));
    assert!(a.indices.len() > 0 && mk("a").vertices.len() != mk("A").vertices.len());
    assert!(mx(&mk("iiii")) < mx(&mk("mmmm")) && mx(&mk("11x")) == mx(&mk("88x")));   // dígitos fixos, letras proporcionais
    for t in ["Ação áéíóú ãõ çñ ÁÉÍÓÚ ÃÕ Ç gjpqy, f(t)=1+2!?'", " ", ""] { let b = mk(t); assert!(b.indices.iter().all(|&i| (i as usize) < b.vertices.len())); }
    assert!(mk("é").vertices.len() > mk("e").vertices.len() && mk("ç").vertices.len() > mk("c").vertices.len());
}

#[test] fn lod_malha_simplificada() {
    // o LOD cobre o mesmo terreno com muito menos geometria, índices válidos e normais coerentes (topo para cima)
    let (bl, w) = (rc_world::block::vanilla(), rc_world::World::terrain(2, 7));
    let cp = rc_core::ChunkPos { x: 0, z: 0 };
    let (full, lo) = (rc_game::mesh::chunk(&w, &bl, cp), rc_game::lod::chunk(&w, &bl, cp, 2));
    assert!(rc_game::lod::chunk(&w, &bl, cp, 1).vertices.len() < full.vertices.len() && rc_game::lod::chunk(&w, &bl, cp, 3).vertices.len() <= lo.vertices.len());   // mais longe = menos geometria
    assert!(!lo.indices.is_empty() && lo.vertices.len() * 5 < full.vertices.len(), "lod {} vs full {}", lo.vertices.len(), full.vertices.len());
    assert!(lo.indices.iter().all(|&i| (i as usize) < lo.vertices.len()) && lo.indices.len() % 3 == 0);
    let (mut up, mut axis) = (0, 0);
    for t in lo.indices.chunks(3) {
        let (a, b, c) = (lo.vertices[t[0] as usize].pos, lo.vertices[t[1] as usize].pos, lo.vertices[t[2] as usize].pos);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if n[1] > 0.0 && n[0] == 0.0 && n[2] == 0.0 { up += 1 }
        if n.iter().filter(|x| **x != 0.0).count() == 1 { axis += 1 }
    }
    assert_eq!(axis, lo.indices.len() / 3);   // toda face é alinhada a um eixo
    assert!(up >= 8, "faces de topo para cima: {up}");   // 16 células x 2 triângulos = 32 (>= 16 por segurança)
}

/// save: ida e volta dos chunks editados + jogador; seed errada ou arquivo cortado não mexem no mundo.
#[test] fn world_save() {
    use rc_world::{block::*, SavedPlayer, World};
    let f = std::env::temp_dir().join(format!("rc-save-{}", std::process::id()));
    let (a, b) = (BlockPos::new(-17, 70, 33), BlockPos::new(3, 0, 3));
    let mut w = World::default(); w.set(a, DIRT); w.set(b, GRASS);
    let p = SavedPlayer { pos: [1.5, 70.0, -3.5], yaw: 1.0, pitch: -0.5, flying: true, creative: false };
    w.save(&f, 7, &p).unwrap(); assert!(!w.unsaved);
    let mut r = World::default();
    assert!(r.load(&f, 8).is_err()); assert_eq!(r.get(a), AIR);
    assert_eq!(r.load(&f, 7).unwrap(), p); assert_eq!((r.get(a), r.get(b)), (DIRT, GRASS));
    r.drop_far(rc_core::ChunkPos { x: 100, z: 100 }, 1); assert_eq!(r.get(a), AIR); r.drop_far(a.chunk(), 1); assert_eq!(r.get(a), DIRT);
    // level.dat + region/r.X.Z.rcr
    let m = std::fs::read(f.join("region/r.-1.0.rcr")).unwrap(); assert!(m.starts_with(b"RCR1") && m.len() > 4100);
    let m = std::fs::read(f.join("region/r.0.0.rcr")).unwrap(); assert!(m.starts_with(b"RCR1"));
    let d = std::fs::read(f.join("level.dat")).unwrap(); assert_eq!(d[..2], [0x1f, 0x8b]);
    std::fs::write(f.join("level.dat"), &d[..d.len() - 3]).unwrap();
    let mut c = World::default(); assert!(c.load(&f, 7).is_err()); assert_eq!(c.get(a), AIR);
    let _ = std::fs::remove_dir_all(&f);
}

/// o jogo grava ao sair e volta na mesma posição.
#[test] fn game_save() {
    let f = std::env::temp_dir().join(format!("rc-game-{}", std::process::id()));
    let mut g = rc_game::Game::new(&[]);
    g.open_save(f.clone()); g.player.pos = [200.5, 120.0, -90.5]; g.player.flying = true; g.save();
    let mut h = rc_game::Game::new(&[]);
    h.open_save(f.clone());
    assert_eq!((h.player.pos, h.player.flying), ([200.5, 120.0, -90.5], true));
    assert!(h.world.get(rc_core::BlockPos::new(200, 0, -91)) != 0, "chão carregado no destino");
    let _ = std::fs::remove_dir_all(&f);
}

#[test] fn autosave_copia_pendencias() {
    let mut w = rc_world::World::default();
    w.unsaved = true;
    let mut job = w.take_save();
    assert!(!w.unsaved);
    let d = std::env::temp_dir().join(format!("rc_job_{}", std::process::id()));
    job.save(&d, 1, &rc_world::SavedPlayer { pos: [0.0; 3], yaw: 0.0, pitch: 0.0, flying: false, creative: false }).unwrap();
    w.retry_save(job);
    assert!(w.unsaved);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn folhas_transparentes() {
    let t = rc_gfx::atlas::base("leaves_oak").unwrap();
    let vaos = t.iter().filter(|&&c| c >> 24 == 0).count();
    assert!(vaos > 20 && vaos < 128, "vãos: {vaos}");
    use rc_gfx::atlas::{pixels, NAMES, STRIDE};
    for (i, p) in pixels().chunks(STRIDE).enumerate() {
        let n = NAMES[i / 4];
        assert_eq!(p[..256].iter().any(|&c| c >> 24 == 0), n == "fire" || n.starts_with("glass_") || n.starts_with("sapling_") || n.starts_with("leaves_") || n.starts_with("tallgrass") || n.starts_with("wheat_") || n.starts_with("beet_") || n.starts_with("carrot_") || n.starts_with("potato_") || n == "reeds" || n.starts_with("flower_") || (17..21).contains(&(i / 4)), "alfa em {n}");
    }
}

/// sem foco: FPS limitado e teclas/ataque soltos; com foco volta ao limite do usuário.
#[test] fn unfocused_saves_resources() {
    use rc_platform::Event;
    let mut g = rc_game::Game::new(&[]);
    let normal = g.fps_cap();
    g.handle(Event::Focus(false));
    assert!(g.fps_cap() > 0 && g.fps_cap() <= rc_game::UNFOCUSED_FPS);
    g.handle(Event::Focus(true));
    assert_eq!(g.fps_cap(), normal);
}

/// menu inicial: Opções abre e volta ao menu (não à pausa); o ponteiro solto clica onde está.
#[test] fn title_menu_free_mouse() {
    use rc_game::menu::*; use rc_platform::Event;
    let mut g = rc_game::Game::new(&[]);
    g.title = true; g.menu = MAIN;
    g.handle(Event::Resize { w: 854, h: 480 });
    let b = buttons(MAIN, &rc_core::settings::get(), 854, 480).into_iter().find(|b| b.id == OPTS).unwrap();
    g.handle(Event::MousePos { x: b.x + 2.0, y: b.y + 2.0 });
    g.handle(Event::Button { btn: 0, down: true });
    assert_eq!(g.menu, OPTIONS);
    g.esc();
    assert_eq!(g.menu, MAIN);
}

/// telas: cria mundo com semente, ele aparece na lista, pode ser jogado e excluído.
#[test] fn world_list_create_play_delete() {
    use rc_game::menu::*; use rc_platform::Event;
    let root = std::env::temp_dir().join(format!("rc-worlds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let new = || { let mut g = rc_game::Game::new(&[]); g.root = Some(root.clone()); g.title = true; g.menu = MAIN; g };
    let mut g = new();
    g.menu_click(SINGLE); g.menu_click(CREATE_NEW);
    g.menu_click(FIELD + 1);
    for c in "42".bytes() { g.handle(Event::Key { code: c as u32, down: true }); }
    g.menu_click(CREATE_OK);
    assert_eq!((g.menu, g.seed, g.title), (0, 42, false));
    let w = rc_game::worlds(&root);
    assert_eq!((w.len(), w[0].2), (1, 42));
    let mut g = new();
    g.menu_click(SINGLE); g.menu_click(WORLD); g.menu_click(PLAY);
    assert_eq!((g.menu, g.seed), (0, 42));
    let mut g = new();
    g.menu_click(SINGLE); g.menu_click(WORLD); g.menu_click(DELETE_ASK); g.menu_click(DELETE_OK);
    assert!(rc_game::worlds(&root).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

/// world: há grama e flores, sempre sobre grama, e elas sobrevivem ao save (ids vanilla).
#[test] fn plants_on_grass() {
    use rc_core::BlockPos; use rc_world::{block::*, World};
    let w = World::terrain(6, 1337);
    let mut seen = [0u32; 3];
    for x in -96..96 { for z in -96..96 { for y in 40..130 {
        let id = w.get(BlockPos::new(x, y, z));
        if id == CANE { let u = w.get(BlockPos::new(x, y - 1, z)); assert!([GRASS, SAND, CANE].contains(&u)); continue }
        if is_crop(id) { assert_eq!(w.get(BlockPos::new(x, y - 1, z)), FARMLAND); continue }
        if is_plant(id) { assert_eq!(w.get(BlockPos::new(x, y - 1, z)), GRASS); seen[if id == TALL_GRASS { 0 } else { assert!(is_flower(id)); if id >= FLOWER0 { 2 } else { 1 } }] += 1 }
    } } }
    assert!(seen[0] > 100 && seen[1] > 0 && seen[2] > 0, "{seen:?}");
}

#[test] fn escada_de_canto() {
    use rc_world::block::*;
    // escada subindo p/ +x (variante 0); vizinha subindo p/ +z (2)
    let near = |at: (i32, i32), id: u16| move |dx: i32, dz: i32| if (dx, dz) == at { id } else { AIR };
    let (a, z) = (STAIR0, STAIR0 + 2);
    let (b, n) = boxes_in(a, near((1, 0), z));   // à frente: canto externo (só um quarto em cima)
    assert_eq!((n, b[1]), (2, [0.5, 0.5, 0.5, 1.0, 1.0, 1.0]));
    let (b, n) = boxes_in(a, near((-1, 0), z));   // atrás: canto interno (degrau + quarto)
    assert_eq!((n, b[1], b[2]), (3, [0.5, 0.5, 0.0, 1.0, 1.0, 1.0], [0.0, 0.5, 0.5, 0.5, 1.0, 1.0]));
    assert_eq!(boxes_in(a, near((1, 0), z + 4)), boxes(a));   // metades diferentes não juntam
    assert_eq!(boxes_in(a, near((1, 0), a)), boxes(a));
}

#[test] fn madeiras_lajes_escadas() {
    use rc_world::block::*;
    let bl = vanilla();
    assert_eq!(bl.len() as u16, rc_world::block::DECOR_END);
    assert_eq!(bl.id("spruce_log"), Some(WOOD0));
    assert_eq!(bl.id("oak_slab"), Some(SLAB0));
    assert_eq!(bl.id("oak_stairs_0"), Some(STAIR0));
    assert_eq!(bl.id("brick_stairs_7"), Some(BLOCKS_END - 1));
    for id in WOOD0..BLOCKS_END { assert!(rc_gfx::atlas::tile(bl.get(id).tex, 0) != 0, "{id}"); assert!(!rc_game::hud::item_name(id).is_empty()) }
    assert_eq!(rc_game::inv::drop_of(SLAB0 + 1), Some(SLAB0));
    assert_eq!(rc_game::inv::drop_of(STAIR0 + 7), Some(STAIR0 + 2));
    assert_eq!(rc_game::inv::drop_of(WOOD0 + 2), Some(WOOD0));
    let mut w = rc_world::World::flat(1);
    w.set(rc_core::BlockPos::new(0, 4, 0), SLAB0);
    // raio passa por cima da laje e, vindo de cima, para na altura 4.5
    assert!(w.raycast([-2.0, 4.8, 0.5], [1.0, 0.0, 0.0], 5.0).is_none());
    let h = w.raycast([0.5, 6.0, 0.5], [0.0, -1.0, 0.0], 5.0).unwrap();
    assert_eq!((h.pos.y, h.prev.y), (4, 5));
    assert!((h.fy - 0.5).abs() < 0.01);
}

#[test]
fn drops_no_chao() {
    use rc_world::block::COBBLE;
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(1);
    g.player.pos = [20.0, 4.0, 20.0];
    g.player.prev = g.player.pos;
    g.spawn_drop(COBBLE, [0.5, 6.0, 0.5]);
    g.spawn_drop(rc_world::block::ITEM_END, [0.5, 6.0, 0.5]); // id inválido é ignorado
    assert_eq!(g.drops.len(), 1);
    for _ in 0..40 { g.tick() }
    assert_eq!(g.drops.len(), 1);
    assert!((g.drops[0].pos[1] - 4.0).abs() < 0.01, "{:?}", g.drops[0]);
    g.player.pos = [0.5, 4.0, 0.5];
    g.player.prev = g.player.pos;
    for _ in 0..3 { g.tick() }
    assert!(g.drops.is_empty());
}
fn planta(tile: u16) -> bool { let n = rc_gfx::atlas::NAMES[(tile as usize - 1) / 4]; ["tallgrass", "flower", "torch"].iter().any(|p| n.starts_with(p)) }

#[test]
fn cor_de_transicao() {
    use rc_gfx::atlas::{blend, tile, tinted};
    assert_eq!((blend(0, 1), blend(9, 8), blend(3, 3)), (10, 54, 3));
    for t in 1..=54 { let n = tinted("grass_top", t); assert!(n.ends_with(&format!("@{}", t - 1)) && tile(n, 0) != 0, "{t}") }
}

#[test]
fn agua_neve_q_e_drops_salvos() {
    use rc_world::block::{COBBLE, SNOW, WATER};
    let (mut agua, mut neve) = (false, false);
    for i in 0..4000 { let c = rc_world::World::gen_chunk(1337, rc_core::ChunkPos { x: i % 80 * 3 - 120, z: i / 80 * 5 - 125 });
        for x in 0..16 { for z in 0..16 { let cp = (i % 80 * 3 - 120, i / 80 * 5 - 125); for y in [62, 63, 64, 65, 66, 68, 70] { let id = c.get(rc_core::BlockPos::new(cp.0 * 16 + x, y, cp.1 * 16 + z)); agua |= id == WATER; neve |= id == SNOW; } } }
        if agua && neve { break } }
    assert!(agua && neve, "água {agua} neve {neve}");
    let dir = std::env::temp_dir().join(format!("rc_drops_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = rc_game::Game::new(&[]);
    g.open_save(dir.clone());
    g.player.creative = false;
    g.player.hotbar.inv.give(COBBLE); g.player.hotbar.sync();
    g.player.hotbar.select(g.player.hotbar.slots.iter().position(|&s| s == COBBLE).unwrap());
    g.throw_held();
    assert_eq!(g.drops.len(), 1);
    g.save();
    let mut h = rc_game::Game::new(&[]);
    h.open_save(dir.clone());
    assert_eq!(h.drops.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn morte_solta_pilhas_e_renasce() {
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(1);
    g.player.pos = [0.5, 4.0, 0.5]; g.player.prev = g.player.pos;
    g.player.hotbar.inv = rc_game::inv::Inventory::filled(); g.player.hotbar.sync();
    g.player.damage(20); g.tick();
    assert_eq!((g.menu, g.drops.len(), g.drops[0].n), (rc_game::menu::DEAD, 11, 64));
    g.menu_click(rc_game::menu::RESPAWN);
    assert_eq!((g.menu, g.player.vit.health), (0, 20));
}

/// game/anim+model: nado, voo e queda alta ligam pelo estado do jogador e a geometria continua finita.
#[test] fn animacoes_estados() {
    use rc_game::{anim::Anim, model, player::Player};
    for (nome, wet, flying, dy) in [("nado", true, false, 0.0f32), ("voo", false, true, 0.0), ("queda", false, false, -1.0)] {
        let mut p = Player::default(); p.wet = wet; p.flying = flying; p.ground = false; let mut a = Anim::new(&p);
        for _ in 0..20 { p.prev = p.pos; p.pos[1] += dy; p.pos[2] += 0.2; a.tick(&p, false) }
        let s = a.at(0.5);
        assert!(match nome { "nado" => s.swim > 0.9, "voo" => s.fly > 0.9, _ => s.vy < -0.9 && s.air > 0.9 }, "{nome}");
        assert!(model::player(&p, &s, false).vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite())), "{nome}: NaN");
        p.ground = true; p.wet = false; p.flying = false; p.prev = p.pos; a.tick(&p, false);
        if nome == "queda" { assert!(a.cur.land > 0.9, "impacto: {}", a.cur.land) }
    }
}

#[test]
fn corpo_apodrece_e_e_depenado() {
    use rc_world::block::*;
    let mut g = rc_game::Game::new(&[]);
    for _ in 0..60 { g.tick() }
    let p = g.player.pos;
    g.spawn_drop(DEAD_HEN, [p[0] + 8.0, p[1], p[2]]);
    for (age, next) in [(2400, ROTTEN), (1200, BONE)] { g.drops[0].age = age; g.tick(); assert_eq!(g.drops[0].item, next); }
    g.drops.clear();
    g.player.hotbar.inv.s[0] = rc_game::inv::Stack { id: ITEM0, n: 1, wear: 0 }; g.player.hotbar.select(0); g.player.hotbar.sync();
    g.spawn_drop(DEAD_HEN, [p[0], p[1], p[2] + 1.0]);
    for _ in 0..30 { g.tick() }
    assert_eq!(g.drops.len(), 1, "com espada o corpo fica no chao");
    let (t, q) = (g.drops[0].pos, g.player.pos);
    let v = [t[0] - q[0], t[1] + 0.2 - q[1] - g.player.eye_h(), t[2] - q[2]];
    g.player.yaw = (-v[0]).atan2(v[2]); g.player.pitch = (-v[1]).atan2(v[0].hypot(v[2]));
    for _ in 0..3 { assert!(g.dress()) }
    let mut ids: Vec<u16> = g.drops.iter().map(|d| d.item).collect(); ids.sort();
    assert_eq!(ids, [RAW_CHICKEN, FEATHER]);
}

#[test]
fn sementes_sao_itens_com_nome_e_desenho() {
    for id in rc_world::block::SEEDS {
        assert!(rc_world::block::is_item(id));
        assert!(rc_game::hud::item_name(id).starts_with("Sementes"));
        assert!(rc_game::hud::sprite(id).iter().any(|&c| c != 0));
    }
}

#[test]
fn quatro_tabuas_fazem_bancada() {
    use rc_game::inv::*;
    let mut v = Inventory::default();
    for k in 0..4 { v.s[CRAFT + k] = Stack { id: rc_world::block::PLANKS, n: 1, wear: 0 } }
    v.refresh();
    assert_eq!(v.s[OUT], Stack { id: rc_world::block::CRAFT_TABLE, n: 1, wear: 0 });
}

#[test]
fn fornalha_receita_e_fundicao() {
    use rc_game::{furnace::*, inv::*};
    use rc_world::block::*;
    let mut v = Inventory::default();
    for k in 0..8 { v.s[CRAFT + k] = Stack { id: COBBLE, n: 1, wear: 0 } }
    v.refresh();
    assert_eq!(v.s[OUT], Stack { id: FURNACE, n: 1, wear: 0 });
    let mut f = Furnace { s: [Stack { id: IRON_ORE, n: 2, wear: 0 }, Stack { id: COAL_ORE, n: 1, wear: 0 }, Stack::default()], ..Default::default() };
    for _ in 0..COOK * 2 { f.tick(); }
    assert_eq!(f.s, [Stack::default(), Stack::default(), Stack { id: IRON_INGOT, n: 2, wear: 0 }]);
}

#[test]
fn carregamento_e_descarte_de_faces() {
    let mut b = rc_gfx::Batch { pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0, secs: vec![6, 12, 18, 24, 30, 36], hide: 0, skip: 0, links: vec![] };
    assert_eq!(b.ranges(42).collect::<Vec<_>>(), [(0, 42)]);
    b.hide = 0b010101;
    assert_eq!(b.ranges(42).collect::<Vec<_>>(), [(6, 12), (18, 24), (30, 42)]);
    let mut g = rc_game::Game::new(&[]);
    let mut gfx = rc_gfx::create(160, 120, None);
    g.loading = true;
    let t = std::time::Instant::now();
    let mut quadros = 0;
    while g.loading && t.elapsed().as_secs() < 60 { g.tick(); g.frame(gfx.as_mut()); quadros += 1; std::thread::sleep(std::time::Duration::from_millis(1)) }
    assert!(!g.loading && quadros > 1, "carregamento não terminou ({quadros} quadros)");
}

#[test]
fn volume_de_efeitos_separado() {
    use rc_core::settings::Settings;
    let mut s = Settings::default();
    assert_eq!(s.sfx, 100);
    s.step(18, -1);
    assert_eq!((s.sfx, s.music), (90, 50));
    assert_eq!(Settings::parse(&s.to_text()).sfx, 90);
}

#[test]
fn arrastar_divide_a_pilha() {
    use rc_game::inv::*;
    let mut v = Inventory::default();
    v.cursor = Stack { id: rc_world::block::PLANKS, n: 10, wear: 0 };
    v.spread(&[0, 1, 2], false);
    assert_eq!((v.s[0].n, v.s[1].n, v.s[2].n, v.cursor.n), (3, 3, 3, 1));
    v.spread(&[3], true);
    assert_eq!((v.s[3].n, v.cursor.n), (1, 0));
}

#[test]
fn boi_e_porco_tem_cortes_que_assam() {
    use rc_world::block::*;
    for k in 0..CUTS_N {
        assert_eq!(rc_game::furnace::result(MEAT0 + k), Some(MEAT0 + CUTS_N + k));
    }
    for id in MEAT0..=PIG_EGG {
        assert!(is_item(id) && !rc_game::hud::item_name(id).is_empty());
        assert!(rc_game::hud::sprite(id).iter().any(|&c| c != 0));
    }
    let mut b = rc_gfx::Batch { pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] };
    for kind in [3, 4] { rc_game::chicken::Chicken::of(kind, [0.0; 3], 1).mesh(&mut b, 0.5, 1.0, true) }
    assert!(!b.indices.is_empty());
}

#[test] fn animais_salvam_e_voltam() {
    let d = std::env::temp_dir().join(format!("rc-bichos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut g = rc_game::Game::new(&[]);
    g.open_save(d.clone());
    g.chickens.push(rc_game::chicken::Chicken::of(3, [1.5, 80.0, 2.5], 7));
    g.save();
    let mut h = rc_game::Game::new(&[]);
    h.open_save(d.clone());
    assert_eq!(h.chickens.iter().map(|c| (c.kind, c.pos)).collect::<Vec<_>>(), [(3, [1.5, 80.0, 2.5])]);
    let _ = std::fs::remove_dir_all(d);
}

#[test] fn animais_nascem_na_grama() {
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(4);
    g.player.pos = [0.5, 80.0, 0.5];
    for s in 0..400u32 { g.spawn_animals(s.wrapping_mul(2654435761)) }
    use rc_game::chicken::{Chicken, MAX, MAX_NEAR};
    assert!(!g.chickens.is_empty() && g.chickens.len() <= MAX_NEAR, "perto: {}", g.chickens.len());
    let near = g.chickens.len();
    g.chickens.extend((0..200).map(|i| Chicken::of(3, [500.0, 5.0, 500.0], i)));
    g.spawn_animals(1);
    assert!(g.chickens.len() <= MAX && g.chickens.iter().filter(|c| c.pos[0] < 100.0).count() >= near, "save lotado encolhe pelos distantes");
    assert!(g.chickens.iter().all(|c| c.pos[0].hypot(c.pos[2]) >= 14.0));
    for s in 0..400u32 { g.spawn_people(s.wrapping_mul(2246822519)) }
    assert!(!g.people.is_empty() && g.people.len() <= 3);
}

#[test] fn folhas_por_madeira() {
    use rc_world::block::*;
    let bl = vanilla();
    for i in 0..5 {
        let id = leaves_of(WOOD0 + 4 * i);
        assert!(is_leaves(id) && like(id) == LEAVES && rc_game::inv::drop_of(id).is_none());
        assert!(rc_gfx::atlas::base(bl.get(id).tex).is_some());
    }
    let d = std::env::temp_dir().join(format!("rc-folhas-{}", std::process::id()));
    let p = rc_core::BlockPos::new(1, 5, 1);
    let player = rc_world::SavedPlayer { pos: [0.0; 3], yaw: 0.0, pitch: 0.0, flying: false, creative: false };
    let mut w = rc_world::World::flat(0);
    for i in 0..5 { w.set(rc_core::BlockPos::new(i, 5, 1), LEAF0 + i as u16) }
    w.save(&d, 1, &player).unwrap();
    let mut r = rc_world::World::default();
    r.load(&d, 1).unwrap();
    for i in 0..5 { assert_eq!(r.get(rc_core::BlockPos::new(i, 5, p.z)), LEAF0 + i as u16) }
    let _ = std::fs::remove_dir_all(d);
}

#[test] fn teto_de_laje_escurece_embaixo() {
    use rc_world::block::*;
    let (bl, mut w) = (vanilla(), rc_world::World::flat(1));
    for x in -8..24 { for z in -8..24 { w.set(rc_core::BlockPos::new(x, 8, z), SLAB0 + 1) } }   // teto de lajes altas
    let b = rc_game::mesh::chunk(&w, &bl, rc_core::ChunkPos { x: 0, z: 0 });
    let luz = |y: f32| b.vertices.iter().filter(|v| v.pos[1] == y && (6.0..10.0).contains(&v.pos[0]) && (6.0..10.0).contains(&v.pos[2])).map(|v| v.rgba >> 8 & 255).max().unwrap();
    assert!(luz(8.5) < luz(9.0), "{} {}", luz(8.5), luz(9.0));
}

#[test] fn aba_de_ovos_de_spawn() {
    use rc_game::inv::{creative_at, Pick};
    use rc_world::block::*;
    let pontos = || (0..854).step_by(4).flat_map(|x| (0..480).step_by(4).map(move |y| (x as f32, y as f32)));
    assert!(pontos().any(|(x, y)| creative_at(854, 480, 0, x, y) == Pick::Tab(6)), "aba clicável");
    for egg in [CHICKEN_EGG, COW_EGG, PIG_EGG] { assert!(pontos().any(|(x, y)| creative_at(854, 480, 6, x, y) == Pick::Item(egg))) }
}

/// Uma pessoa corta árvores naturais até ter madeira e ergue a casa; tronco sem folhas (construção) fica.
#[test] fn pessoa_corta_arvores_e_constroi_casa() {
    use rc_core::BlockPos;
    use rc_game::people::{plan, Person, HOUSE};
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    for i in 0..10 {
        let (x, z) = (-18 + i * 4, 9);
        for y in 4..9 { w.set(BlockPos::new(x, y, z), LOG) }
        w.set(BlockPos::new(x, 9, z), LEAVES);
    }
    w.set(BlockPos::new(3, 4, 2), LOG);
    let mut p = Person::new([0.5, 4.0, 0.5], true, 7);
    for _ in 0..6000 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); pega(&mut p, &mut w); if p.done() { break } }
    assert!(p.done(), "obra parada em {} de {HOUSE}, madeira {}", p.built, p.units());
    let house = plan(p.site.unwrap());
    assert!(house.len() <= HOUSE);
    assert!(house.iter().all(|&(q, id)| w.get(q) == id || is_planks(id) && is_planks(w.get(q))), "faltando: {:?}", house.iter().filter(|&&(q, id)| w.get(q) != id).collect::<Vec<_>>());
    // nenhuma torre sobrou
    let c = p.site.unwrap();
    for x in -3..8 { for z in -3..8 { let q = BlockPos::new(c.x + x, c.y, c.z + z); assert!(house.iter().any(|b| b.0 == q) || w.get(q) != PLANKS, "torre em {q:?}") } }
    assert_eq!(w.get(BlockPos::new(3, 4, 2)), LOG, "não mexe em tronco sem folhas");
}

#[test]
fn pessoa_contorna_parede_e_olha_o_jogador() {
    use rc_core::BlockPos;
    use rc_game::{path, people::{Person, HOUSE}};
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    for x in -6..=6 { for y in 4..7 { w.set(BlockPos::new(x, y, 4), PLANKS) } }
    let way = path::find(&w, &bl, [0, 4, 0], [0.5, 9.5], 0.8);
    assert_eq!(way.last(), Some(&[0, 4, 9]));
    assert!(way.iter().all(|c| !(c[2] == 4 && c[0].abs() <= 6)), "atravessou a parede");
    for y in 4..9 { w.set(BlockPos::new(0, y, 9), LOG) }
    w.set(BlockPos::new(0, 9, 9), LEAVES);
    let mut p = Person::new([0.5, 4.0, 0.5], false, 3);
    for _ in 0..600 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); pega(&mut p, &mut w); if p.units() > 0 { break } }
    assert!(p.units() > 0, "parou em {:?}", p.body.pos);
    p.built = HOUSE;
    let me = [p.body.pos[0] + 2.0, p.body.pos[1], p.body.pos[2]];
    let (mut crouched, mut last) = (false, p.body.yaw);
    for _ in 0..30 {
        p.tick(&mut w, &bl, &[], me);
        crouched |= p.body.sneak;
        assert!((p.body.yaw - last).abs() <= 0.51, "virou de estalo");
        last = p.body.yaw;
    }
    assert!(crouched && !p.body.sneak, "cumprimento");
    assert!((p.body.yaw + std::f32::consts::FRAC_PI_2).abs() < 0.1, "yaw {}", p.body.yaw);
}

#[test]
fn pessoa_quebra_as_folhas_da_arvore() {
    use rc_core::BlockPos;
    use rc_game::people::Person;
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    let leaves: Vec<_> = (-2..=2).flat_map(|x| (-2..=2).map(move |z| BlockPos::new(x, 8, 6 + z))).collect();
    for &q in &leaves { w.set(q, LEAVES) }
    for y in 4..8 { w.set(BlockPos::new(0, y, 6), LOG) }
    let mut p = Person::new([0.5, 4.0, 0.5], false, 5);
    for _ in 0..900 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); pega(&mut p, &mut w) }
    let left = leaves.iter().filter(|&&q| w.get(q) == LEAVES).count();
    assert_eq!(left, 0, "sobraram {left} folhas");
}

#[test]
fn pessoa_sai_das_folhas() {
    use rc_core::BlockPos;
    use rc_game::people::Person;
    use rc_world::block::*;
    let bl = vanilla();
    // presa num bloco de folhas, e em cima de uma copa alta
    for start in [4.0, 10.0] {
        let mut w = rc_world::World::flat(2);
        for x in -3..=3 { for z in -3..=3 { for y in 4..10 { if start == 4.0 || y > 7 { w.set(BlockPos::new(x, y, z), LEAVES) } } } }
        if start == 4.0 { for y in 4..6 { w.set(BlockPos::new(0, y, 0), AIR) } }
        for y in 4..8 { w.set(BlockPos::new(0, y, 9), LOG) }
        w.set(BlockPos::new(0, 8, 9), LEAVES);
        let mut p = Person::new([0.5, start, 0.5], true, 9);
        for _ in 0..1500 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); pega(&mut p, &mut w); if p.units() > 0 { break } }
        assert!(p.units() > 0, "presa em {:?} (início {start})", p.body.pos);
    }
}

#[test]
fn pessoa_dorme_em_casa_a_noite() {
    use rc_core::BlockPos;
    use rc_game::people::{plan, Person, HOUSE};
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    let c = BlockPos::new(3, 4, 3);
    for (q, id) in plan(c) { w.set(q, id) }
    let mut p = Person::new([-6.5, 4.0, 12.5], true, 11);
    (p.site, p.built, w.time) = (Some(c), HOUSE, 14000);
    for _ in 0..900 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]) }
    assert_eq!(p.body.pose, 4, "não dormiu, está em {:?}", p.body.pos);
    assert!((p.body.pos[0] - 5.5).abs() < 1.0 && (p.body.pos[2] - 5.5).abs() < 1.0, "fora de casa {:?}", p.body.pos);
    w.time = 24000;
    p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); pega(&mut p, &mut w);
    assert_eq!(p.body.pose, 0);
}

#[test]
fn pessoa_reage_a_golpes() {
    use rc_game::people::Person;
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    let mut p = Person::new([0.5, 4.0, 0.5], false, 13);
    for _ in 0..5 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]) }
    let me = [p.body.pos[0], p.body.pos[1], p.body.pos[2] - 2.0];
    let z = p.body.pos[2];
    p.hit(me);
    for _ in 0..15 { p.tick(&mut w, &bl, &[], me) }
    assert!(p.body.pos[2] > z + 0.5, "sem empurrão");
    p.hit(me); p.hit(me);
    for _ in 0..80 { p.tick(&mut w, &bl, &[], me) }
    assert!(p.body.pos[2] - me[2] > 8.0, "não fugiu: {:?}", p.body.pos);
}

/// Sem o jogo, todo tronco quebrado vai direto para a pessoa.
fn pega(p: &mut rc_game::people::Person, w: &mut rc_world::World) {
    for (_, q, id) in std::mem::take(&mut p.body.felled) { w.set(q, rc_world::block::AIR); if rc_world::block::is_log(id) { p.gain(id, 1) } }
    for (_, id) in std::mem::take(&mut p.broke) { if rc_world::block::is_log(id) { p.gain(id, 1) } }
}

#[test]
fn pessoa_recolhe_o_que_quebra() {
    use rc_core::BlockPos;
    use rc_game::people::Person;
    use rc_world::block::*;
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(2);
    g.player.pos = [30.0, 4.0, 30.0];
    for y in 4..8 { g.world.set(BlockPos::new(0, y, 6), LOG) }
    g.world.set(BlockPos::new(0, 8, 6), LEAVES);
    g.people.push(Person::new([0.5, 4.0, 0.5], false, 5));
    for _ in 0..900 { g.tick() }
    assert_eq!(g.people[0].units(), 16, "parou em {:?}", g.people[0].body.pos);
}

/// Os três telhados aparecem, e cada um é construído até o fim.
#[test]
fn casas_variadas() {
    use rc_core::BlockPos;
    use rc_game::people::{design, plan, Person};
    use rc_world::block::*;
    let bl = vanilla();
    for roof in 0..3 {
        let c = (3..99).map(|x| BlockPos::new(x, 4, 3)).find(|&c| design(c).0 == roof).unwrap();
        let mut w = rc_world::World::flat(2);
        let mut p = Person::new([c.x as f32 - 3.5, 4.0, 0.5], false, 5);
        p.site = Some(c);
        p.gain(LOG, 60);
        for _ in 0..6000 { p.tick(&mut w, &bl, &[], [-40.0, 4.0, -40.0]); if p.done() { break } }
        assert!(p.done(), "telhado {roof}: {} de {}", p.built, plan(c).len());
        assert!(plan(c).iter().all(|b| w.get(b.0) != AIR), "buraco no telhado {roof}");
    }
}

/// Dois vizinhos: casas em lotes, poço com água feito em conjunto e ruas de terra.
#[test]
fn pessoas_formam_vila() {
    use rc_core::BlockPos;
    use rc_game::people::{path_to, well, well_at, Person};
    use rc_world::block::*;
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(2);
    g.player.pos = [-12.0, 4.0, -20.0];
    for x in [0.5, 3.5] { let mut p = Person::new([x, 4.0, 0.5], false, x as u32 + 5); p.gain(LOG, 64); p.gain(LOG, 40); g.people.push(p) }
    for _ in 0..12000 { g.world.time = 1000; g.tick() }
    let v = g.people[0].village.unwrap();
    assert_eq!(g.people[1].village, Some(v));
    assert_ne!(g.people[0].site, g.people[1].site);
    assert!(well(well_at(v)).iter().all(|b| g.world.get(b.0) != AIR), "poço incompleto");
    assert_eq!(g.world.get(BlockPos::new(v.x, v.y - 1, v.z)), WATER);
    for p in &g.people[..2] {   // quem chegou sozinho depois ainda está em obra
        assert!(p.done() && p.tower.is_empty(), "casa parada em {}", p.built);
        let road = path_to(p.site.unwrap(), v);
        let left: Vec<_> = road.iter().filter(|&&(x, z)| g.world.get(BlockPos::new(x, v.y - 1, z)) == GRASS).collect();
        assert!(left.is_empty(), "rua sem terra: {left:?}");
    }
}

/// Num buraco sobe colocando blocos; atrás de um muro de pedra, abre passagem; ao ver o jogador, acena.
#[test]
fn pessoa_sai_quando_fica_presa_e_acena() {
    use rc_core::BlockPos;
    use rc_game::people::Person;
    use rc_world::block::*;
    let bl = vanilla();
    for pit in [true, false] {
        let mut w = rc_world::World::flat(2);
        for x in -4..=4i32 { for z in -4..=4i32 { for y in 4..7 {
            let ring = x.abs().max(z) == 4 || z == -4;
            let around = (x, z) != (0, 0) && x.abs() <= 1 && z.abs() <= 1;
            if pit && around || !pit && ring { w.set(BlockPos::new(x, y, z), STONE) }
        } } }
        for y in 4..8 { w.set(BlockPos::new(0, y, 12), LOG) }
        w.set(BlockPos::new(0, 8, 12), LEAVES);
        let mut p = Person::new([0.5, 4.0, 0.5], false, 5);
        if pit { p.gain(DIRT, 8) }
        for _ in 0..2000 { p.tick(&mut w, &bl, &[], [40.0, 4.0, 40.0]); pega(&mut p, &mut w); if p.body.pos[2] > 8.0 { break } }
        assert!(p.body.pos[2] > 8.0, "preso (buraco {pit}) em {:?}", p.body.pos);
    }
    let mut w = rc_world::World::flat(2);
    let mut p = Person::new([0.5, 4.0, 0.5], false, 5);
    let mut wave = 0f32;
    for _ in 0..30 { p.tick(&mut w, &bl, &[], [2.5, 4.0, 0.5]); wave = wave.max(p.anim.cur.wave) }
    assert!(wave > 0.8 && p.anim.cur.wave == 0.0, "aceno {wave}");
}

/// Occlusion culling não pode mudar NENHUM pixel: mesma cena com e sem ele, na superfície e numa sala subterrânea.
#[test] fn occlusion_nao_muda_a_imagem() {
    let mut s = rc_core::settings::get(); s.view = 8; s.lod = false; s.auto = false; rc_core::settings::set(s);
    let mut g = rc_game::Game::new(&[]);
    let mut gfx = rc_gfx::create(320, 180, None);
    g.loading = true;
    for _ in 0..20000 { if !g.loading { break } g.frame(gfx.as_mut()); std::thread::sleep(std::time::Duration::from_millis(1)) }
    for _ in 0..200 { g.frame(gfx.as_mut()); std::thread::sleep(std::time::Duration::from_millis(2)) }
    for _ in 0..20000 { if !g.meshing() { break } g.frame(gfx.as_mut()); std::thread::sleep(std::time::Duration::from_millis(1)) }
    let top = g.player.pos;
    for room in [false, true] {
        if room {   // sala 5x4x5 a 20 blocos de altura, debaixo do terreno
            let (x, z) = (top[0].floor() as i32, top[2].floor() as i32);
            for dx in -2..=2 { for dz in -2..=2 { for y in 20..24 { g.world.set(rc_core::BlockPos::new(x + dx, y, z + dz), 0); } } }
            g.player.pos = [top[0], 20.0, top[2]];
            g.frame(gfx.as_mut());
            for _ in 0..20000 { if !g.meshing() { break } g.frame(gfx.as_mut()); std::thread::sleep(std::time::Duration::from_millis(1)) }
            assert!(!g.meshing(), "malha não terminou");
        }
        for (yaw, pitch) in [(0.0, 0.0), (1.6, -0.3), (3.1, 0.2), (4.7, -0.8), (0.8, 0.9)] {
            g.player.yaw = yaw; g.player.pitch = pitch;
            let mut shot = |on: bool| {
                g.occlusion = on; g.occlusion_reset();
                for _ in 0..2 { g.frame(gfx.as_mut()); }
                (gfx.framebuffer().unwrap().2.to_vec(), g.triangles())
            };
            let ((a, ta), (b, tb)) = (shot(false), shot(true));
            let diff = a.iter().zip(&b).filter(|(a, b)| a != b).count();
            println!("sala={room} yaw={yaw} pitch={pitch}: triângulos {ta} -> {tb}, pixels diferentes {diff}");
            assert_eq!(diff, 0);
        }
    }
}

#[test] fn arena_aloca_e_compacta() {
    use rc_gfx::arena::*;
    let mut f = Free::new(100);
    let (a, b, c) = (f.alloc(40).unwrap(), f.alloc(40).unwrap(), f.alloc(20).unwrap());
    assert_eq!(f.alloc(1), None);
    f.free(a, 40); f.free(c, 20); f.free(b, 40); assert!(f.empty());
    assert_eq!(std::mem::size_of::<Packed>(), STRIDE);
    for x in [-1024.0f32, -128.0, -1.0, 0.0, 127.0, 128.0, 5000.0] {
        let v = rc_gfx::Vertex { pos: [x, 256.0, x + 16.0], uv: [1, 2], rgba: 3, tile: 4 };
        let o = origin(region(&v)); let p = pack(&v, o);
        for i in 0..3 { assert_eq!(p.pos[i] as f32 * SCALE + o[i], v.pos[i]) }
    }
}

#[test] fn entidade_escondida_e_pior_quadro() {
    use rc_core::ChunkPos;
    let seen = std::collections::HashMap::from([(ChunkPos { x: 0, z: 0 }, 1u16 << 4)]);   // só a seção y 64..80
    let v = |p: [f32; 3]| rc_game::occlusion::box_visible(&seen, p, [p[0] + 1.0, p[1] + 2.0, p[2] + 1.0]);
    assert!(v([5.0, 70.0, 5.0]));
    assert!(!v([5.0, 20.0, 5.0]) && !v([40.0, 70.0, 5.0]));
    assert!(v([5.0, 62.0, 5.0]) && v([5.0, 300.0, 5.0]));   // borda e fora do mundo: desenha
    let mut f = rc_game::gov::Frames::default();
    f.add(0.010); f.add(0.030); f.close();
    assert!((f.avg_ms() - 20.0).abs() < 1e-6 && (f.worst_ms() - 30.0).abs() < 1e-6);
    for _ in 0..10 { f.add(0.005); f.close(); }
    assert!((f.worst_ms() - 5.0).abs() < 1e-6);
}

/// sombras: os pontos onde a variante é enxertada no GLSL existem (senão ela sairia sem efeito, sem erro).
#[test] fn gfx_gl_shadow_source() {
    let (v, f) = rc_gfx::gl::shadowed(rc_gfx::gl::sources(false, false, (256, 256)));
    assert!(v.contains("wp = p*ps+org") && v.contains("vk = vec2") && f.contains("float sunlit") && f.contains("direct *= mix") && f.contains("fogc + sunc"));
    let w = rc_gfx::gl::watery((v, f)).1;
    assert!(w.contains("reflect(-V, wn)") && w.contains("vec3 mirrored") && rc_gfx::gl::sunfx(false).1.contains("rays"));
    // sol à frente cai no centro; atrás, não aparece
    let front = [[0., 0., 1., 0.], [0., 1., 0., 0.], [0., 0., 0., 0.], [1., 0., 0., 0.]];
    assert_eq!(rc_gfx::gl::sun_screen(&front, [1.0, 0.0, 1.0]), Some([0.5, 0.5]));
    assert!(rc_gfx::gl::sun_screen(&front, [-1.0, 0.0, 1.0]).is_none());
    assert!(rc_gfx::gl::caster(true).0.contains("along") && rc_gfx::gl::shadowed(rc_gfx::gl::sources(false, false, (256, 256))).1.contains("mobshade(n)"));
    assert!(rc_gfx::gl::shadowed(rc_gfx::gl::sources(false, false, (256, 256))).1.contains("tl = torchlit(n)"));
    // cor por horário: pôr do sol mais laranja que o nascer, meio-dia mais neutro, noite azul
    let (am, pm) = (rc_gfx::gl::sky_light([1.0, 0.05, 0.0], 0.6).0, rc_gfx::gl::sky_light([-1.0, 0.05, 0.0], 0.6).0);
    let (noon, night) = (rc_gfx::gl::sky_light([0.0, 1.0, 1.0], 1.0).0, rc_gfx::gl::sky_light([0.0, -1.0, 0.0], 0.1).1);
    assert!(pm[0] > am[0] && pm[2] < am[2] && noon[2] > pm[2] && night[2] > night[0]);
    // cana vira papel (3 -> 3) e açúcar (1 -> 1), com nome próprio
    assert!(rc_world::block::is_item(rc_world::block::PAPER) && rc_world::block::is_item(rc_world::block::SUGAR));
    let mut v = vec![[9.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    v.extend([[2.0; 3]; 6]);
    rc_game::lamps::nearest(&mut v, [0.0; 3], |p| *p);
    assert!(v.len() == 6 && v[0] == [1.0, 0.0, 0.0] && !v.contains(&[9.0, 0.0, 0.0]));
    // a câmera sai da própria matriz (usada no reflexo e na neblina)
    let c = rc_gfx::gl::camera(&[[1., 0., 0., -3.], [0., 1., 0., -70.], [0., 0., 1., 0.], [0., 0., 1., -9.]]);
    assert!((c[0] - 3.0).abs() < 1e-4 && (c[1] - 70.0).abs() < 1e-4 && (c[2] - 9.0).abs() < 1e-4);
}

/// pessoas conversam (caixa de RPG com perguntas) e animais deitam à noite.
#[test] fn falas_e_sono() {
    use rc_game::{chicken::Chicken, dialog::Dialog, people::Person};
    let mut a = Person::new([0.0; 3], false, 7);
    let mut d = Dialog::new(0, a.meet(), 0);
    assert!(d.options(0).is_empty(), "perguntas só depois do texto");
    d.advance(0);
    assert_eq!(d.options(0).len(), 7, "6 assuntos e a despedida; segredo só depois de visitas");
    assert!(!d.choose(2, 0));   // lua: 3 páginas
    for _ in 0..3 { d.advance(0); d.advance(0) }
    assert_eq!(d.options(0).len(), 5, "3 perguntas, voltar e despedida");
    assert!(d.choose(4, 0), "despedida encerra");
    for _ in 0..3 { a.meet(); }
    let mut d = Dialog::new(0, a.meet(), 0);
    d.advance(0);
    assert_eq!(d.options(0).len(), 8);
    assert!(d.draw(320, 240, 0).vertices.len() > 0);
    let mut c = Chicken::of(3, [0.5, 1.0, 0.5], 5);
    c.night = true;
    let ground = |p: [f32; 3]| (p[1] < 1.0, false);
    for _ in 0..200 { c.tick(&ground) }
    let at = c.pos;
    for _ in 0..200 { c.tick(&ground) }
    assert!((c.pos[0] - at[0]).abs() + (c.pos[2] - at[2]).abs() < 0.01, "andou dormindo");
}

/// areia empilhada sem apoio cai até o chão; o modelo na interface cabe na caixa pedida.
#[test] fn areia_cai_e_modelo_na_interface() {
    use rc_core::BlockPos; use rc_world::block::{SAND, STONE};
    let mut g = rc_game::Game::new(&[]);
    let at = |y| BlockPos::new(2, y, 2);
    for y in 100..112 { g.world.set(at(y), 0) }
    g.world.set(at(100), STONE);
    g.world.set(at(105), SAND); g.world.set(at(106), SAND);
    for _ in 0..30 { g.world.fall() }
    assert_eq!([g.world.get(at(101)), g.world.get(at(102)), g.world.get(at(105)), g.world.get(at(106))], [SAND, SAND, 0, 0]);
    let mut b = rc_game::menu::draw(rc_game::menu::OPTIONS, false, &Default::default(), 854, 480, (0.0, 0.0));
    let n = b.vertices.len();
    rc_game::inv::doll(&mut b, 854, 480, (0.0, 0.0));
    assert!(b.vertices.len() > n && b.vertices[n..].iter().all(|v| (0.0..854.0).contains(&v.pos[0]) && (0.0..480.0).contains(&v.pos[1])));
}

/// ovelha e porquinho-da-índia: ovo, ícone e modelo apoiado no chão.
#[test] fn ovelha_e_porquinho() {
    use rc_game::chicken::Chicken; use rc_world::block::{is_item, CAVY_EGG, SHEEP_EGG};
    for (egg, kind) in [(SHEEP_EGG, 5), (CAVY_EGG, 6)] {
        assert!(is_item(egg) && !rc_game::hud::item_name(egg).is_empty());
        let mut m = rc_game::menu::draw(rc_game::menu::OPTIONS, false, &Default::default(), 854, 480, (0.0, 0.0));
        let n = m.vertices.len();
        Chicken::of(kind, [0.0; 3], 1).mesh(&mut m, 1.0, 1.0, true);
        let low = m.vertices[n..].iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
        assert!(m.vertices.len() > n && low.abs() < 0.05, "{kind} {low}");
    }
}

#[test] fn hunger() {
    use rc_game::survival::{food_value, MAX_FOOD};
    use rc_world::block::{COOKED_CHICKEN, CUTS_N, DIRT, MEAT0};
    assert!(food_value(COOKED_CHICKEN) > food_value(MEAT0) && food_value(MEAT0 + CUTS_N) > food_value(MEAT0));
    assert_eq!(food_value(DIRT), None);
    let mut g = rc_game::Game::new(&[]);
    g.player.creative = false;
    let w = rc_world::World::default();
    g.player.vit.health = 10;
    for _ in 0..80 { g.player.tick_vitals(&w) }
    assert_eq!(g.player.vit.health, 11, "alimentado regenera");
    g.player.vit.food = 0;
    for _ in 0..80 * 20 { g.player.tick_vitals(&w) }
    assert_eq!(g.player.vit.health, 1, "fome tira vida até meio coração");
    g.player.vit.food = MAX_FOOD - 1;
    g.player.vit.tired = 3.9999;
    g.player.tick_vitals(&w);
    assert_eq!(g.player.vit.food, MAX_FOOD - 2);
}

#[test] fn pessoa_salva_e_volta() {
    use rc_game::people::Person;
    let mut a = Person::new([1.5, 70.0, -3.5], true, 42);
    a.site = Some(rc_core::BlockPos::new(4, 69, -2));
    a.built = 7;
    let b = Person::from_line(&a.to_line(), |_| true).expect("linha válida");
    assert_eq!((b.body.pos, b.built, b.site, b.village), (a.body.pos, 7, a.site, None));
    assert_eq!(b.inv.to_text(), a.inv.to_text());
    assert!(Person::from_line("lixo", |_| true).is_none());
}

#[test] fn controles_remapeaveis() {
    use rc_game::binds::Binds;
    let mut b = Binds::default();
    assert!(b.set("pular", "j"));
    assert_eq!((b.translate(74), b.translate(32)), (32, 0));
    assert!(b.set("frente", "s"), "tecla ocupada: troca");
    assert_eq!((b.translate(83), b.translate(87)), (87, 83));
    assert!(!b.set("pular", "t") && !b.set("voar", "k"));
    assert_eq!(Binds::from_text(&b.to_text()).0, b.0);
    // tela: todos os botões cabem sem se sobrepor e mostram a tecla
    use rc_game::{binds, menu};
    let st = rc_core::settings::get();
    for (w, h) in [(320, 240), (854, 480), (1920, 1080)] {
        let k = menu::buttons(menu::CONTROLS, &st, w, h);
        assert_eq!(k.len(), 13);
        for (n, a) in k.iter().enumerate() {
            assert!(k[n + 1..].iter().all(|b| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y), "sobrepostos");
        }
    }
    assert_eq!(binds::button_label(binds::KEY0 + 4), "Pular: Espaço");
    assert!(!b.bind(4, 27) && b.bind(4, 75));
}

#[test] fn agua_escorre() {
    use rc_core::BlockPos;
    use rc_world::block::{STONE, WATER};
    let mut w = rc_world::World::default();
    for x in -1..=1 { for z in -1..=1 { w.insert_chunk(BlockPos::new(x * 16, 0, z * 16).chunk(), Default::default()) } }
    for x in -16..32 { for z in -16..32 { w.set(BlockPos::new(x, 10, z), STONE) } }
    w.loose.clear();
    w.set(BlockPos::new(1, 11, 8), WATER);
    w.set(BlockPos::new(2, 11, 8), STONE);
    w.loose.clear();
    w.set(BlockPos::new(2, 11, 8), 0);   // quebra o bloco que segurava
    for t in 1..200 { w.time = t; w.fall() }
    assert_eq!(w.get(BlockPos::new(2, 11, 8)), WATER);
    assert_eq!(w.get(BlockPos::new(8, 11, 8)), WATER, "alcance de 6 a partir do buraco");
    assert_eq!(w.get(BlockPos::new(9, 11, 8)), 0, "não se espalha sem fim");
    // salvar e carregar guarda o que é corrente; tapar o buraco faz secar
    let dir = std::env::temp_dir().join(format!("rc-agua-{}", std::process::id()));
    w.save(&dir, 1, &rc_world::save::SavedPlayer { pos: [0.0; 3], yaw: 0.0, pitch: 0.0, flying: false, creative: false }).unwrap();
    let mut v = rc_world::World::default();
    v.load(&dir, 1).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(v.wet, w.wet);
    w.set(BlockPos::new(2, 11, 8), STONE);
    for t in 200..600 { w.time = t; w.fall() }
    assert!((7..16).all(|x| w.get(BlockPos::new(x, 11, 8)) == 0), "sem origem, seca");
    assert_eq!(w.get(BlockPos::new(1, 11, 8)), WATER, "a fonte fica");
}

#[test] fn tijolos_de_pedregulho() {
    use rc_world::block::*;
    let bl = vanilla();
    assert_eq!(bl.get(STONE_BRICK).tex, "stonebrick");
    assert_ne!(rc_gfx::atlas::tile("stonebrick", 0), 0);
}

#[test]
fn ovelha_e_porquinho_tem_carne_que_assa() {
    use rc_world::block::*;
    use rc_game::survival::food_value;
    for (raw, done) in [(MUTTON, COOKED_MUTTON), (CAVY_MEAT, COOKED_CAVY)] {
        assert_eq!(rc_game::furnace::result(raw), Some(done));
        assert!(food_value(done) > food_value(raw));
        for id in [raw, done] {
            assert!(is_item(id) && !rc_game::hud::item_name(id).is_empty());
            assert!(rc_game::hud::sprite(id).iter().any(|&c| c != 0));
        }
    }
}

/// Graveto e todas as 25 ferramentas saem pelo formato; no inventário 2x2 só o graveto.
#[test] fn receitas_de_ferramentas() {
    use rc_game::inv::{Inventory, Stack, CRAFT, OUT};
    use rc_world::block::*;
    let craft = |cells: &[u16], wide: bool| { let mut v = Inventory::default(); v.wide = wide; for (k, &id) in cells.iter().enumerate() { if id != 0 { v.s[CRAFT + k] = Stack { id, n: 1, wear: 0 } } } v.refresh(); v.s[OUT].id };
    let s = STICK;
    for (mat, m) in [PLANKS, COBBLE, IRON_INGOT, GOLD_INGOT, DIAMOND_ORE].into_iter().enumerate() {
        let shapes = [[0, m, 0, 0, m, 0, 0, s, 0], [m, m, m, 0, s, 0, 0, s, 0], [m, m, 0, m, s, 0, 0, s, 0], [0, 0, m, 0, 0, s, 0, 0, s], [0, m, m, 0, s, 0, 0, s, 0]];
        for (t, g) in shapes.iter().enumerate() { assert_eq!(craft(g, true), ITEM0 + (mat * 5 + t) as u16, "material {mat} ferramenta {t}") }
    }
    assert_eq!(craft(&[PLANKS, 0, PLANKS, 0], false), STICK);
    assert_ne!(craft(&[PLANKS, PLANKS, 0, 0], false), STICK);
}
#[test] fn graveto_tem_nome_e_desenho() { use rc_world::block::STICK; assert_eq!(rc_game::hud::item_name(STICK), "Graveto"); assert!(rc_game::hud::sprite(STICK).iter().any(|&c| c != 0)); }
#[test] fn armaduras_fabricam_equipam_e_tem_desenho() {
    use rc_game::inv::{Inventory, Stack, ARMOR, CRAFT, OUT};
    use rc_world::block::*;
    for (mat, m) in [IRON_INGOT, GOLD_INGOT, DIAMOND_ORE].into_iter().enumerate() {
        let shapes = [[m, m, m, m, 0, m, 0, 0, 0], [m, 0, m, m, m, m, m, m, m], [m, m, m, m, 0, m, m, 0, m], [m, 0, m, m, 0, m, 0, 0, 0]];
        for (p, g) in shapes.iter().enumerate() {
            let mut v = Inventory::default(); v.wide = true;
            for (k, &id) in g.iter().enumerate() { if id != 0 { v.s[CRAFT + k] = Stack { id, n: 1, wear: 0 } } }
            v.refresh();
            let id = ARMOR0 + (mat * 4 + p) as u16;
            assert_eq!(v.s[OUT].id, id);
            for slot in 0..4 { assert_eq!(v.paintable(ARMOR + slot, id), slot == p) }
            assert!(!rc_game::hud::item_name(id).is_empty() && rc_game::hud::sprite(id).iter().any(|&c| c != 0));
            let mut w = Inventory::default(); w.s[0] = Stack { id, n: 1, wear: 0 }; w.click(0, false, true);
            assert!(w.s[0].is_empty() && w.s[ARMOR + p].id == id);
        }
    }
}
#[test] fn galhos_soltam_tronco_comum_e_sobrevivem_ao_save() {
    use rc_world::block::*;
    for log in [LOG, WOOD0, WOOD0 + 4, WOOD0 + 8, WOOD0 + 12, WOOD0 + 16] { for axis in 0..3 { for thick in [false, true] {
        let id = branch_of(log, axis, thick);
        assert!(is_log(id) && is_shaped(id) && log_base(id) == log && log_axis(id) == axis);
        assert_eq!(rc_game::inv::drop_of(id), Some(log));
        assert!(boxes(id).0[0][(axis + 1) % 3] > 0.0);
    } } }
}

/// Quebrar o tronco leva o que está dali para cima; tronco sem folhas (construção) fica.
#[test]
fn fell_whole_tree() {
    use rc_core::BlockPos;
    use rc_world::{block::*, World};
    let mut w = World::terrain(3, 1234);
    let mut bases = Vec::new();
    for x in -40..40 { for z in -40..40 { for y in 40..140 {
        let p = BlockPos::new(x, y, z);
        if is_log(w.get(p)) && matches!(w.get(BlockPos::new(x, y - 1, z)), GRASS | DIRT | SNOW) { bases.push(p) }
    } } }
    assert!(!bases.is_empty());
    let p = bases[0];
    assert!(rc_game::fell::fell(&w, p).iter().filter(|f| is_log(f.2)).count() >= 3);
    // corte no meio: só some o que está dali para cima, em ondas
    let mid = BlockPos::new(p.x, p.y + 2, p.z);
    let above = rc_game::fell::fell(&w, mid);
    assert!(!above.is_empty() && above.iter().all(|f| f.1.y >= mid.y && f.0 > 0));
    assert!(above.iter().any(|f| f.0 != above[0].0));
    for &(_, q, _) in &above { w.set(q, AIR) }
    w.set(mid, AIR);
    assert!(is_log(w.get(p)));
    // pilar sem folhas em cima da grama
    let b = BlockPos::new(p.x, 200, p.z);
    w.set(BlockPos::new(b.x, 199, b.z), GRASS);
    for h in 0..3 { w.set(BlockPos::new(b.x, 200 + h, b.z), LOG) }
    assert!(rc_game::fell::fell(&w, b).is_empty());
}

/// A rachadura acompanha a forma: fica dentro da laje e do galho, e a planta/tocha não vira um cubo.
#[test]
fn crack_follows_shape() {
    use rc_core::BlockPos;
    use rc_world::{block::*, World};
    let (mut w, bl, p) = (World::terrain(1, 7), rc_world::block::vanilla(), BlockPos::new(1, 200, 1));
    for id in [STONE, SLAB0, BRANCH0 + 2, TALL_GRASS, TORCH] {
        w.set(p, id);
        let b = rc_game::survival::crack(&w, &bl, p, 0.99);
        assert!(!b.vertices.is_empty(), "{id}");
        for v in &b.vertices {
            let (x, y, z) = (v.pos[0] - 1.0, v.pos[1] - 200.0, v.pos[2] - 1.0);
            assert!([x, y, z].iter().all(|&c| (-0.01..1.01).contains(&c)), "{id}");
            if id == SLAB0 { assert!(y < 0.51) }
            if id == TORCH { assert!((0.43..0.57).contains(&x) && (0.43..0.57).contains(&z)) }
        }
    }
}

/// O convidado cria e atualiza as pessoas pelas linhas do anfitrião; tocha também sai de graveto.
#[test]
fn guest_sees_people_and_stick_torch() {
    use rc_game::people::{apply_net, Person};
    let host = Person::new([3.0, 70.0, 4.0], true, 99);
    let mut list = Vec::new();
    let line = host.net_line(0);
    let w: Vec<&str> = line.split(' ').collect();
    apply_net(&mut list, &w);
    apply_net(&mut list, &w);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].body.pos, [3.0, 70.0, 4.0]);
    apply_net(&mut list, &["V", "7", "x"]);
    assert_eq!(list.len(), 1);
    let mut inv = rc_game::inv::Inventory::default();
    inv.s[rc_game::inv::CRAFT] = rc_game::inv::Stack { id: rc_world::block::CHARCOAL, n: 1, wear: 0 };
    inv.s[rc_game::inv::CRAFT + 2] = rc_game::inv::Stack { id: rc_world::block::STICK, n: 1, wear: 0 };
    inv.refresh();
    assert_eq!(inv.s[rc_game::inv::OUT].id, rc_world::block::TORCH);
}

#[test] fn neve_e_tijolo_tem_receita() {
    use rc_game::inv::{drop_of, Inventory, Stack, CRAFT, OUT};
    use rc_world::block::*;
    assert_eq!(drop_of(SNOW), Some(SNOWBALL));
    for (item, block) in [(SNOWBALL, SNOW), (BRICK_ITEM, BRICK)] {
        let mut v = Inventory::default();
        for k in 0..4 { v.s[CRAFT + k] = Stack { id: item, n: 1, wear: 0 } }
        v.refresh();
        assert_eq!(v.s[OUT].id, block);
    }
    for id in [SNOWBALL, CLAY_BALL, BRICK_ITEM] { assert!(!rc_game::hud::item_name(id).is_empty() && rc_game::hud::sprite(id).iter().any(|&c| c != 0)) }
}

#[test] fn ruinas_modernas_aparecem_no_mundo() {
    use rc_world::{block::*, World};
    use rc_core::{BlockPos, ChunkPos};
    let found = (0..100).filter_map(|k| World::ruin_origin(7, k % 10, k / 10)).any(|(x, z)| {
        let (x, z) = (x + 4, z + 4);
        let c = World::gen_chunk(7, ChunkPos { x: x.div_euclid(16), z: z.div_euclid(16) });
        (x.div_euclid(16) * 16..x.div_euclid(16) * 16 + 16).any(|a| (60..200).any(|y| c.get(BlockPos::new(a, y, z)) == STONE_BRICK))
    });
    assert!(found);
}

#[test]
fn magia_cura_com_mana() {
    let mut p = rc_game::player::Player::default();
    p.vit.health = 10;
    assert!(p.heal_spell() && p.vit.health == 14 && p.vit.mana == 10);
    assert!(p.heal_spell() && !p.heal_spell());
}

#[test]
fn crianca_salva_idade() {
    let mut p = rc_game::people::Person::new([0.5, 70.0, 0.5], false, 4);
    assert!(p.scale() < 0.7);
    p.age = 100;
    let q = rc_game::people::Person::from_line(&p.to_line(), |_| true).unwrap();
    assert_eq!(q.age, 100);
}

#[test]
fn magma_registrado() {
    let b = rc_world::block::vanilla();
    assert_eq!(b.get(rc_world::block::MAGMA).tex, "magma");
}

#[test] fn crianca_no_convidado() {
    use rc_game::people::{apply_net, Person};
    let mut host = Person::new([0.0, 70.0, 0.0], false, 4);
    host.age = 0;
    let line = host.net_line(0);
    let mut list = Vec::new();
    apply_net(&mut list, &line.split(' ').collect::<Vec<_>>());
    assert!(list[0].age == 0 && list[0].scale() == host.scale() && list[0].baby() > 0.4);
}

#[test] fn torre_de_pedra() {
    use rc_world::{World, block::{AIR, COBBLE, STONE}};
    let (x, h, z) = (-20..20).find_map(|g| World::tower_at(7, g, 0)).expect("torre");
    let p = BlockPos::new(x - 2, h + 3, z);
    let c = World::gen_chunk(7, p.chunk());
    assert!(matches!(c.get(p), COBBLE | STONE));
    let d = BlockPos::new(x, h + 1, z + 2);
    assert_eq!(World::gen_chunk(7, d.chunk()).get(d), AIR);
}

#[test] fn caminho_para_o_leste() {
    use rc_world::{World, block::GRAVEL};
    let found = (-20..20).filter_map(|g| World::tower_at(7, g, 0)).any(|(tx, _, tz)| (tx + 3..tx + 51).any(|x| {
        let p = BlockPos::new(x, World::height(7, x, tz), tz);
        World::gen_chunk(7, p.chunk()).get(p) == GRAVEL
    }));
    assert!(found);
}

#[test] fn magia_de_impulso() {
    let mut p = rc_game::player::Player::default();
    p.creative = false;
    assert!(!p.leap_spell());
    p.ground = true;
    assert!(p.leap_spell() && p.vit.mana == 14 && p.vel[1] > 0.6);
}

#[test] fn entidades_distantes() {
    assert!(!rc_game::too_far([0.0; 3], [60.0, 200.0, 0.0]));
    assert!(rc_game::too_far([0.0; 3], [50.0, 0.0, 50.0]));
}

#[test] fn pedidos_variados() {
    use rc_game::dialog::wish;
    assert!(wish(0).0 != wish(1).0 && wish(1).0 != wish(2).0 && wish(0).0 == wish(12).0 && wish(3).0 != wish(0).0);
}

#[test] fn monumento_no_fim_do_caminho() {
    use rc_world::{World, block::COBBLE};
    let (x, z) = (-20..20).filter_map(|g| World::tower_at(7, g, 0)).map(|(tx, _, tz)| (tx + 53, tz)).find(|&(x, z)| World::height(7, x, z) > 70).expect("fim em terra");
    let p = BlockPos::new(x - 2, World::height(7, x, z) + 1, z - 2);
    assert_eq!(World::gen_chunk(7, p.chunk()).get(p), COBBLE);
}

#[test] fn casa_tem_cadeira() {
    use rc_game::people::plan;
    let c = BlockPos::new(3, 4, 3);
    assert!(plan(c).iter().any(|b| b.0 == BlockPos::new(6, 4, 6) && rc_world::block::is_shaped(b.1)));
    assert!(plan(c).iter().any(|b| b.0 == BlockPos::new(5, 4, 6) && b.1 == rc_world::block::TABLE));
}

#[test] fn plantacao_de_trigo() {
    use rc_world::{World, block::{CROP0, CROP_RIPE, DIRT, is_plant, vanilla}};
    let mut w = World::default();
    w.stream(1, rc_core::ChunkPos { x: 0, z: 0 }, 1, 16);
    let p = BlockPos::new(3, 65, 3);
    w.set(BlockPos::new(3, 64, 3), DIRT);
    w.set(p, CROP0);
    for t in 0..200_000 { rc_game::grow_crops(&mut w, [3.0, 65.0, 3.0], t); if w.get(p) == CROP_RIPE { break } }
    assert!(w.get(p) == CROP_RIPE && is_plant(CROP0) && vanilla().id("wheat_2") == Some(CROP_RIPE));
}

#[test] fn pendura_e_sobe() {
    use rc_world::{World, block::{AIR, STONE}};
    let mut w = World::default();
    w.stream(1, rc_core::ChunkPos { x: 0, z: 0 }, 1, 16);
    let bl = rc_world::block::vanilla();
    let (none, mut jump) = ([false; 256], [false; 256]);
    jump[32] = true;
    for h in [2, 3, 4] {
        for x in 1..8 { for y in 100..110 { for z in 1..8 { w.set(BlockPos::new(x, y, z), if y == 100 || z >= 5 && y <= 100 + h { STONE } else { AIR }) } } }
        let mut p = rc_game::player::Player::default();
        p.pos = [3.5, 101.0, 4.6]; p.yaw = 0.0; p.grabs = true;
        p.tick_move(&w, &bl, &none);
        p.tick_move(&w, &bl, &none);
        p.tick_move(&w, &bl, &jump);
        for _ in 0..30 { p.tick_move(&w, &bl, &none) }
        assert_eq!(p.climb.is_some_and(|c| c.hang), h <= 3, "altura {h}");
        if h > 3 { continue }
        let mut d = [false; 256];
        d[68] = true;
        let x = p.pos[0];
        for _ in 0..8 { p.tick_move(&w, &bl, &d) }
        assert!((p.pos[0] - x).abs() > 0.4 && p.climb.is_some_and(|c| c.hang), "de lado {:?}", p.pos);
        for _ in 0..200 { p.tick_move(&w, &bl, &d) }
        assert!(p.climb.is_some_and(|c| c.hang) && p.pos[0] > 0.6 && p.pos[0] < 8.4, "fim da borda {:?}", p.pos);
        p.tick_move(&w, &bl, &jump);
        for _ in 0..30 { p.tick_move(&w, &bl, &none) }
        assert!((p.pos[1] - (101 + h) as f32).abs() < 0.1 && p.ground && p.climb.is_none(), "{:?}", p.pos);
    }
}

#[test] fn passa_por_cima_de_muro_fino() {
    use rc_world::{World, block::{AIR, STONE}};
    let mut w = World::default();
    w.stream(1, rc_core::ChunkPos { x: 0, z: 0 }, 1, 16);
    let bl = rc_world::block::vanilla();
    for x in 1..8 { for y in 100..110 { for z in 1..12 { w.set(BlockPos::new(x, y, z), if y == 100 || z == 5 && y <= 102 { STONE } else { AIR }) } } }
    let (none, mut jump, mut fw) = ([false; 256], [false; 256], [false; 256]);
    (jump[32], fw[87]) = (true, true);
    let mut p = rc_game::player::Player::default();
    (p.pos, p.grabs) = ([3.5, 101.0, 4.6], true);
    for k in [&none, &none, &jump] { p.tick_move(&w, &bl, k) }
    for _ in 0..30 { p.tick_move(&w, &bl, &none) }
    assert!(p.climb.is_some_and(|c| c.hang));
    jump[87] = true;
    p.tick_move(&w, &bl, &jump);
    for _ in 0..50 { p.tick_move(&w, &bl, &fw); if p.pos[2] > 7.0 { break } }
    for _ in 0..30 { p.tick_move(&w, &bl, &none) }
    assert!(p.pos[2] > 6.0 && p.pos[1] < 101.2, "{:?}", p.pos);
}

#[test] fn irrigacao() {
    use rc_world::{World, block::WATER};
    let mut w = World::flat(2);
    let p = BlockPos::new(3, 4, 3);
    assert!(!rc_game::irrigated(&w, p));
    w.set(BlockPos::new(7, 3, 3), WATER);
    assert!(rc_game::irrigated(&w, p));
}

#[test] fn zumbi_persegue_e_morde() {
    use rc_game::zombie::{night, Zombie};
    let (w, bl) = (rc_world::World::flat(2), rc_world::block::vanilla());
    assert!(night(14000) && !night(1000));
    let mut z = Zombie::new([1.5, 4.0, 8.5]);
    let at = [1.5, 4.0, 1.5];
    assert!((0..300).any(|_| z.tick(&w, &bl, at)), "não chegou: {:?}", z.body.pos);
    assert!((0..5).map(|_| z.hit(at)).last() == Some(true));
}

#[test] fn zumbis_nascem_a_noite_e_somem() {
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(4);
    (g.player.pos, g.player.creative, g.world.time, g.ticks) = ([0.5, 4.0, 0.5], false, 14000, 100);
    g.tick_zombies();
    assert_eq!(g.zombies.len(), 1);
    g.world.time = 1000;
    g.tick_zombies();
    assert!(g.zombies.is_empty());
}
#[test] fn investida_gasta_mana() {
    let mut p = rc_game::player::Player::default();
    p.creative = false;
    assert!(p.dash_spell() && p.vit.mana == 15 && p.vel[2] > 1.0);
}

#[test] fn guarda_enfrenta_zumbi() {
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(4);
    (g.player.pos, g.player.creative, g.world.time) = ([40.5, 4.0, 0.5], true, 14000);
    let mut h = rc_game::people::Person::new([0.5, 4.0, 0.5], false, 15);
    h.age = rc_game::people::ADULT;
    assert!(h.guard());
    g.people.push(h);
    g.zombies.push(rc_game::zombie::Zombie::new([0.5, 4.0, 2.0]));
    for t in 1..400 { g.ticks = t * 20 + 1; g.ticks -= 1; g.tick_zombies(); if g.zombies.is_empty() { return } }
    panic!("zumbi sobreviveu");
}

#[test] fn zumbis_na_rede() {
    use rc_game::zombie::{apply_net, net_lines, Zombie};
    let host = vec![Zombie::new([1.0, 4.0, 2.0]), Zombie::new([3.0, 4.0, 5.0])];
    let mut guest = Vec::new();
    let send = |g: &mut Vec<Zombie>, l: Vec<String>| for s in l { apply_net(g, &s.split_whitespace().collect::<Vec<_>>()) };
    send(&mut guest, net_lines(&host));
    assert!(guest.len() == 2 && guest[1].remote == Some([3.0, 4.0, 5.0]));
    send(&mut guest, net_lines(&[]));
    assert!(guest.is_empty());
}

#[test]
fn giro_parado_planta_os_pes_e_da_um_passo_por_vez() {
    let mut p = rc_game::player::Player::default();
    p.ground = true;
    let mut a = rc_game::anim::Anim::new(&p);
    p.yaw = 2.0;
    let mut steps = 0;
    for _ in 0..60 {
        a.tick(&p, false);
        let c = a.cur;
        assert!(c.fl[0] == 0.0 || c.fl[1] == 0.0, "os dois pés no ar");
        for i in 0..2 { if c.fl[i] == 0.0 && a.prev.fl[i] == 0.0 && (c.fy[i] - a.prev.fy[i]).abs() > 0.001 { assert!((c.body - c.fy[i]).abs() > 1.2, "pé apoiado deslizou") } }
        steps += (c.fl[0] > 0.0 || c.fl[1] > 0.0) as u32;
    }
    assert!(steps > 4);
    assert!((a.cur.fy[0] - 2.0).abs() < 0.2 && (a.cur.fy[1] - 2.0).abs() < 0.2, "{:?}", a.cur.fy);
}

#[test]
fn degrau_anima_e_o_corpo_nao_teleporta() {
    let mut p = rc_game::player::Player::default();
    p.ground = true;
    let mut a = rc_game::anim::Anim::new(&p);
    a.tick(&p, false);
    p.pos[1] += 0.5;
    a.tick(&p, false);
    assert_eq!(a.cur.up, 0.0);
    assert!((a.cur.oy + 0.5).abs() < 0.001);
    p.prev = p.pos; p.pos[1] -= 0.5;
    a.tick(&p, false);
    assert_eq!(a.cur.down, 0.0);
}

#[test]
fn npc_virando_no_limite_de_180_graus_nao_tomba() {
    let mut p = rc_game::player::Player::default();
    p.ground = true;
    p.yaw = 3.1;
    let mut a = rc_game::anim::Anim::new(&p);
    p.yaw = -3.1;
    p.pos[2] -= 0.2;
    for _ in 0..10 { a.tick(&p, false); p.prev = p.pos; p.pos[2] -= 0.2; assert!(a.cur.bank.abs() < 0.15, "bank {}", a.cur.bank) }
}

#[test]
fn pessoa_derruba_a_arvore_inteira_pelo_toco() {
    use rc_core::BlockPos;
    use rc_game::people::Person;
    use rc_world::block::*;
    let (mut w, bl) = (rc_world::World::flat(2), vanilla());
    for y in 4..11 { w.set(BlockPos::new(0, y, 6), LOG) }
    w.set(BlockPos::new(0, 11, 6), LEAVES);
    let mut p = Person::new([0.5, 4.0, 0.5], false, 5);
    for _ in 0..900 { p.tick(&mut w, &bl, &[], [30.0, 4.0, 30.0]); if w.get(BlockPos::new(0, 4, 6)) == AIR { break } }
    assert_eq!(p.body.felled.iter().filter(|f| is_log(f.2)).count(), 6, "o resto do tronco cai junto");
}

#[test]
fn zumbi_e_pessoa_sobem_degrau_e_nao_pulam_em_parede() {
    use rc_core::BlockPos;
    use rc_game::{path, zombie::Zombie};
    use rc_world::block::*;
    let bl = vanilla();
    // degrau de 1 (sobe), parede de 3 sem passagem (não pula), parede curta (contorna)
    for (height, half) in [(1, 40), (3, 40), (3, 3)] {
        let mut w = rc_world::World::flat(2);
        for x in -half..=half { for y in 4..4 + height { w.set(BlockPos::new(x, y, 4), PLANKS) } }
        let mut z = Zombie::new([0.5, 4.0, 0.5]);
        let (mut top, mut far) = (4.0f32, 0.0f32);
        for _ in 0..600 { z.tick(&w, &bl, [0.5, 4.0, 10.5]); top = top.max(z.body.pos[1]); far = far.max(z.body.pos[2]) }
        match (height, half) {
            (1, _) => assert!(far > 8.0, "não subiu: {far}"),
            (_, 40) => assert!(top < 4.1, "pulou na parede: {top}"),
            _ => assert!(far > 8.0, "não contornou: {far}"),
        }
        assert_eq!(path::hop(&w, &bl, [0.5, 4.0, 3.6], 0.0), height == 1);
    }
}

#[test]
fn xp_de_minerios_e_missoes() {
    use rc_game::inv::drop_of;
    use rc_world::block::*;
    // minério solta o item, não o bloco: não dá para recolocar e repetir o XP
    assert_eq!((drop_of(COAL_ORE), drop_of(DIAMOND_ORE), drop_of(IRON_ORE)), (Some(COAL), Some(DIAMOND), Some(IRON_ORE)));
    for id in [COAL, DIAMOND, XP_ORB] { assert!(rc_game::hud::sprite(id).iter().any(|&c| c != 0)); }
    let mut p = rc_game::people::Person::new([0.0; 3], false, 3);
    p.quests = 7;
    assert_eq!(rc_game::people::Person::from_line(&p.to_line(), |_| true).unwrap().quests, 7);
}

#[test]
fn orbe_de_xp_voa_ate_o_jogador() {
    let mut g = rc_game::Game::new(&[]);
    g.world = rc_world::World::flat(1);
    g.player.pos = [0.5, 4.0, 0.5];
    g.player.prev = g.player.pos;
    g.spawn_drop(rc_world::block::XP_ORB, [5.5, 4.5, 0.5]);
    for _ in 0..80 { g.tick() }
    assert!(g.drops.is_empty() && g.player.vit.xp == 1, "{:?}", g.drops);
    assert!(g.player.hotbar.held() == rc_world::block::AIR);
}

#[test] fn enxada_ara_e_magia_amadurece() {
    use rc_world::{block::*, World};
    let mut w = World::flat(4);
    let mut p = rc_game::player::Player::default();
    (p.pos, p.creative, p.pitch) = ([0.5, 4.0, 0.5], false, 1.2);
    let h = p.target(&w).or_else(|| { p.pitch = -1.2; p.target(&w) }).expect("mira no chão");
    p.hotbar.inv.s[p.hotbar.sel] = rc_game::inv::Stack { id: ITEM0 + 4, n: 1, wear: 0 };
    p.hotbar.sync();
    assert!(p.place(&mut w) && w.get(h.pos) == FARMLAND);
    let up = rc_core::BlockPos::new(h.pos.x, h.pos.y + 1, h.pos.z);
    w.set(up, CROP0);
    assert!(p.harvest_spell(&mut w) && w.get(up) == CROP0 + 1 && p.vit.mana == 15);
}

/// platform/touch (Android e iOS): joystick anda, soltar para, toque curto na câmera coloca bloco.
#[test] fn controles_de_toque() {
    use rc_platform::{touch::Touches, Event};
    let (mut t, fb) = (Touches::default(), (1040, 480));
    t.grab(true);
    t.down(1, 100.0, 362.0, fb, 0.0); t.moved(1, 100.0, 300.0, fb);
    assert!(t.out.contains(&Event::Key { code: 87, down: true }));
    t.up(1, false, 0.1); assert_eq!(t.out.last(), Some(&Event::Key { code: 87, down: false }));
    t.out.clear(); t.down(2, 700.0, 250.0, fb, 1.0); t.up(2, false, 1.1);
    assert_eq!(t.out, [Event::Button { btn: 1, down: true }, Event::Button { btn: 1, down: false }]);
    assert!(!t.overlay(fb).is_empty());
}

#[test] fn clima_e_salvo() {
    let dir = std::env::temp_dir().join(format!("rc_clima_{}", std::process::id()));
    let mut g = rc_game::Game::new(&[]);
    g.open_save(dir.clone());
    assert!(g.weather_command("weather", "rain") && g.weather_command("desastre", "off"));
    g.save();
    let mut h = rc_game::Game::new(&[]);
    h.open_save(dir.clone());
    assert!(h.weather.sky == rc_game::weather::Sky::Rain && !h.weather.natural);
    let _ = std::fs::remove_dir_all(dir);
}

#[test] fn tsunami_alaga_e_escoa() {   // no ponto inicial do mundo
    let mut g = rc_game::Game::new(&[]);
    g.frame(rc_gfx::create(16, 16, None).as_mut());
    g.weather.natural = false;
    assert!(g.weather_command("desastre", "tsunami"));
    for _ in 0..100 { g.tick() }
    assert!(g.flood_len() > 0);
    for _ in 0..900 { g.tick() }
    assert_eq!(g.flood_len(), 0);
}

#[test] fn bazuca_atira_e_explode() {
    let mut g = rc_game::Game::new(&[]);
    g.frame(rc_gfx::create(16, 16, None).as_mut());
    g.weather.natural = false;
    g.player.pitch = -1.5;
    if g.player.dir()[1] > 0.0 { g.player.pitch = 1.5 }
    g.world.log.clear();
    g.fire_bazooka();
    assert_eq!(g.rockets_len(), 1);
    for _ in 0..90 { g.tick() }
    assert_eq!(g.rockets_len(), 0);
    assert!(g.world.log.is_empty() || g.world.log.iter().all(|&(_, v)| v != rc_world::block::BEDROCK));
}

#[test] fn bazuca_nuclear_abre_cratera() {
    let mut g = rc_game::Game::new(&[]);
    g.frame(rc_gfx::create(16, 16, None).as_mut());
    g.weather.natural = false;
    g.player.pitch = -1.5;
    if g.player.dir()[1] > 0.0 { g.player.pitch = 1.5 }
    g.world.log.clear();
    g.fire_mega();
    for i in 0..400 { g.tick(); if i == 40 { g.frame(rc_gfx::create(16, 16, None).as_mut()) } }
    assert!(!g.mega_active() && g.world.log.len() > 1000);
}

#[test] fn clima_e_desastres() {
    let mut g = rc_game::Game::new(&[]);
    let mut gfx = rc_gfx::create(64, 48, None);
    g.frame(gfx.as_mut());
    for (c, a) in [("weather", "thunder"), ("desastre", "tornado"), ("desastre", "terremoto"), ("desastre", "tsunami"), ("desastre", "meteoros"), ("desastre", "raio")] { assert!(g.weather_command(c, a)) }
    assert!(!g.weather_command("weather", "neve"));
    for i in 0..400 { g.tick(); if i % 40 == 0 { g.frame(gfx.as_mut()) } }
    assert_eq!(g.weather.sky, rc_game::weather::Sky::Storm);
    assert!(g.weather.dim() < 0.6);
    assert!(g.weather_command("desastre", "off") && !g.weather.natural);
}

/// móveis: porta abre/fecha as duas metades, quebra junta, e tudo sobrevive ao salvar.
#[test] fn furniture_and_door() {
    use rc_world::block::*;
    let bl = vanilla();
    for id in TABLE..FURN_END { assert!(is_shaped(id) && boxes(id).1 > 0 && !rc_game::hud::item_name(id).is_empty() && bl.get(id).hardness > 0.0); }
    assert_eq!(rc_game::inv::drop_of(DOOR0 + 13), Some(DOOR0));
    assert_eq!(rc_game::inv::drop_of(CHAIR0 + 3), Some(CHAIR0));
    assert_ne!(boxes(DOOR0), boxes(DOOR0 + 4));
    assert!(is_door(TRAP0 - 1) && !is_door(TRAP0));
    assert_eq!(rc_game::inv::drop_of(TRAP0 + 13), Some(TRAP0));
    assert_eq!((boxes(TRAP0).0[0][4], boxes(TRAP0 + 8).0[0][1]), (3.0 / 16.0, 13.0 / 16.0));
}

/// zumbi brota da terra: enterrado não anda nem morde; depois sai inteiro.
#[test] fn zumbi_sai_do_chao() {
    use rc_game::zombie::{Zombie, RISE};
    let (w, bl) = (rc_world::World::flat(4), rc_world::block::vanilla());
    let mut z = Zombie::new([0.5, 4.0, 0.5]);
    z.rise = RISE;
    assert!(z.sunk() > 1.8);
    for _ in 0..RISE { assert!(!z.tick(&w, &bl, [1.0, 4.0, 0.5]) && z.body.pos == [0.5, 4.0, 0.5]) }
    assert_eq!((z.rise, z.sunk()), (0, 0.0));
}

#[test] fn fogo_e_blocos_de_luz() {
    use rc_world::block::*;
    let b = vanilla();
    for id in [FIRE, GLOWSTONE, LANTERN] { assert_eq!(b.get(id).light, 15); assert_eq!(emits(id), 15) }
    assert!(!b.get(FIRE).opaque && is_plant(FIRE));
    assert!(flammable(PLANKS) && flammable(LEAVES) && flammable(LOG) && !flammable(STONE) && !flammable(COBBLE));
    assert_eq!(rc_game::inv::drop_of(FIRE), None);
}

#[test] fn fogo_queima_quem_encosta() {
    let mut w = rc_world::World::default();
    w.set(rc_core::BlockPos::new(0, 10, 0), rc_world::block::FIRE);
    let mut p = rc_game::player::Player::default();
    p.pos = [0.5, 10.0, 0.5]; p.creative = false;
    let h = p.vit.health;
    for _ in 0..20 { p.tick_vitals(&w) }
    assert!(p.vit.health < h);
}

#[test]
fn pi3_perfil_e_gamepad() {
    use rc_platform::{gamepad::{Pad, PadState}, Event};
    let mut s = rc_core::settings::Settings { shadows: true, aa: 8, view: 32, ..Default::default() };
    s.lite();
    assert!(!s.shadows && !s.mips && !s.fog && s.fullscreen && s.aa == 0 && s.view == 4 && s.fps == 30);
    // 2 eventos no formato js_event: botão A apertado e analógico esquerdo para cima
    let f = std::env::temp_dir().join("rc_js_teste");
    std::fs::write(&f, [0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0x80, 2, 1]).unwrap();
    let st = Pad::open(f.to_str().unwrap()).poll().unwrap();
    assert!(st.buttons == 1 && st.axes[1] < -0.99);
    let mut m = rc_game::pad::PadMap::default();
    let keys = [87, 83, 65, 68, 32, 16, 69, 81, 116, 66];
    let ev = m.events(st, true, keys, (0.0, 0.0), (854, 480), 0.03);
    assert!(ev.contains(&Event::Key { code: 87, down: true }) && ev.contains(&Event::Key { code: 32, down: true }));
    assert!(m.events(PadState::default(), true, keys, (0.0, 0.0), (854, 480), 0.03).contains(&Event::Key { code: 87, down: false }));
    let ev = m.events(st, false, keys, (400.0, 200.0), (854, 480), 0.03);
    assert!(ev.iter().any(|e| matches!(e, Event::MousePos { y, .. } if *y < 200.0)) && ev.contains(&Event::Button { btn: 0, down: true }));
}

#[test]
fn martelo_e_camera() {
    let k = rc_game::camera_reach(|k| k > 1.23);
    assert!((k - 1.23).abs() < 0.01);
    assert!(rc_game::camera_reach(|_| false) > 3.9 && rc_game::camera_reach(|_| true) < 0.01);
}

#[test]
fn inventario_receitas_organizar_busca() {
    use rc_game::{inv::*, invui::*};
    use rc_world::block::*;
    let mut v = Inventory::default();
    v.s[0] = Stack { id: LOG, n: 2, wear: 0 };
    let list = craftable(&v, false);
    let planks = list.iter().find(|c| c.out.id == PLANKS).unwrap();
    assert!(craft(&mut v, planks));
    assert_eq!(v.s[..36].iter().filter(|s| s.id == PLANKS).map(|s| s.n).sum::<u8>(), 4);
    assert!(craftable(&v, false).iter().any(|c| c.out.id == CRAFT_TABLE));
    v.s[30] = Stack { id: SAND, n: 3, wear: 0 }; v.s[12] = Stack { id: SAND, n: 4, wear: 0 };
    sort(&mut v);
    assert!(v.s[9..36].iter().any(|s| *s == Stack { id: SAND, n: 7, wear: 0 }));
    assert!(tab_items(SEARCH).len() > 45);
    let pontos = || (0..854).step_by(4).flat_map(|x| (0..480).step_by(4).map(move |y| (x as f32, y as f32)));
    assert!(pontos().any(|(x, y)| creative_at(854, 480, 0, x, y) == Pick::Tab(SEARCH)));
    assert!(pontos().any(|(x, y)| creative_at(854, 480, 0, x, y) == Pick::Trash));
    assert!(pontos().any(|(x, y)| creative_at(854, 480, rc_game::inv::SURVIVAL, x, y) == Pick::Trash), "lixeira na Mochila");
}

/// world: biomas de mods aparecem, mesas sobem em degraus e flores/blocos novos sobrevivem ao save.
#[test]
fn biomas_de_mods_e_flores() {
    use rc_world::{block::*, Biome, World};
    let mut seen = std::collections::HashMap::new();
    for x in (-6000..6000).step_by(37) { for z in (-6000..6000).step_by(37) { *seen.entry(World::biome(1337, x, z)).or_insert(0u32) += 1 } }
    for b in [Biome::WheatFields, Biome::GiantTaiga, Biome::OldBirch, Biome::FlowerForest, Biome::PaleGarden, Biome::Mangrove, Biome::Oasis, Biome::Badlands] { assert!(seen.get(&b).is_some_and(|&n| n > 100), "{b:?} {seen:?}") }
    for b in [Biome::Cherry, Biome::Meadow, Biome::Lavender, Biome::Plains, Biome::Forest] { assert!(seen.get(&b).is_some_and(|&n| n > 500), "{b:?} {seen:?}") }
    let v = vanilla();
    for id in FLOWER0..=MOON_SHARD { assert!(rc_gfx::atlas::tile(v.get(id).tex, 0) != 0 && !rc_game::hud::item_name(id).is_empty(), "{id}") }
    let mut w = World::flat(1);
    for (i, id) in (FLOWER0..=MOON_SHARD).enumerate() { w.set(rc_core::BlockPos::new(i as i32, 5, 0), id) }
    let dir = std::env::temp_dir().join(format!("rc_flores_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    w.save(&dir, 1337, &Default::default()).unwrap();
    let mut back = World::default();
    back.load(&dir, 1337).unwrap();
    for (i, id) in (FLOWER0..=MOON_SHARD).enumerate() { assert_eq!(back.get(rc_core::BlockPos::new(i as i32, 5, 0)), id) }
    let _ = std::fs::remove_dir_all(&dir);
}

/// world+game: existe vila plana com casas; moradores nascem uma vez, sem teto, e sobrevivem ao save.
#[test]
fn vila_povoada() {
    use rc_core::BlockPos; use rc_world::{block::*, village::*, World};
    let (gx, gz, (vx, h, vz)) = (-6..6).flat_map(|x| (-6..6).map(move |z| (x, z))).find_map(|(x, z)| village_at(1337, x, z).map(|v| (x, z, v))).expect("sem vila");
    let mut g = rc_game::Game::new(&[]);
    g.world = World::default(); g.world.seed = Some(1337);
    for cx in (vx >> 4) - 2..=(vx >> 4) + 2 { for cz in (vz >> 4) - 2..=(vz >> 4) + 2 { let c = rc_core::ChunkPos { x: cx, z: cz }; g.world.insert_chunk(c, World::gen_chunk(1337, c)) } }
    for (a, b) in HOUSES {
        let at = |y| g.world.get(BlockPos::new(vx + a + 2, h + y, vz + b + 2));
        assert!(at(0) == PLANKS && at(1) == AIR && at(2) == AIR, "casa em {a},{b} (celula {gx},{gz})");
    }
    g.player.pos = [vx as f32, h as f32 + 2.0, vz as f32];
    g.populate_villages(); g.populate_villages();
    assert_eq!(g.people.len(), HOUSES.len());
    let line = g.people[0].to_line();
    assert!(rc_game::people::Person::from_line(&line, |_| true).unwrap().resident);
}

/// pendências 249: aldeão sai de casa pela porta fechada; fogo salvo volta na lista para queimar.
#[test]
fn portas_e_fogo_salvo() {
    use rc_core::BlockPos; use rc_world::{block::*, World};
    let mut g = rc_game::Game::new(&[]);
    g.world = World::flat(3);
    // parede em x -8..8 com uma porta no meio
    for x in -8..=8 { for y in 4..7 { g.world.set(BlockPos::new(x, y, 3), PLANKS) } }
    g.world.set(BlockPos::new(0, 4, 3), DOOR0 + 3); g.world.set(BlockPos::new(0, 5, 3), DOOR0 + 11);
    let bl = vanilla();
    let path = rc_game::path::find(&g.world, &bl, [0, 4, 0], [0.5, 6.5], 0.5);
    assert!(path.contains(&[0, 4, 3]), "{path:?}");
    let fire = BlockPos::new(2, 4, 0);
    g.world.set(fire, FIRE);
    let dir = std::env::temp_dir().join(format!("rc_fogo_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    g.world.save(&dir, 1, &Default::default()).unwrap();
    let mut back = World::default();
    back.load(&dir, 1).unwrap();
    assert!(back.ignited.contains(&fire));
    let _ = std::fs::remove_dir_all(&dir);
}

/// água corrente baixa conforme se espalha; fonte fica alta; a malha usa essas alturas.
#[test]
fn agua_com_niveis() {
    use rc_core::BlockPos; use rc_world::{block::*, World};
    let mut g = rc_game::Game::new(&[]);
    g.world = World::flat(2);
    g.world.set(BlockPos::new(0, 4, 0), WATER);
    for p in [(1, 0), (-1, 0), (0, 1), (0, -1)] { g.world.flow.push((BlockPos::new(p.0, 4, p.1), 7)) }
    for t in 0..200 { g.world.time = t; g.world.fall() }
    let h = |x| g.world.water_height(BlockPos::new(x, 4, 0));
    assert_eq!(g.world.get(BlockPos::new(3, 4, 0)), WATER);
    assert!(h(0) > h(3) && h(3) > h(6), "{} {} {}", h(0), h(3), h(6));
    let cp = rc_core::ChunkPos { x: 0, z: 0 };
    let m = rc_game::mesh::water(&g.world.snapshot(cp), &vanilla(), cp);
    let mut ys: Vec<i32> = m.vertices.iter().map(|v| (v.pos[1] * 100.0) as i32).filter(|&y| y > 400).collect();
    ys.sort(); ys.dedup();
    assert!(ys.len() > 4, "{ys:?}");
}

#[test] fn ferramenta_certa_e_armadura_protege() {
    use rc_world::block::*;
    let (pick, shovel) = (ITEM0 + 1, ITEM0 + 3);
    assert!(!can_harvest(0, STONE) && can_harvest(pick, STONE));
    assert!(!can_harvest(pick, IRON_ORE) && can_harvest(pick + 5, IRON_ORE));
    assert!(!can_harvest(pick + 5, DIAMOND_ORE) && !can_harvest(pick + 15, DIAMOND_ORE) && can_harvest(pick + 10, DIAMOND_ORE));
    assert!(can_harvest(0, LOG) && can_harvest(0, DIRT) && !can_harvest(0, SNOW) && can_harvest(shovel, SNOW));
    assert!(mine_speed(pick, FURNACE) > 1.0 && mine_speed(pick, STONE) > 1.0);
    let mut p = rc_game::player::Player::default();
    p.creative = false;
    p.damage(10);
    assert_eq!(p.vit.health, 10);
    p.vit.health = 20;
    for k in 0..4 { p.hotbar.inv.s[rc_game::inv::ARMOR + k] = rc_game::inv::Stack { id: ARMOR0 + 8 + k as u16, n: 1, wear: 0 } }
    assert_eq!(p.armor(), (20, 8));
    for _ in 0..10 { p.damage(1) }
    assert_eq!(p.vit.health, 18);
    p.damage_raw(5);
    assert_eq!(p.vit.health, 13);
}

#[test] fn durabilidade_e_couro() {
    use rc_world::block::*;
    use rc_game::inv::{Inventory, Stack, ARMOR};
    let pick = ITEM0 + 1;
    assert_eq!((max_wear(pick), max_wear(ITEM0 + 21), max_wear(DIRT)), (59, 1561, 0));
    let mut p = rc_game::player::Player::default();
    p.creative = false;
    p.hotbar.inv.s[0] = Stack { id: pick, n: 1, wear: 57 }; p.hotbar.sync();
    p.wear_held(1);
    assert_eq!(p.hotbar.inv.s[0].wear, 58);
    let back = Inventory::from_text(&p.hotbar.inv.to_text(), |_| true);
    assert_eq!(back.s[0], p.hotbar.inv.s[0]);
    p.hotbar.inv.click(0, false, true);   // shift move para a mochila sem consertar
    assert_eq!(p.hotbar.inv.s[9].wear, 58);
    p.wear_slot(9, 1);
    assert!(p.hotbar.inv.s[9].is_empty());
    for k in 0..4 { p.hotbar.inv.s[ARMOR + k] = Stack { id: LEATHER_ARMOR0 + k as u16, n: 1, wear: 0 } }
    assert_eq!(p.armor(), (7, 0));
    p.damage(8);
    assert_eq!(p.hotbar.inv.s[ARMOR].wear, 2);
    p.hotbar.inv.s[ARMOR].wear = 54;
    p.damage(1);
    assert!(p.hotbar.inv.s[ARMOR].is_empty());
}

#[test]
fn bioma_dos_cacos() {
    use rc_core::{BlockPos, ChunkPos}; use rc_world::{block::*, Biome, World};
    let (x, z) = (-150..150).flat_map(|i| (-150..150).map(move |j| (i * 16 + 8, j * 16 + 8))).filter(|&(x, z)| World::biome(1337, x, z) == Biome::Shards).min_by_key(|&(x, z)| x * x + z * z).expect("sem cacos");
    let cp = ChunkPos { x: x >> 4, z: z >> 4 };
    let c = World::gen_chunk(1337, cp);
    assert!((50..100).any(|y| c.get(BlockPos::new(x, y, z)) == MOON_DUST));
    println!("cacos em {x} {z}");
}

#[test]
fn terra_arada_colide_na_altura_do_visual() {
    use rc_world::block::{boxes, FARMLAND};
    assert_eq!(boxes(FARMLAND).0[0][4], 14.0 / 16.0);
}

#[test]
fn variacoes_novas() {
    use rc_world::block::*;
    let bl = vanilla();
    for id in WOOD1..NEW_END { assert!(rc_gfx::atlas::tile(bl.get(id).tex, 0) != 0 && !rc_game::hud::item_name(id).is_empty(), "{id}") }
    for m in MATS1 { let (s, e) = (slab_for(m).unwrap(), stair_for(m).unwrap()); assert!(is_slab(s) && is_stair(e) && full_of(s) == m && full_of(e) == m); assert_eq!(rc_game::inv::drop_of(s + 1), Some(s)); assert_eq!(rc_game::inv::drop_of(e + 5), Some(e)) }
    assert_eq!(bl.id("cherry_log"), Some(WOOD1));
    assert_eq!(bl.id("pale_oak_stairs_7"), Some(NEW_END - 1));
    assert!(is_log(WOOD1 + 1) && log_axis(WOOD1 + 1) == 0 && log_base(WOOD1 + 6) == WOOD1 + 4);
    let at = |i: usize| rc_core::BlockPos::new((i % 16) as i32, 5 + (i / 16) as i32, 0);
    let mut w = rc_world::World::flat(1);
    for (i, id) in (WOOD1..NEW_END).enumerate() { w.set(at(i), id) }
    let dir = std::env::temp_dir().join(format!("rc_var_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    w.save(&dir, 1337, &Default::default()).unwrap();
    let mut back = rc_world::World::default();
    back.load(&dir, 1337).unwrap();
    for (i, id) in (WOOD1..NEW_END).enumerate() { assert_eq!(back.get(at(i)), id) }
    let _ = std::fs::remove_dir_all(&dir);
}

/// world: cada bioma novo com árvore própria gera chunks com troncos.
#[test]
fn biomas_novos_tem_arvores() {
    use rc_world::{block::is_log, Biome::*, World};
    use rc_core::{BlockPos, ChunkPos};
    for b in [GiantTaiga, OldBirch, FlowerForest, PaleGarden, Mangrove, Oasis, Badlands] {
        let cps = (-200..200).flat_map(|i| (-200..200).map(move |j| (i, j)))
            .filter(|&(i, j)| [(0, 0), (15, 0), (0, 15), (15, 15), (8, 8)].iter().all(|&(a, c)| World::biome(1337, i * 16 + a, j * 16 + c) == b)).take(300);
        let found = cps.into_iter().any(|(i, j)| { let c = World::gen_chunk(1337, ChunkPos { x: i, z: j });
            (0..16).any(|x| (0..16).any(|z| (63..150).any(|y| is_log(c.get(BlockPos::new(i * 16 + x, y, j * 16 + z)))))) });
        assert!(found, "{b:?}");
    }
}
/// Trigo alto: nasce em dois blocos sem terra arada; colher a base leva o topo.
#[test] fn trigo_alto() {
    use rc_world::{block::*, Biome, World};
    let seed = 7;
    let (x, z) = (0..400).flat_map(|i| (0..400).map(move |k| (i * 40, k * 40))).find(|&(x, z)| World::biome(seed, x, z) == Biome::WheatFields).unwrap();
    let p = rc_core::BlockPos::new(x, 200, z);
    let mut w = World::default();
    w.seed = Some(seed);
    w.insert_chunk(p.chunk(), Default::default());
    let up = rc_core::BlockPos::new(x, 201, z);
    w.set(p, CROP_RIPE);
    assert_eq!(w.get(up), WHEAT_TOP);
    w.set(p, 0);
    assert_eq!(w.get(up), 0);
}

#[test]
fn progressao_melhorias_e_salvamento() {
    use rc_game::progress::Progress;
    let mut p = Progress { best: 4, ..Default::default() };
    assert!(p.points() == 2 && p.buy(1) && p.buy(1) && !p.buy(1) && !p.buy(9));
    p.done = 5;
    p.spawn = Some(rc_core::BlockPos::new(-3, 70, 12));
    assert_eq!(Progress::from_text(&p.to_text()), p);
    assert_eq!(Progress::from_text("v 20\n"), Progress::default());
}

#[test] fn normal_before_discard() {
    let (_, f) = rc_gfx::gl::shadowed(rc_gfx::gl::sources(false, false, (256, 256)));
    assert!(f.find("vec3 n = normal()").unwrap() < f.find("discard;").unwrap());
}

#[test] fn creative_catalog_is_complete() {
    use rc_game::inv::{tab_items, SEARCH};
    let all: Vec<u16> = (0..SEARCH).filter(|&t| t != rc_game::inv::SURVIVAL).flat_map(tab_items).filter(|&i| i != 0).collect();
    let set: std::collections::HashSet<u16> = all.iter().copied().collect();
    let mut seen = std::collections::HashSet::new(); let rep: Vec<u16> = all.iter().copied().filter(|i| !seen.insert(*i)).collect(); assert!(rep.is_empty(), "itens repetidos: {rep:?}");
    for id in 1120..1145 { assert!(set.contains(&id), "falta a ferramenta encantada {id}") }
}

#[test]
fn ocean_has_deep_water() {
    // em mar aberto há trechos rasos e fundos
    let (mut min, mut max) = (999, 0);
    for x in -300..300 { for z in -300..300 {
        let h = rc_world::World::height(1, x * 13, z * 13);
        if h < 62 { min = min.min(h); max = max.max(h) }
    } }
    assert!(min < 30 && max >= 58, "{min} {max}");
}
