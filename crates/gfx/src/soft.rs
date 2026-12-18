use super::*;

/// Backend por software (estilo TinyGL: z-buffer + triângulos gouraud). Roda em qualquer lugar.
pub struct Soft { pub w: u32, pub h: u32, pub color: Vec<u32>, pub depth: Vec<f32> }
impl Soft {
    pub fn new(w: u32, h: u32) -> Self { Self { w, h, color: vec![0; (w * h) as usize], depth: vec![1.0; (w * h) as usize] } }
}
impl Backend for Soft {
    fn name(&self) -> &'static str { "soft" }
    fn resize(&mut self, w: u32, h: u32) { *self = Soft::new(w, h) }
    fn render(&mut self, l: &DrawList) -> usize {
        self.color.fill(0); self.depth.fill(1.0);
        // TODO(patch): rasterização real (clip, setup, scanline).
        l.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}
