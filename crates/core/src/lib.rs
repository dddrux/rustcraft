//! Tipos base compartilhados. Sem dependências, sem I/O.
pub mod pos;
pub mod registry;
pub use pos::{BlockPos, ChunkPos};
pub use registry::Registry;

/// Taxa fixa de lógica, igual ao Minecraft (20 TPS). Render é desbloqueado.
pub const TPS: u32 = 20;
pub const TICK_SECS: f64 = 1.0 / TPS as f64;
