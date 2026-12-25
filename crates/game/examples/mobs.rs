//! Carga: `cargo run --release -p rc-game --example mobs [N]`: N de cada mob juntos, de noite, com tochas.
use rc_game::{Game, chicken::Chicken, people::Person, zombie::Zombie};
use rc_core::BlockPos;
fn main() {
    let n: usize = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(30);
    let mut g = Game::new(&[]);
    let mut gfx = rc_gfx::create(320, 180, None);
    g.handle(rc_platform::Event::Resize { w: 320, h: 180 });
    g.world.time = 18000;
    g.frame(gfx.as_mut());
    let p = g.player.pos;
    let t = (1..2000u16).find(|&i| rc_world::block::is_torch(i)).unwrap();
    g.world.set(BlockPos::new(p[0] as i32 + 2, p[1] as i32, p[2] as i32 + 6), t);
    g.chickens.clear(); g.people.clear(); g.zombies.clear();
    for i in 0..n {
        let q = [p[0] - 4.0 + (i % 8) as f32, p[1], p[2] + 4.0 + (i / 8) as f32 * 0.7];
        g.chickens.push(Chicken::new(q, i as u32 + 1)); g.people.push(Person::new(q, i % 2 == 0, i as u32 + 1)); g.zombies.push(Zombie::new(q));
    }
    g.player.creative = true; g.player.yaw = 0.0; g.player.pitch = 0.2;
    for _ in 0..3 { g.frame(gfx.as_mut()) }
    let s = std::time::Instant::now(); for _ in 0..40 { g.tick() } let tk = s.elapsed().as_secs_f64() * 25.0;
    let (mut sum, mut max) = (0.0f64, 0.0f64); for i in 0..90 { if i % 3 == 0 { g.tick() } let s = std::time::Instant::now(); g.frame(gfx.as_mut()); let d = s.elapsed().as_secs_f64() * 1000.0; sum += d; max = max.max(d) } let fr = sum / 90.0;
    println!("pior quadro {max:.1} ms");
    println!("n={n} tick {tk:.2} ms  quadro {fr:.2} ms");
}
