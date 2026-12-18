use rc_platform::{headless::Headless, native, Platform};
fn main() {
    // Janela nativa (X11/Win32); sem ela (SSH, CI) cai em headless por 60 quadros.
    let mut p: Box<dyn Platform> = native("Rustcraft", 854, 480).unwrap_or_else(|e| { eprintln!("sem janela ({e}); modo headless"); Box::new(Headless::new(60)) });
    rc_client::run(p.as_mut());
}
