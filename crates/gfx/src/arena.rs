//! Vértice compacto (16 bytes em vez de 24) e arena: várias malhas de chunk de uma região 8x8 dividem o mesmo par de
//! buffers, e a região inteira sai num `glMultiDrawElements` (ideia do Sodium). Aqui só há a parte sem OpenGL.
use crate::Vertex;

/// Posição em 1/128 de bloco a partir da origem da região.
#[repr(C)] #[derive(Clone, Copy)]
pub struct Packed { pub pos: [u16; 3], pub tile: u16, pub uv: [u16; 2], pub rgba: u32 }
pub const STRIDE: usize = 16;
pub const SCALE: f32 = 1.0 / 128.0;
/// Capacidade normal de uma página (1 MiB de vértices + 512 KiB de índices).
pub const PAGE_V: u32 = 65536;
pub const PAGE_I: u32 = 131072;

/// Região de 128x128 blocos; a origem tem folga de 64, então um vértice na borda serve para qualquer lado.
pub fn region(v: &Vertex) -> (i32, i32) { ((v.pos[0] / 128.0).floor() as i32, (v.pos[2] / 128.0).floor() as i32) }
pub fn origin(r: (i32, i32)) -> [f32; 3] { [(r.0 * 128 - 64) as f32, -64.0, (r.1 * 128 - 64) as f32] }
pub fn pack(v: &Vertex, o: [f32; 3]) -> Packed {
    Packed { pos: std::array::from_fn(|i| ((v.pos[i] - o[i]) / SCALE).round() as u16), tile: v.tile, uv: v.uv, rgba: v.rgba }
}

/// Espaços livres (início, tamanho) em ordem; primeiro que couber, vizinhos são reunidos ao liberar.
pub struct Free(Vec<(u32, u32)>, u32);
impl Free {
    pub fn new(cap: u32) -> Self { Self(vec![(0, cap)], cap) }
    pub fn empty(&self) -> bool { self.0 == [(0, self.1)] }
    pub fn alloc(&mut self, n: u32) -> Option<u32> {
        let k = self.0.iter().position(|f| f.1 >= n)?;
        let at = self.0[k].0;
        self.0[k] = (at + n, self.0[k].1 - n);
        if self.0[k].1 == 0 { self.0.remove(k); }
        Some(at)
    }
    pub fn free(&mut self, at: u32, n: u32) {
        let k = self.0.partition_point(|f| f.0 < at);
        self.0.insert(k, (at, n));
        if k + 1 < self.0.len() && at + n == self.0[k + 1].0 { self.0[k].1 += self.0.remove(k + 1).1 }
        if k > 0 && self.0[k - 1].0 + self.0[k - 1].1 == at { self.0[k - 1].1 += self.0.remove(k).1 }
    }
}
