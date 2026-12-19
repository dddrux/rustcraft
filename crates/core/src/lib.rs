//! Tipos base compartilhados + configurações (`settings`, único I/O: options.txt). Sem dependências.
pub mod pos;
pub mod registry;
pub mod settings;
pub use pos::{BlockPos, ChunkPos};
pub use registry::Registry;

/// Taxa fixa de lógica, igual ao Minecraft (20 TPS). Render é desbloqueado.
pub const TPS: u32 = 20;
pub const TICK_SECS: f64 = 1.0 / TPS as f64;

/// Chamar no início de uma thread de fundo (geração/malha): baixa a prioridade dela (nice 15, só Linux) para que a thread principal e a do
/// driver gráfico nunca fiquem esperando CPU quando todos os núcleos estão ocupados — era a causa das pausas curtas ao voar.
pub fn background_thread() {
    #[cfg(target_os = "linux")]
    unsafe {
        extern "C" { fn setpriority(which: i32, who: u32, prio: i32) -> i32; fn gettid() -> i32; }
        setpriority(0, gettid() as u32, 15);   // PRIO_PROCESS + tid = só esta thread
    }
}
