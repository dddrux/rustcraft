//! Formato rápido de região (`region/r.X.Z.rcr`): ids diretos em RLE, sem NBT nem zlib.
//! Arquivo: "RCR1", 1024 tamanhos (u32 LE) e os chunks em sequência. Chunk: máscara de seções (u16) e pares (repetições, id).
use crate::chunk::Chunk;
use std::{io, path::Path};

fn bad() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "região rápida inválida") }

pub(crate) fn encode(c: &Chunk) -> Vec<u8> {
    let mask = (0..16).filter(|&y| c.sections[y].as_ref().is_some_and(|s| s.iter().any(|&b| b != 0))).fold(0u16, |m, y| m | 1 << y);
    let mut o = mask.to_le_bytes().to_vec();
    for y in (0..16).filter(|y| mask >> y & 1 == 1) {
        let s = c.sections[y].as_ref().unwrap();
        let mut i = 0;
        while i < 4096 {
            let n = s[i..].iter().take_while(|&&b| b == s[i]).count();
            o.extend((n as u16).to_le_bytes()); o.extend(s[i].to_le_bytes());
            i += n;
        }
    }
    o
}
pub(crate) fn decode(d: &[u8]) -> io::Result<Chunk> {
    let mut words = d.chunks_exact(2).map(|w| u16::from_le_bytes([w[0], w[1]]));
    let mask = words.next().ok_or_else(bad)?;
    let mut c = Chunk::default();
    for y in (0..16).filter(|y| mask >> y & 1 == 1) {
        let mut s = Box::new([0u16; 4096]);
        let mut i = 0;
        while i < 4096 {
            let (n, id) = (words.next().ok_or_else(bad)? as usize, words.next().ok_or_else(bad)?);
            if n == 0 || i + n > 4096 { return Err(bad()) }
            s[i..i + n].fill(id);
            i += n;
        }
        c.sections[y] = Some(s);
    }
    Ok(c)
}
/// 1024 vagas. Arquivo inconsistente é erro, para nunca regravar por cima e perder chunks.
pub(crate) fn read(path: &Path) -> io::Result<Vec<Option<Vec<u8>>>> {
    let mut slots = vec![None; 1024];
    let f = match std::fs::read(path) { Ok(f) => f, Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(slots), Err(e) => return Err(e) };
    if f.len() < 4100 || &f[..4] != b"RCR1" { return Err(bad()) }
    let mut at = 4100;
    for (i, slot) in slots.iter_mut().enumerate() {
        let n = u32::from_le_bytes(f[4 + i * 4..8 + i * 4].try_into().unwrap()) as usize;
        if n == 0 { continue }
        *slot = Some(f.get(at..at + n).ok_or_else(bad)?.to_vec());
        at += n;
    }
    Ok(slots)
}
pub(crate) fn write(path: &Path, slots: &[Option<Vec<u8>>]) -> io::Result<()> {
    let mut o = b"RCR1".to_vec();
    for s in slots { o.extend((s.as_ref().map_or(0, Vec::len) as u32).to_le_bytes()) }
    for s in slots.iter().flatten() { o.extend(s) }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, o)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod testes {
    #[test] fn ida_e_volta() {
        let mut c = crate::chunk::Chunk::default();
        for i in 0..4096 { c.set(rc_core::BlockPos::new(i & 15, 64 + (i >> 8), i >> 4 & 15), (i % 7) as u16 * 100) }
        let d = super::decode(&super::encode(&c)).unwrap();
        assert!(d.sections == c.sections);
    }
}
