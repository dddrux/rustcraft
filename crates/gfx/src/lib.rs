//! Camada gráfica ÚNICA. O jogo só gera `DrawList`; backends só implementam `Backend`.
//! Soft/GL/Vulkan compartilham: formato de vértice, lista de draw e o mesmo "shader" lógico (`Pipeline`).
//! Assim nada é escrito 2x: a paridade é garantida pelo trait + testes de imagem em `backend_conformance`.
pub mod atlas;
pub mod pool;
pub mod soft;
#[cfg(feature = "gl")] pub mod gl;
#[cfg(feature = "vulkan")] pub mod vulkan;

/// Vértice compacto: posição, uv (1/16 de texel; repete a cada 16 texels), cor empacotada e `tile` do atlas (`atlas::tile`; 0 = só cor).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub pos: [f32; 3], pub uv: [u16; 2], pub rgba: u32, pub tile: u16 }

/// Pipelines fixos: poucos estados = poucos trocas = rápido em GPUs fracas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// `Hand`: mão/item em 1ª pessoa — usa `DrawList::hand_proj` (profundidade espremida: sempre na frente do mundo, sem atravessar paredes).
pub enum Pipeline { Opaque, Cutout, Translucent, Ui, Hand }

/// Um lote de triângulos já em espaço de mundo. Um lote por seção de chunk (16³).
pub struct Batch { pub pipeline: Pipeline, pub vertices: Vec<Vertex>, pub indices: Vec<u32> }

#[derive(Default)]
pub struct DrawList { pub view_proj: [[f32; 4]; 4], pub hand_proj: [[f32; 4]; 4], pub batches: Vec<Batch> }

pub trait Backend {
    fn name(&self) -> &'static str;
    fn resize(&mut self, w: u32, h: u32);
    /// Envia a lista; retorna nº de triângulos desenhados (útil p/ métricas e testes).
    fn render(&mut self, list: &DrawList) -> usize;
    /// Pixels 0xAARRGGBB prontos p/ `Platform::blit` (só backends por software; GL/Vulkan apresentam sozinhos).
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { None }
}

/// Escolhe backend em runtime: Vulkan > GL > Soft, conforme features e suporte.
pub fn create(w: u32, h: u32) -> Box<dyn Backend> {
    // TODO(patch): sondar Vulkan/GL; por ora sempre Soft.
    Box::new(soft::Soft::new(w, h))
}
