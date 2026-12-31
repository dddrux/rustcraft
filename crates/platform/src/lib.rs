//! Camada de portabilidade: TUDO que depende de SO passa por aqui.
//! Para portar a um sistema novo: implemente `Platform` (mínimo: `poll`, `now`, `blit`)
//! ou, sem tocar neste crate, forneça 3 callbacks C via `ffi::Host` (ver docs/PORTING.md).
pub mod ffi;
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))] pub mod glx;
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))] pub mod vkx;
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))] pub mod fbdev;
pub mod frame;
#[cfg(target_os = "linux")] pub mod gamepad;
#[cfg(windows)] #[path = "gamepad_win.rs"] pub mod gamepad;
#[cfg(not(any(target_os = "linux", windows)))] pub mod gamepad { pub fn exists(_: &str) -> bool { false } #[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct PadState { pub axes: [f32; 8], pub buttons: u32 } }
pub mod headless;
pub mod keys;
#[cfg(windows)] pub mod win32;
#[cfg(target_os = "android")] pub mod android;
pub mod jni;
#[cfg(target_os = "ios")] pub mod ios;
pub mod touch;
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))] pub mod x11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { Quit, Key { code: u32, down: bool }, MouseMove { dx: f32, dy: f32 }, Button { btn: u8, down: bool }, Scroll(i32), Resize { w: u32, h: u32 }, Focus(bool), MousePos { x: f32, y: f32 }, Char(char) }

/// Contrato único com o SO. `code` de `Key` segue `keys` (ASCII p/ letras/dígitos, resto = VK do Windows).
/// `Focus(false)`: a janela perdeu o foco (o jogo reduz o uso de CPU/GPU).
/// `MouseMove` = deltas (câmera); `MousePos` = posição do ponteiro solto, em pixels da janela.
/// `Button`: 0 esquerdo, 1 direito, 2 meio. `Scroll`: +1 = roda para cima.
pub trait Platform {
    /// Eventos pendentes (não bloqueia).
    fn poll(&mut self) -> Vec<Event>;
    /// Tempo monotônico em segundos.
    fn now(&self) -> f64;
    /// Envia o framebuffer (pixels 0xAARRGGBB, linha a linha, `w*h`) para a janela. Sem janela = no-op.
    fn blit(&mut self, _w: u32, _h: u32, _argb: &[u32]) {}
    /// Fecha o quadro (flush/swap).
    fn present(&mut self) {}
    /// Captura o mouse (cursor preso no centro; só deltas). Padrão: no-op.
    fn grab(&mut self, _on: bool) {}
    /// É uma janela de desktop? (o launcher separado só existe nelas)
    fn windowed(&self) -> bool { false }
    /// Estado do gamepad (nenhum = `None`).
    fn gamepad(&mut self) -> Option<gamepad::PadState> { None }
    /// Tela dividida: ocupa a metade `Some(0)` esquerda / `Some(1)` direita (`None` = tudo) e passa a ler o controle `pad`.
    fn split(&mut self, _half: Option<u8>, _pad: &str) {}
    /// O SO desenha o ponteiro e envia `MousePos` quando solto? Senão o jogo desenha o seu.
    fn has_cursor(&self) -> bool { false }
    /// Liga/desliga tela cheia (F11). Padrão: no-op (Android já é tela cheia). O SO responde com `Event::Resize`.
    fn fullscreen(&mut self, _on: bool) {}
    /// Contexto OpenGL já corrente nesta janela? (criado em `open` quando `gl_wanted()`; o `present` faz o swap).
    fn gl_ready(&self) -> bool { false }
    /// Endereço de função GL (nulo = ausente). Só vale se `gl_ready()`.
    fn gl_proc(&self, _name: &str) -> *const std::ffi::c_void { std::ptr::null() }
    /// Vulkan: extensões de instância exigidas pela janela (vazio = sem Vulkan nesta porta).
    fn vk_exts(&self) -> &'static [&'static str] { &[] }
    /// Cria o VkSurfaceKHR da janela. `gipa` = vkGetInstanceProcAddr. 0 = falhou.
    fn vk_surface(&mut self, _instance: usize, _gipa: *const std::ffi::c_void) -> u64 { 0 }
    /// Retângulos `([x0, y0, x1, y1], 0xRRGGBBAA)` que o jogo desenha por cima de tudo (controles de toque).
    fn overlay(&mut self) -> Vec<([f32; 4], u32)> { Vec::new() }
    /// A janela foi recriada e a superfície Vulkan precisa ser refeita?
    fn surface_changed(&mut self) -> bool { false }
    /// Leitura de arquivo (no Android cai nos assets do APK).
    fn read(&self, p: &str) -> std::io::Result<Vec<u8>> { std::fs::read(p) }
}

/// Cria a janela nativa do SO atual (Linux/BSD: X11 · Windows: Win32).
/// Android não passa por aqui: o SO chama `ANativeActivity_onCreate` (ver `android_entry!`); iOS entra por `ios::run`.
#[cfg(all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))]
pub fn native(title: &str, w: u32, h: u32) -> std::io::Result<Box<dyn Platform>> { match x11::X11::open(title, w, h) {
    Ok(x) => Ok(Box::new(x)),
    Err(e) => match fbdev::Fb::open() { Ok(f) => Ok(Box::new(f)), Err(e2) => Err(std::io::Error::new(e2.kind(), format!("X11: {e}; fbdev: {e2}"))) },   // sem X11: console Linux / Ferrix (/dev/fb0 + evdev)
} }
#[cfg(windows)]
pub fn native(title: &str, w: u32, h: u32) -> std::io::Result<Box<dyn Platform>> { Ok(Box::new(win32::Win32::open(title, w, h)?)) }
#[cfg(not(any(windows, all(unix, not(any(target_os = "android", target_os = "macos", target_os = "ios"))))))]
pub fn native(_: &str, _: u32, _: u32) -> std::io::Result<Box<dyn Platform>> {
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "sem janela nativa neste SO: use ffi::Bridge (docs/PORTING.md)"))
}

/// Tenta OpenGL nas janelas nativas? Padrão sim; `RC_GFX=soft` ou `vulkan` não (a janela fica com o visual comum; o soft é sempre a reserva).
pub fn gl_wanted() -> bool { matches!(rc_core::settings::get().gfx, rc_core::settings::Gfx::Auto | rc_core::settings::Gfx::Gl) }
