use rc_game::Game;
use rc_gfx::{soft::Soft, Backend};

#[test]
fn terrain_is_visible() {
    let mut g = Game::new(&[]);
    g.player.pitch = 0.6;
    let mut s = Soft::new(320, 180);
    g.frame(&mut s);
    let (w, h, px) = s.framebuffer().unwrap();
    let non = px.iter().filter(|&&p| p != 0xFF78_A7FF).count();
    assert!(non as f32 > 0.3 * (w * h) as f32, "só {non} pixels de terreno");
}
