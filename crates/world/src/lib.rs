//! Mundo: blocos, chunks, (futuro) luz, geração e save em formato Anvil (1.12.2).
pub mod block;
pub mod chunk;
pub use block::{Block, Blocks};
pub use chunk::Chunk;
