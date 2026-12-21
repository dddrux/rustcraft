//! Save dos chunks editados (formato próprio, não é Anvil): `RCW1`, seed, jogador, chunks com seções em RLE.
use crate::{Chunk, World};
use rc_core::ChunkPos;
use std::{io, path::Path};

/// Posição do jogador gravada junto do mundo.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SavedPlayer { pub pos: [f32; 3], pub yaw: f32, pub pitch: f32, pub flying: bool }

fn bad(m: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, m) }
fn take<'a>(b: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    if b.len() < n { return Err(bad("arquivo truncado")) }
    let (a, r) = b.split_at(n); *b = r; Ok(a)
}
fn u16_(b: &mut &[u8]) -> io::Result<u16> { Ok(u16::from_le_bytes(take(b, 2)?.try_into().unwrap())) }
fn u32_(b: &mut &[u8]) -> io::Result<u32> { Ok(u32::from_le_bytes(take(b, 4)?.try_into().unwrap())) }
fn f32_(b: &mut &[u8]) -> io::Result<f32> { let v = f32::from_bits(u32_(b)?); if v.is_finite() { Ok(v) } else { Err(bad("número inválido")) } }

impl World {
    /// Grava os chunks editados em `path` (via arquivo temporário + rename: queda no meio não corrompe).
    pub fn save(&mut self, path: &Path, seed: u32, p: &SavedPlayer) -> io::Result<()> {
        let mut o = b"RCW1".to_vec();
        o.extend(seed.to_le_bytes());
        for v in [p.pos[0], p.pos[1], p.pos[2], p.yaw, p.pitch] { o.extend(v.to_le_bytes()) }
        o.push(p.flying as u8);
        let list: Vec<(ChunkPos, &Chunk)> = self.edited_chunks().collect();
        o.extend((list.len() as u32).to_le_bytes());
        for (k, c) in list { o.extend(k.x.to_le_bytes()); o.extend(k.z.to_le_bytes()); c.encode(&mut o) }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, o)?;
        std::fs::rename(&tmp, path)?;
        self.unsaved = false;
        Ok(())
    }
    /// Carrega um save por cima do mundo. Em erro (corrompido, outra seed) o mundo não muda.
    pub fn load(&mut self, path: &Path, seed: u32) -> io::Result<SavedPlayer> {
        let data = std::fs::read(path)?;
        let b = &mut &data[..];
        if take(b, 4)? != b"RCW1" { return Err(bad("formato desconhecido")) }
        if u32_(b)? != seed { return Err(bad("save de outra seed")) }
        let p = SavedPlayer { pos: [f32_(b)?, f32_(b)?, f32_(b)?], yaw: f32_(b)?, pitch: f32_(b)?, flying: take(b, 1)?[0] != 0 };
        let mut chunks = vec![];
        for _ in 0..u32_(b)? {
            let k = ChunkPos { x: u32_(b)? as i32, z: u32_(b)? as i32 };
            chunks.push((k, Chunk::decode(b).ok_or_else(|| bad("chunk inválido"))?));
        }
        for (k, c) in chunks { self.restore_chunk(k, c) }
        Ok(p)
    }
}

impl Chunk {
    /// Máscara de seções + pares (quantidade, id) por seção.
    fn encode(&self, o: &mut Vec<u8>) {
        let mask = self.sections.iter().enumerate().fold(0u16, |m, (i, s)| m | (s.is_some() as u16) << i);
        o.extend(mask.to_le_bytes());
        for s in self.sections.iter().flatten() {
            let mut i = 0;
            while i < s.len() {
                let n = s[i..].iter().take_while(|&&v| v == s[i]).count();
                o.extend((n as u16).to_le_bytes()); o.extend(s[i].to_le_bytes()); i += n;
            }
        }
    }
    fn decode(b: &mut &[u8]) -> Option<Chunk> {
        let mask = u16_(b).ok()?;
        let mut c = Chunk::default();
        for (y, slot) in c.sections.iter_mut().enumerate() {
            if mask & (1 << y) == 0 { continue }
            let (mut s, mut i) = (Box::new([0u16; 4096]), 0);
            while i < 4096 {
                let (n, id) = (u16_(b).ok()? as usize, u16_(b).ok()?);
                if n == 0 || i + n > 4096 { return None }
                s[i..i + n].fill(id); i += n;
            }
            *slot = Some(s);
        }
        Some(c)
    }
}
