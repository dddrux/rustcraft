//! Captura headless: `cargo run --release -p rc-game --example shot -- <vista 0|1|2> <slot 0-8> <ticks de golpe> <saida.ppm> [W H] [anda 0|1] [agacha 0|1]`
use rc_game::Game;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: u32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (w, h) = (n(4, 854), n(5, 480));
    let mut g = Game::new(&[]);
    let mut gfx = rc_gfx::create(w, h, None);
    g.handle(rc_platform::Event::Resize { w, h });
    g.view = n(0, 0) as u8; g.player.hotbar.select(n(1, 0) as usize);
    g.player.yaw = 0.5; g.player.pitch = 0.35;
    if n(6, 0) == 1 { g.handle(rc_platform::Event::Key { code: 87, down: true }); }   // anda (W)
    if n(7, 0) == 1 { g.handle(rc_platform::Event::Key { code: 16, down: true }); }   // agacha (Shift)
    if std::env::var_os("SHOT_INV").is_some() { if std::env::var_os("SHOT_MENU").is_some() { g.menu = std::env::var("SHOT_MENU").ok().and_then(|v| v.parse().ok()).unwrap_or(2) } else { g.handle(rc_platform::Event::Key { code: 69, down: true }); } g.handle(rc_platform::Event::MouseMove { dx: -60.0, dy: 40.0 }); }   // E: inventário aberto
    for _ in 0..30 { g.tick() }
    if n(2, 0) > 0 { g.anim.punch(); for _ in 0..n(2, 0) { g.tick() } }
    g.frame(gfx.as_mut());
    let (w, h, px) = gfx.framebuffer().unwrap();
    let mut o = format!("P6\n{w} {h}\n255\n").into_bytes();
    for p in px { o.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]) }
    std::fs::write(a.get(3).map_or("shot.ppm", |s| s.as_str()), o).unwrap();
}
