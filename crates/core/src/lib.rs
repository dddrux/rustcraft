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
/// true = 1 CPU (ou desconhecido, caso do Ferrix): threads de fundo precisam ser educadas, pois o Ferrix não tem prioridade de thread (setpriority = ENOSYS).
pub fn single_cpu() -> bool {
    static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::thread::available_parallelism().map_or(true, |n| n.get() == 1))
}
/// Chamar ao fim de cada tarefa de fundo (`t` = início dela): em 1 CPU dorme 2x o tempo da tarefa (fundo usa ~1/3 da CPU, o resto fica p/ o render).
pub fn background_pause(t: std::time::Instant) {
    if single_cpu() { std::thread::sleep(t.elapsed().mul_f32(2.0).min(std::time::Duration::from_millis(40))) }
}
pub fn background_thread() {
    #[cfg(target_os = "linux")]
    unsafe {
        extern "C" { fn setpriority(which: i32, who: u32, prio: i32) -> i32; fn gettid() -> i32; }
        setpriority(0, gettid() as u32, 15);   // PRIO_PROCESS + tid = só esta thread
    }
}
