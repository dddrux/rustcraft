//! OpenGL de verdade (precisa de um display, ex.: `xvfb-run`): a arena não pode mudar a imagem. Rodar com `-- --ignored`.
use rc_platform::Platform;

#[test] #[ignore] fn arena_igual_ao_caminho_antigo() {
    let mut s = rc_core::settings::get(); s.view = 8; s.lod = false; s.auto = false; s.aa = 0; rc_core::settings::set(s);
    let mut x = rc_platform::x11::X11::open("t", 640, 360).unwrap();
    assert!(x.gl_ready(), "sem contexto GL");
    let load = |n: &str| x.gl_proc(n);
    let mut gl = rc_gfx::gl::Gl::new(640, 360, &load).unwrap();
    let mut shots: Vec<Vec<Vec<u32>>> = vec![];
    for arena in [false, true] {
        gl.arena = arena;
        let mut g = rc_game::Game::new(&[]);
        use rc_gfx::Backend;
        g.loading = true;
        for _ in 0..20000 { if !g.loading { break } g.frame(&mut gl); std::thread::sleep(std::time::Duration::from_millis(1)) }
        for _ in 0..300 { g.frame(&mut gl); std::thread::sleep(std::time::Duration::from_millis(2)) }
        let mut v = vec![];
        for (yaw, pitch) in [(0.0, 0.0), (1.6, -0.3), (3.1, -0.6), (4.7, 0.2)] {
            g.player.yaw = yaw; g.player.pitch = pitch;
            for _ in 0..3 { g.frame(&mut gl); }
            let t = std::time::Instant::now();
            for _ in 0..20 { g.frame(&mut gl); gl.read(); }
            println!("arena={arena} yaw={yaw}: desenhos {} tris {} {:.1} ms/quadro (llvmpipe)", gl.draws, g.triangles(), t.elapsed().as_secs_f64() * 50.0);
            v.push(gl.read().2);
        }
        shots.push(v);
        let _ = gl.name();
    }
    for (k, (a, b)) in shots[0].iter().zip(&shots[1]).enumerate() {
        let diff = a.iter().zip(b).filter(|(a, b)| a != b).count();
        println!("vista {k}: {diff} pixels diferentes de {}", a.len());
        assert!(diff < a.len() / 500);
    }
}
