//! Captura do inventário (soft, sem janela): `cargo run --release -p rc-game --example uishot saida.ppm [aba] [criativo 0|1]`
use rc_game::Game;
use rc_platform::Event;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (w, h) = (640, 480);
    let mut g = Game::new(&[]);
    let mut gfx = rc_gfx::soft::Soft::new(w, h);
    g.handle(Event::Resize { w, h });
    g.player.creative = a.get(3).map_or(false, |c| c == "1");
    g.tick(); g.frame(&mut gfx);
    g.handle(Event::Key { code: 69, down: true });
    g.frame(&mut gfx);
    let (w, h, px) = rc_gfx::Backend::framebuffer(&gfx).unwrap();
    let mut o = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in px { o.extend([(c >> 16) as u8, (c >> 8) as u8, *c as u8]) }
    std::fs::write(&a[1], o).unwrap();
}
