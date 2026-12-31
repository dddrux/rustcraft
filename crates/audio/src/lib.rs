//! Áudio 100% procedural: nenhum arquivo de som da Mojang. Sons = funções que geram PCM.
pub mod synth;
pub mod output;
#[cfg(windows)] mod windows;
#[cfg(target_os = "android")] mod android;
#[cfg(target_os = "android")] pub use android::Track;
#[cfg(target_os = "ios")] mod ios;
/// App em segundo plano: silencia (só Android e iOS usam; no desktop não faz nada).
pub fn set_paused(_on: bool) {
    #[cfg(target_os = "android")] android::PAUSED.store(_on, std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_os = "ios")] ios::PAUSED.store(_on, std::sync::atomic::Ordering::Relaxed);
}
