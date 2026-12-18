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
    l.batches.push(Batch { pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![0, 1, 2, 2, 3, 0] });
    assert_eq!(g.render(&l), 2); g.resize(32, 32); assert_eq!(g.render(&DrawList::default()), 0);
    // raster: quad de UI 100% opaco pinta só o seu retângulo; meio-transparente mistura com o céu.
    let quad = |rgba: u32| { let v = |x, y| Vertex { pos: [x, y, 0.0], uv: [0, 0], rgba, tile: 0 };
        Batch { pipeline: Pipeline::Ui, vertices: vec![v(4., 4.), v(12., 4.), v(12., 12.), v(4., 12.)], indices: vec![0, 1, 2, 0, 2, 3] } };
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
    assert_eq!(g.block_count(), 8);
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
    let (bl, w) = (rc_world::block::vanilla(), rc_world::World::terrain(2, 7));
    for (cx, cz) in [(0, 0), (1, -1), (-2, 2)] {
        let cp = ChunkPos { x: cx, z: cz };
        let b = rc_game::mesh::chunk(&w, &bl, cp);
        let area: f32 = b.vertices.chunks(4).map(|q| { let d: Vec<f32> = (0..3).map(|i| (q[2].pos[i] - q[0].pos[i]).abs()).filter(|&v| v > 0.0).collect(); d.iter().product::<f32>() }).sum();
        let mut faces = 0;
        for y in 0..w.chunk_top(cp) { for z in 0..16 { for x in 0..16 {
            let p = BlockPos::new(cx * 16 + x, y, cz * 16 + z);
            if w.get(p) == 0 { continue }
            for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                let n = BlockPos::new(p.x + dx, p.y + dy, p.z + dz);
                if !(n.y < 0 || bl.get(w.get(n)).opaque) { faces += 1 }
            }
        } } }
        assert_eq!(area as usize, faces, "chunk {cx},{cz}");
        assert!(b.vertices.len() / 4 < faces / 3, "chunk {cx},{cz}: {} quadrados p/ {faces} faces", b.vertices.len() / 4);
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
    let v = |x: f32, y: f32, u: u16, w: u16| Vertex { pos: [x, y, 0.5], uv: [u, w], rgba: 0, tile: t };
    for idx in [[0, 1, 2, 0, 2, 3], [0, 2, 1, 0, 3, 2]] {   // um dos dois enrolamentos é a face da frente
        let mut g = create(16, 16, None);
        let mut l = DrawList { view_proj: [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]], hand_proj: Default::default(), batches: vec![] };
        l.batches.push(Batch { pipeline: Pipeline::Opaque, vertices: vec![v(-1., -1., 0, 256), v(1., -1., 256, 256), v(1., 1., 256, 0), v(-1., 1., 0, 0)], indices: idx.to_vec() });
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

/// game/anim: golpe dura 6 ticks e volta a 0; trocar de item abaixa a mão (equip) e ela sobe de novo; andar gera amplitude de balanço.
#[test] fn anim_vanilla() {
    use rc_game::{anim::Anim, player::Player};
    let mut p = Player::default(); let mut a = Anim::new(&p);
    a.punch(); let mut max = 0f32;
    for _ in 0..8 { a.tick(&p, false); max = max.max(a.cur.swing) }
    assert!(max > 0.5 && a.cur.swing == 0.0 && !a.swinging(), "golpe: max={max}");
    p.hotbar.select(3); let mut baixo = 1f32;
    for _ in 0..12 { a.tick(&p, false); baixo = baixo.min(a.cur.equip) }
    assert!(baixo < 0.1 && a.cur.equip > 0.99 && a.shown == p.hotbar.held(), "equip: min={baixo} fim={}", a.cur.equip);
    for _ in 0..10 { p.prev = p.pos; p.pos[2] += 0.3; p.ground = true; a.tick(&p, false) }
    assert!(a.cur.amt > 0.9 && a.cur.limb > 3.0, "balanço: amt={}", a.cur.amt);
}

/// game/model+hand: toda geometria finita, triângulos válidos; mão usa o pipeline Hand e corpo tem ~100 triângulos (barato).
#[test] fn corpo_e_mao() {
    use rc_game::{anim::Anim, hand, model, player::Player};
    use rc_gfx::Pipeline;
    let (mut p, bl) = (Player::default(), rc_world::block::vanilla());
    p.pitch = 0.4; let a = Anim::new(&p).at(0.5);
    for (nome, b) in [("corpo", model::player(&p, &a, false)), ("agachado", model::player(&p, &a, true)), ("braço", hand::hand(&p, &a, 0, &bl)), ("bloco", hand::hand(&p, &a, rc_world::block::GRASS, &bl))] {
        assert!(!b.indices.is_empty() && b.indices.len() % 3 == 0, "{nome}");
        assert!(b.indices.iter().all(|&i| (i as usize) < b.vertices.len()), "{nome}: índice fora");
        assert!(b.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite())), "{nome}: NaN");
        assert_eq!(b.pipeline == Pipeline::Hand, nome == "braço" || nome == "bloco", "{nome}");
    }
    assert!(model::player(&p, &a, false).indices.len() / 3 < 300);
}

/// gfx: lote Hand sempre à frente do mundo, mesmo colado numa parede (profundidade espremida), e some atrás do plano near.
#[test] fn mao_na_frente() {
    use rc_gfx::*;
    let v = |x: f32, y: f32, z: f32, c: u32| Vertex { pos: [x, y, z], uv: [0, 0], rgba: c, tile: 0 };
    let quad = |p: Pipeline, z: f32, c: u32| Batch { pipeline: p, vertices: vec![v(-5., -5., z, c), v(5., -5., z, c), v(5., 5., z, c), v(-5., 5., z, c)], indices: vec![0, 1, 2, 0, 2, 3] };
    // câmera na origem olhando +z, projeção simples: x/y/w = z, z_ndc = (z - 0.05) / z
    let vp = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., -0.05], [0., 0., 1., 0.]];
    let mut g = create(16, 16, None);
    let mut l = DrawList { view_proj: vp, hand_proj: rc_game::hand::hand_proj(&vp), batches: vec![] };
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
    let (mut p, mut k) = (Player::default(), [false; 256]); p.pos = [0.5, 4.0, 0.5]; p.prev = p.pos;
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
