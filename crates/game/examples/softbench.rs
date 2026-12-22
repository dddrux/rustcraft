//! Bench do rasterizador soft: `cargo run --release -p rc-game --example softbench [W H quadros saida.ppm]` (1 thread, view 4 = perfil do Ferrix).
use rc_game::Game;
use rc_gfx::{soft::Soft, Backend};
struct T(Soft, std::cell::Cell<f64>, std::cell::Cell<usize>);
impl Backend for T {
    fn name(&self) -> &'static str { "t" }
    fn resize(&mut self, w: u32, h: u32) { self.0.resize(w, h) }
    fn render(&mut self, l: &rc_gfx::DrawList) -> usize { let t = std::time::Instant::now(); let r = self.0.render(l); self.1.set(self.1.get() + t.elapsed().as_secs_f64()); self.2.set(r); r }
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { self.0.framebuffer() }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize, d: u32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (w, h, n) = (g(1, 426), g(2, 256), g(3, 60));
    let mut st = rc_core::settings::get(); st.threads = 1; st.view = 4; st.scale = 1; rc_core::settings::set(st);
    let mut game = Game::new(&[]);
    game.handle(rc_platform::Event::Resize { w, h });
    game.player.yaw = 0.5; game.player.pitch = 0.35;
    let mut s = T(Soft::new(w, h), Default::default(), Default::default());
    for _ in 0..40 { game.tick() }
    for _ in 0..3 { game.frame(&mut s); }
    s.1.set(0.0); let t = std::time::Instant::now();
    for _ in 0..n { game.frame(&mut s); }
    let dt = t.elapsed().as_secs_f64() / n as f64;
    let (_, _, px) = s.framebuffer().unwrap();
    let hash = px.iter().fold(0xcbf29ce484222325u64, |h, &p| (h ^ p as u64).wrapping_mul(0x100000001b3));
    println!("{w}x{h}: {:.2} ms/quadro ({:.1} fps), so raster {:.2} ms, {} tris, hash {hash:016x}", dt * 1e3, 1.0 / dt, s.1.get() / n as f64 * 1e3, s.2.get());
    if let Some(o) = a.get(4) {
        let mut b = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in px { b.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]) }
        std::fs::write(o, b).unwrap();
    }
}
