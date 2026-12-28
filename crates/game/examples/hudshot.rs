//! Captura do HUD (soft): hotbar com os bichos em 3D, corações e fome. `cargo run --release -p rc-game --example hudshot saida.ppm`
use rc_gfx::{Backend, DrawList};
use rc_world::block::{CHICKEN_EGG, COW_EGG, PIG_EGG};
fn main() {
    let out = std::env::args().nth(1).unwrap_or("hud.ppm".into());
    let g = rc_game::Game::new(&[]);
    let mut gfx = rc_gfx::soft::Soft::new(640, 480);
    let mut v = rc_game::survival::Vitals::default(); v.health = 13;
    let items = [CHICKEN_EGG, COW_EGG, PIG_EGG, rc_world::block::SHEEP_EGG, rc_world::block::CAVY_EGG, 0, 0, 0, 0];
    let batches = vec![rc_game::hud::hud(640, 480, 0, &items, &g.blocks), rc_game::survival::hud(640, 480, &v, 14, 0)];
    gfx.render(&DrawList { view_proj: Default::default(), hand_proj: Default::default(), batches, fog: [0.0; 2], fog_rgb: [0.0; 3], day: 1.0, sun: [0.0; 3], fx: 0.0, casters: vec![], lamps: Default::default(), weather: [0.0; 2] });
    let (w, h, px) = gfx.framebuffer().unwrap();
    let mut o = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in px { o.extend([(c >> 16) as u8, (c >> 8) as u8, *c as u8]) }
    std::fs::write(out, o).unwrap();
}
