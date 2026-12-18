//! Tipos base compartilhados + configurações (`settings`, único I/O: options.txt). Sem dependências.
pub mod pos;
pub mod registry;
pub mod settings;
pub use pos::{BlockPos, ChunkPos};
pub use registry::Registry;

/// Taxa fixa de lógica, igual ao Minecraft (20 TPS). Render é desbloqueado.
pub const TPS: u32 = 20;
pub const TICK_SECS: f64 = 1.0 / TPS as f64;
