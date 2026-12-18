//! Paridade Vulkan x soft: `DISPLAY=:N RC_GFX=vulkan cargo run --release -p rc-game --example vkcmp [prefixo]` -> <p>_vk.ppm, <p>_soft.ppm e % de pixels diferentes.
use rc_game::Game;
fn ppm(w: u32, h: u32, px: &[u32]) -> Vec<u8> { let mut o = format!("P6\n{w} {h}\n255\n").into_bytes(); for p in px { o.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]) } o }
fn main() {
    let pre = std::env::args().nth(1).unwrap_or("vkcmp".into());
    let (w, h) = (854, 480);
    std::env::set_var("RC_GFX", "vulkan");   // janela sem visual GLX
    let mut p = rc_platform::native("vkcmp", w, h).expect("precisa de janela (DISPLAY)");
    for _ in 0..5 { p.poll(); }
    let exts = p.vk_exts();
    let mut vk = rc_gfx::vulkan::Vk::new(w, h, exts, &mut |i, g| p.vk_surface(i, g)).expect("Vulkan");
    println!("{}", vk.info);
    let mut soft = rc_gfx::soft::Soft::new(w, h);
    let mut g = Game::new(&[]);
    g.handle(rc_platform::Event::Resize { w, h });
    g.player.yaw = 0.5; g.player.pitch = 0.35;
    for _ in 0..30 { g.tick() }
    g.frame(&mut soft); let (_, _, a) = rc_gfx::Backend::framebuffer(&soft).map(|(w, h, p)| (w, h, p.to_vec())).unwrap();
    // o jogo entrega a DrawList ao backend dentro de `frame`; capturamos o quadro do Vulkan no mesmo estado
    vk.capture_next(); g.frame(&mut vk); let (vw, vh, b) = vk.read();
    assert_eq!((vw, vh), (w, h), "tamanho da swapchain difere da janela");
    let d = a.iter().zip(&b).filter(|(x, y)| (0..3).any(|s| ((**x >> (s * 8)) & 255).abs_diff((**y >> (s * 8)) & 255) > 24)).count();
    println!("pixels diferentes (>24): {:.2}%", d as f64 * 100.0 / a.len() as f64);
    std::fs::write(format!("{pre}_soft.ppm"), ppm(w, h, &a)).unwrap(); std::fs::write(format!("{pre}_vk.ppm"), ppm(w, h, &b)).unwrap();
}
