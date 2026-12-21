//! Cache de malhas no Vulkan: quadro 1 (sobe) == quadro 4 (já residente, sem cópia na CPU). `DISPLAY=:N RC_GFX=vulkan cargo run --release -p rc-game --example vkmesh`
use rc_game::Game;
fn main() {
    let (w, h) = (640, 360);
    std::env::set_var("RC_GFX", "vulkan");
    let mut p = rc_platform::native("vkmesh", w, h).expect("precisa de janela (DISPLAY)");
    for _ in 0..5 { p.poll(); }
    let exts = p.vk_exts();
    let mut vk = rc_gfx::vulkan::Vk::new(w, h, exts, &mut |i, g| p.vk_surface(i, g)).expect("Vulkan");
    let mut g = Game::new(&[]);
    g.handle(rc_platform::Event::Resize { w, h });
    g.player.yaw = 0.5; g.player.pitch = 0.35;
    for _ in 0..30 { g.tick() }
    vk.capture_next(); g.frame(&mut vk); let (_, _, a) = vk.read();
    for _ in 0..2 { g.frame(&mut vk); }
    vk.capture_next(); g.frame(&mut vk); let (_, _, b) = vk.read();
    let d = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    println!("pixels diferentes quadro1 x quadro4: {d}");
    println!("malhas residentes: {}", vk.cached());
    assert!(vk.cached() > 0 && d == 0 || d == 0 && vk.cached() > 0);
    assert_eq!(d, 0, "malha em cache desenhou diferente");
}
