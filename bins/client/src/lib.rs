//! Montagem do cliente: `run` serve a qualquer `Platform` (desktop, Android, ponte C).
use rc_platform::{ffi, Platform};
#[cfg(not(any(target_arch = "wasm32", target_os = "ios")))] mod update;

pub fn run(p: &mut dyn Platform) {
    // Options → Graphics = Vulkan: Vulkan (se a porta oferecer superfície); falhou -> soft. Padrão: GL se houver contexto, senão soft.
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))] if !rc_game::DIRECT.load(std::sync::atomic::Ordering::Relaxed) {   // aberto pelo launcher: quem atualiza é ele
        let _ = rc_game::CHECK.set(update::start); update::start()
    }
    let exts = p.vk_exts();
    let vk: Option<Box<dyn rc_gfx::Backend>> = if rc_core::settings::get().gfx == rc_core::settings::Gfx::Vulkan && !exts.is_empty() {
        match rc_gfx::vulkan::Vk::new(854, 480, exts, &mut |i, g| p.vk_surface(i, g)) { Ok(v) => { eprintln!("{}", v.info); Some(Box::new(v)) } Err(e) => { eprintln!("{e}; usando soft"); None } }
    } else { None };
    let ld = |n: &str| p.gl_proc(n);
    let mut gfx = vk.unwrap_or_else(|| rc_gfx::create(854, 480, if p.gl_ready() { Some(&ld) } else { None }));   // GL (Linux/Windows) ou soft portátil
    let mut game = rc_game::Game::new(&[Box::new(rc_modapi::Example)]);
    game.root = Some(".".into());
    println!("rustcraft client | gfx={} | blocos={}", gfx.name(), game.block_count());
    game.run(p, gfx.as_mut());
}

/// Android: o SO carrega a .so e chama `ANativeActivity_onCreate` (gerado aqui).
#[cfg(target_os = "android")]
fn android_main(p: &mut dyn Platform) { run(p) }
#[cfg(target_os = "android")]
rc_platform::android_entry!(android_main);

#[cfg(target_arch = "wasm32")] mod web;
/// Ponte C: qualquer host (kernel próprio, outro SO, wasm) chama isto com 3 callbacks e pronto.
#[no_mangle]
pub extern "C" fn rc_run(host: ffi::Host) { run(&mut ffi::Bridge(host)) }
