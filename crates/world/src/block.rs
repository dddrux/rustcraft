use rc_core::Registry;

/// Propriedades de um bloco. Dados puros: mods adicionam blocos só preenchendo isto.
#[derive(Clone, Debug)]
pub struct Block { pub opaque: bool, pub light: u8, pub hardness: f32 }

pub type Blocks = Registry<Block>;

/// Blocos vanilla mínimos (IDs fixos como na 1.12.2: 0 ar, 1 pedra...). Expandir por patch.
pub fn vanilla() -> Blocks {
    let mut r = Blocks::default();
    r.register("air",   Block { opaque: false, light: 0, hardness: 0.0 });
    r.register("stone", Block { opaque: true,  light: 0, hardness: 1.5 });
    r
}
