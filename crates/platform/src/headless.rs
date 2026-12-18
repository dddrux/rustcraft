use super::*;
use std::time::Instant;

/// Plataforma sem janela: testes, servidor dedicado e CI.
pub struct Headless { t0: Instant, frames: u32, max: u32 }
impl Headless { pub fn new(max_frames: u32) -> Self { Self { t0: Instant::now(), frames: 0, max: max_frames } } }

impl Platform for Headless {
    fn poll(&mut self) -> Vec<Event> { if self.frames >= self.max { vec![Event::Quit] } else { vec![] } }
    fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    fn present(&mut self) { self.frames += 1 }
    fn read(&self, p: &str) -> std::io::Result<Vec<u8>> { std::fs::read(p) }
}
