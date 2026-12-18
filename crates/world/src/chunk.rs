use rc_core::BlockPos;

const H: usize = 256;
/// Chunk com 16 seções 16³ alocadas sob demanda: céu vazio custa 0 bytes.
pub struct Chunk { sections: [Option<Box<[u16; 4096]>>; 16] }

impl Default for Chunk { fn default() -> Self { Self { sections: Default::default() } } }

impl Chunk {
    pub fn get(&self, p: BlockPos) -> u16 {
        let (x, y, z) = p.local();
        if y >= H { return 0 }
        self.sections[y >> 4].as_ref().map_or(0, |s| s[(y & 15) << 8 | z << 4 | x])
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
