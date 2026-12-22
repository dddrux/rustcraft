/// Posição de bloco no mundo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockPos { pub x: i32, pub y: i32, pub z: i32 }

/// Posição de chunk (16x16 blocos no plano XZ).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos { pub x: i32, pub z: i32 }

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    /// `>> 4` com shift aritmético = divisão por 16 arredondando p/ baixo (certo p/ negativos).
    pub const fn chunk(self) -> ChunkPos { ChunkPos { x: self.x >> 4, z: self.z >> 4 } }
    /// Coordenadas locais 0..16 dentro do chunk.
    pub const fn local(self) -> (usize, usize, usize) {
        ((self.x & 15) as usize, self.y as usize, (self.z & 15) as usize)
    }
}
