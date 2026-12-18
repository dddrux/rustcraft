//! Camada de portabilidade: TUDO que depende de SO passa por aqui.
//! Para portar a um kernel novo: implemente `Platform` e mais nada.
pub mod headless;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { Quit, Key { code: u32, down: bool }, MouseMove { dx: f32, dy: f32 }, Button { btn: u8, down: bool }, Scroll(i32), Resize { w: u32, h: u32 } }

pub trait Platform {
    /// Eventos pendentes (não bloqueia).
    fn poll(&mut self) -> Vec<Event>;
    /// Tempo monotônico em segundos.
    fn now(&self) -> f64;
    /// Apresenta o framebuffer/swapchain.
    fn present(&mut self);
    /// Leitura de arquivo (no Android/Web vira asset/IndexedDB).
    fn read(&self, path: &str) -> std::io::Result<Vec<u8>>;
}
