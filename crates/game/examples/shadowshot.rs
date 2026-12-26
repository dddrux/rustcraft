//! Captura com sombras ligadas (GL): `RC_SHADOWS=1 xvfb-run -a cargo run --release -p rc-game --example shadowshot saida.ppm [hora]`
use rc_game::Game;
fn main() {
    let out = std::env::args().nth(1).unwrap_or("shadow.ppm".into());
    let time: u64 = std::env::args().nth(2).and_then(|t| t.parse().ok()).unwrap_or(2500);
    let (w, h) = (640, 360);
    let mut p = rc_platform::native("shadowshot", w, h).expect("precisa de DISPLAY");
    for _ in 0..5 { p.poll(); }
    let ld = |n: &str| p.gl_proc(n);
    let mut gl = rc_gfx::gl::Gl::new(w, h, &ld).expect("GL");
    let mut g = Game::new(&[]);
    g.handle(rc_platform::Event::Resize { w, h });
    for _ in 0..30 { g.tick() }
    // plataforma de pedra com um pilar e uma ponte, para a sombra ter onde cair
    let at = g.player.pos.map(|v| v.floor() as i32);
    let y = at[1] + 45;
    let mut set = |x: i32, dy: i32, z: i32| g.world.set(rc_core::BlockPos::new(at[0] + x, y + dy, at[2] + z), rc_world::block::STONE);
    for x in -8..=8 { for z in -12..=2 { set(x, 0, z) } }
    for dy in 1..=3 { set(-2, dy, -6); }
    for x in 1..=3 { set(x, 3, -5) }
    for x in 3..=7 { for z in -11..=-6 { g.world.set(rc_core::BlockPos::new(at[0] + x, y, at[2] + z), rc_world::block::WATER); } }
    g.player.pos = [at[0] as f32 + 0.5, (y + 4) as f32, at[2] as f32 + 1.5];
    g.player.flying = true;
    g.player.yaw = std::f32::consts::PI; g.player.pitch = 0.6;
    g.world.time = time;
    g.tick(); g.player.pos[1] = (y + 4) as f32; g.tick(); g.player.pos[1] = (y + 4) as f32; g.tick();
    for _ in 0..80 { g.frame(&mut gl); std::thread::sleep(std::time::Duration::from_millis(30)); g.player.pos[1] = (y + 4) as f32; }
    let (w, h, px) = gl.read();
    let mut o = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in px { o.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8]) }
    std::fs::write(out, o).unwrap();
}
