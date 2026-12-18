use rc_platform::headless::Headless;
fn main() {
    // TODO(patch): escolher Platform por cfg(target_os) (sdl-free: x11/wayland/win32/android/web).
    let mut gfx = rc_gfx::create(854, 480);
    let mut game = rc_game::Game::new(&[Box::new(rc_modapi::Example)]);
    println!("rustcraft client | gfx={} | blocos={}", gfx.name(), game.block_count());
    game.run(&mut Headless::new(60), gfx.as_mut());
}
