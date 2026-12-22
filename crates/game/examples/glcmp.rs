//! Paridade GL x soft: `DISPLAY=:N cargo run --release -p rc-game --example glcmp [saida_prefixo]` -> <p>_gl.ppm, <p>_soft.ppm e % de pixels diferentes.
use rc_game::Game;
fn ppm(w: u32, h: u32, px: &[u32]) -> Vec<u8> { let mut o = format!("P6\n{w} {h}\n255\n").into_bytes(); for p in px { o.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]) } o }
fn main() {
    let pre = std::env::args().nth(1).unwrap_or("cmp".into());
    let (w, h) = (854, 480);
    let mut p = rc_platform::native("glcmp", w, h).expect("precisa de janela (DISPLAY)");
    for _ in 0..5 { p.poll(); }
    assert!(p.gl_ready(), "sem contexto GL");
    let ld = |n: &str| p.gl_proc(n);
    let mut gl = rc_gfx::gl::Gl::new(w, h, &ld).expect("GL");
    println!("{}", gl.info);
    let mut soft = rc_gfx::soft::Soft::new(w, h);
    let mut g = Game::new(&[]);
    g.handle(rc_platform::Event::Resize { w, h });
    g.player.yaw = 0.5; g.player.pitch = 0.35;
    for _ in 0..30 { g.tick() }
    g.frame(&mut soft); g.frame(&mut gl);
    let (_, _, a) = rc_gfx::Backend::framebuffer(&soft).unwrap(); let (_, _, b) = gl.read();
    let d = a.iter().zip(&b).filter(|(x, y)| (0..3).any(|s| ((**x >> (s * 8)) & 255).abs_diff((**y >> (s * 8)) & 255) > 24)).count();
    println!("pixels diferentes (>24): {:.2}%", d as f64 * 100.0 / a.len() as f64);
    std::fs::write(format!("{pre}_soft.ppm"), ppm(w, h, a)).unwrap(); std::fs::write(format!("{pre}_gl.ppm"), ppm(w, h, &b)).unwrap();
}
