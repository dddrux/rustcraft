use rc_core::BlockPos;

const H: usize = 256;
/// Chunk com 16 seções 16³ alocadas sob demanda: céu vazio custa 0 bytes.
#[derive(Clone)]
pub struct Chunk { pub(crate) sections: [Option<Box<[u16; 4096]>>; 16] }

impl Default for Chunk { fn default() -> Self { Self { sections: Default::default() } } }

impl Chunk {
    /// Altura (múltiplo de 16) acima da qual tudo é ar.
    pub fn top(&self) -> i32 { self.sections.iter().rposition(|s| s.is_some()).map_or(0, |i| (i as i32 + 1) * 16) }
    pub fn get(&self, p: BlockPos) -> u16 {
        let (x, y, z) = p.local();
        if y >= H { return 0 }
        self.sections[y >> 4].as_ref().map_or(0, |s| s[(y & 15) << 8 | z << 4 | x])
    }
    /// Linha de 16 blocos em x (`None` = só ar): cópia em bloco para o mesher.
    pub fn row(&self, y: usize, z: usize) -> Option<&[u16]> {
        let i = (y & 15) << 8 | z << 4;
        self.sections.get(y >> 4)?.as_ref().map(|s| &s[i..i + 16])
    }
    pub fn set(&mut self, p: BlockPos, id: u16) {
        let (x, y, z) = p.local();
        if y >= H { return }
        let s = self.sections[y >> 4].get_or_insert_with(|| Box::new([0; 4096]));
        s[(y & 15) << 8 | z << 4 | x] = id;
    }
}

#[cfg(test)] mod t { use super::*;
    #[test] fn set_get() { let mut c = Chunk::default(); let p = BlockPos::new(-1, 70, 17); c.set(p, 1); assert_eq!(c.get(p), 1); assert_eq!(c.get(BlockPos::new(0,0,0)), 0); } }
