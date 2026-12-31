#[cfg(all(target_os = "linux", target_env = "musl"))] mod falloc;
#[cfg(all(target_os = "linux", target_env = "musl"))] #[global_allocator] static A: falloc::FAlloc = falloc::FAlloc::new();
/// Notebook com duas GPUs (Windows): os drivers NVIDIA e AMD procuram estes símbolos exportados pelo .exe (ver `gpu.def`).
#[cfg(windows)] #[used] #[no_mangle] pub static NvOptimusEnablement: u32 = 1;
#[cfg(windows)] #[used] #[no_mangle] pub static AmdPowerXpressRequestHighPerformance: u32 = 1;
/// Notebook com duas GPUs (Linux): pede a dedicada antes de carregar o driver. `DRI_PRIME` já definido manda; `RC_GPU=0` desliga.
#[cfg(target_os = "linux")]
fn gpu_dedicada() {
    use std::{env, fs};
    if env::var_os("DRI_PRIME").is_some() || env::var_os("__NV_PRIME_RENDER_OFFLOAD").is_some() || env::var("RC_GPU").as_deref() == Ok("0") { return }
    let read = |p: String| fs::read_to_string(p).unwrap_or_default().trim().to_string();
    // (é a GPU do boot?, driver) de cada /sys/class/drm/cardN
    let gpus: Vec<(bool, String)> = (0..8).filter_map(|i| {
        let d = format!("/sys/class/drm/card{i}/device");
        let drv = fs::read_link(format!("{d}/driver")).ok()?.file_name()?.to_string_lossy().into_owned();
        ["i915", "xe", "amdgpu", "radeon", "nouveau", "nvidia"].contains(&drv.as_str()).then(|| (read(format!("{d}/boot_vga")) == "1", drv))
    }).collect();
    let notebook = ["8", "9", "10", "14", "31", "32"].contains(&read("/sys/class/dmi/id/chassis_type".into()).as_str());
    let intel = gpus.iter().any(|(boot, d)| *boot && (d == "i915" || d == "xe"));
    let Some((_, drv)) = gpus.iter().find(|(boot, _)| !boot) else { return };
    if !intel && !notebook { return }   // PC de mesa: o sistema já usa a placa do monitor
    if drv == "nvidia" { env::set_var("__NV_PRIME_RENDER_OFFLOAD", "1"); env::set_var("__GLX_VENDOR_LIBRARY_NAME", "nvidia") }
    else { env::set_var("DRI_PRIME", "1") }
    eprintln!("duas GPUs: usando a dedicada ({drv}); RC_GPU=0 desliga");
}
#[cfg(target_os = "ios")]
fn main() { rc_platform::ios::run(rc_client::run) }
#[cfg(not(target_os = "ios"))]
fn main() {
    use rc_platform::{headless::Headless, native, Platform};
    #[cfg(target_os = "linux")] gpu_dedicada();
    // Instalado como .epe (Ferrix): os assets ficam ao lado do binário, não no diretório atual.
    if !std::path::Path::new("assets").exists() { for d in ["/home/live/apps/rustcraft", "/usr/share/rustcraft"] { if std::path::Path::new(d).join("assets").exists() { let _ = std::env::set_current_dir(d); break } } }
    // Pacote portátil aberto de outra pasta (atalho, duplo clique): entra na pasta do executável.
    if !std::path::Path::new("assets").exists() { if let Some(d) = std::env::current_exe().ok().as_deref().and_then(|e| e.parent()) { if d.join("assets").exists() { let _ = std::env::set_current_dir(d); } } }
    // `--jogo` = aberto pelo launcher (a tela dividida também entra direto no jogo).
    let jogo = std::env::args().any(|a| a == "--jogo") || std::env::var_os("RC_DIVIDIR").is_some();
    // Windows e Linux com janela: este processo é o launcher e o jogo abre em outro.
    let desktop = !jogo && (cfg!(windows) || cfg!(all(target_os = "linux", not(target_env = "musl"))) && std::env::var_os("DISPLAY").is_some());
    let titulo = if desktop { "Rustcraft Launcher" } else { "Rustcraft" };
    rc_platform::frame::set_title(rc_game::title_art(titulo, 2));
    // Janela nativa (X11/Win32); sem ela (SSH, CI) cai em headless por 60 quadros.
    let mut p: Box<dyn Platform> = native(titulo, 854, 480).unwrap_or_else(|e| { eprintln!("sem janela ({e}); modo headless"); Box::new(Headless::new(60)) });
    // o caminho é lido agora: depois de uma atualização o `current_exe` apontaria para o arquivo antigo
    if let (true, Ok(exe)) = (desktop && p.windowed(), std::env::current_exe()) {
        let _ = EXE.set(exe);
        let _ = rc_game::SPAWN.set(abrir_jogo);
    }
    rc_game::DIRECT.store(jogo, std::sync::atomic::Ordering::Relaxed);
    rc_client::run(p.as_mut());
}
#[cfg(not(target_os = "ios"))] static EXE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
#[cfg(not(target_os = "ios"))]
fn abrir_jogo() -> std::io::Result<std::process::Child> {
    std::process::Command::new(EXE.get().ok_or(std::io::ErrorKind::NotFound)?).arg("--jogo").spawn()
}
