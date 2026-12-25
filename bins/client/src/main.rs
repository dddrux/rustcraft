#[cfg(all(target_os = "linux", target_env = "musl"))] mod falloc;
#[cfg(all(target_os = "linux", target_env = "musl"))] #[global_allocator] static A: falloc::FAlloc = falloc::FAlloc::new();
#[cfg(target_os = "ios")]
fn main() { rc_platform::ios::run(rc_client::run) }
#[cfg(not(target_os = "ios"))]
fn main() {
    use rc_platform::{headless::Headless, native, Platform};
    // Instalado como .epe (Ferrix): os assets ficam ao lado do binário, não no diretório atual.
    if !std::path::Path::new("assets").exists() { for d in ["/home/live/apps/rustcraft", "/usr/share/rustcraft"] { if std::path::Path::new(d).join("assets").exists() { let _ = std::env::set_current_dir(d); break } } }
    // Janela nativa (X11/Win32); sem ela (SSH, CI) cai em headless por 60 quadros.
    let mut p: Box<dyn Platform> = native("Rustcraft", 854, 480).unwrap_or_else(|e| { eprintln!("sem janela ({e}); modo headless"); Box::new(Headless::new(60)) });
    rc_client::run(p.as_mut());
}
