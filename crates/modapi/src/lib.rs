//! API de mods. Dois níveis:
//!  1) DADOS (JSON/TOML em mods/*/): blocos, itens, receitas, loot — sem código.
//!  2) CÓDIGO: `trait Mod` com hooks; compilado junto (Rust) ou, futuro, como WASM (portátil, sandbox).
use rc_world::{block::Block, Blocks};

/// Contexto entregue ao mod na inicialização: só o que ele pode mudar.
pub struct Registries<'a> { pub blocks: &'a mut Blocks }

pub trait Mod {
    fn id(&self) -> &'static str;
    fn init(&self, r: &mut Registries);
    /// Hooks de evento (todos opcionais).
    fn on_tick(&self, _tick: u64) {}
}

/// Mod de exemplo: serve de template.
pub struct Example;
impl Mod for Example {
    fn id(&self) -> &'static str { "example" }
    fn init(&self, r: &mut Registries) { r.blocks.register("example:glow", Block { opaque: true, light: 15, hardness: 1.0, tex: "cobblestone" }); }
}
