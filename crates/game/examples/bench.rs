//! Benchmark headless do render: `cargo run --release -p rc-game --example bench [W H]`. Imprime FPS e hash da imagem.
use rc_game::Game;
fn main() {
    let a: Vec<u32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let (w, h) = (a.first().copied().unwrap_or(854), a.get(1).copied().unwrap_or(480));
    let mut g = Game::new(&[]);
    let mut gfx = rc_gfx::create(w, h, None);
    g.handle(rc_platform::Event::Resize { w, h });
    let mut hash = 0u64;
    for (i, yaw) in [0.0f32, 1.6, 3.2, 4.8].into_iter().enumerate() {
        g.player.yaw = yaw; g.player.pitch = -0.25 + 0.1 * i as f32;
        g.frame(gfx.as_mut()); // aquecimento + malhas
        let t = std::time::Instant::now(); let n = 60;
        for _ in 0..n { g.frame(gfx.as_mut()) }
        let s = t.elapsed().as_secs_f64();
        println!("yaw {yaw:.1}: {:.0} FPS ({:.2} ms/quadro)", n as f64 / s, s * 1000.0 / n as f64);
        if let Ok(d) = std::env::var("BENCH_DUMP") { let b: Vec<u8> = gfx.framebuffer().unwrap().2.iter().flat_map(|p| p.to_le_bytes()).collect(); std::fs::write(format!("{d}{i}.bin"), b).unwrap() }
        for p in gfx.framebuffer().unwrap().2 { hash = hash.wrapping_mul(1099511628211) ^ *p as u64 }
    }
    println!("HASH {hash:016x}");
}
