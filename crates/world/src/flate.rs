//! zlib/gzip em Rust puro: inflate completo (stored/fixo/dinâmico) e deflate (LZ77 + Huffman fixo). Sem dependências.
use std::io::{self, Error, ErrorKind};

fn bad(m: &str) -> Error { Error::new(ErrorKind::InvalidData, m.to_string()) }

pub fn crc32(d: &[u8]) -> u32 {
    let mut t = [0u32; 256];
    for (i, e) in t.iter_mut().enumerate() { let mut c = i as u32; for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 } } *e = c }
    !d.iter().fold(!0u32, |c, &b| t[((c ^ b as u32) & 255) as usize] ^ (c >> 8))
}
pub fn adler32(d: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for ch in d.chunks(5552) { for &x in ch { a += x as u32; b += a } a %= 65521; b %= 65521 }
    b << 16 | a
}

// ---------- inflate (estilo puff) ----------
struct Rd<'a> { d: &'a [u8], p: usize, buf: u32, n: u32 }
impl Rd<'_> {
    fn bits(&mut self, k: u32) -> io::Result<u32> {
        while self.n < k { let b = *self.d.get(self.p).ok_or_else(|| bad("deflate truncado"))?; self.p += 1; self.buf |= (b as u32) << self.n; self.n += 8 }
        let v = self.buf & ((1u32 << k) - 1); self.buf >>= k; self.n -= k; Ok(v)
    }
}
struct Huff { cnt: [u16; 16], sym: Vec<u16> }
impl Huff {
    fn new(len: &[u8]) -> Huff {
        let mut cnt = [0u16; 16]; for &l in len { cnt[l as usize] += 1 }
        let mut off = [0u16; 16]; for i in 1..15 { off[i + 1] = off[i] + cnt[i] }
        let mut sym = vec![0u16; len.len()];
        for (s, &l) in len.iter().enumerate() { if l != 0 { sym[off[l as usize] as usize] = s as u16; off[l as usize] += 1 } }
        Huff { cnt, sym }
    }
    fn dec(&self, r: &mut Rd) -> io::Result<usize> {
        let (mut code, mut first, mut idx) = (0i32, 0i32, 0i32);
        for l in 1..16 {
            code |= r.bits(1)? as i32;
            let c = self.cnt[l] as i32;
            if code - c < first { return Ok(self.sym[(idx + (code - first)) as usize] as usize) }
            idx += c; first = (first + c) << 1; code <<= 1;
        }
        Err(bad("código Huffman inválido"))
    }
}
const LB: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
const LE: [u8; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
const DB: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
const DE: [u8; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];

/// Descomprime deflate cru. `max` limita a saída (proteção contra bomba de descompressão).
pub fn inflate(d: &[u8], max: usize) -> io::Result<Vec<u8>> {
    let mut r = Rd { d, p: 0, buf: 0, n: 0 };
    let mut o: Vec<u8> = Vec::new();
    loop {
        let last = r.bits(1)?;
        match r.bits(2)? {
            0 => {
                r.buf = 0; r.n = 0;
                let h = d.get(r.p..r.p + 4).ok_or_else(|| bad("truncado"))?;
                let n = u16::from_le_bytes([h[0], h[1]]) as usize; r.p += 4;
                o.extend_from_slice(d.get(r.p..r.p + n).ok_or_else(|| bad("truncado"))?); r.p += n;
            }
            t @ (1 | 2) => {
                let (lit, dist) = if t == 1 {
                    let mut l = [8u8; 288]; l[144..256].fill(9); l[256..280].fill(7);
                    (Huff::new(&l), Huff::new(&[5u8; 30]))
                } else {
                    let (nl, nd, nc) = (r.bits(5)? as usize + 257, r.bits(5)? as usize + 1, r.bits(4)? as usize + 4);
                    if nl > 286 || nd > 30 { return Err(bad("tabela inválida")) }
                    const ORD: [usize; 19] = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];
                    let mut cl = [0u8; 19]; for &i in &ORD[..nc] { cl[i] = r.bits(3)? as u8 }
                    let ch = Huff::new(&cl);
                    let mut len = vec![0u8; nl + nd]; let mut i = 0;
                    while i < nl + nd {
                        let s = ch.dec(&mut r)?;
                        if s < 16 { len[i] = s as u8; i += 1; continue }
                        let (v, rep) = match s {
                            16 => { if i == 0 { return Err(bad("repetição inválida")) } (len[i - 1], 3 + r.bits(2)?) }
                            17 => (0, 3 + r.bits(3)?), _ => (0, 11 + r.bits(7)?) };
                        if i + rep as usize > nl + nd { return Err(bad("tabela inválida")) }
                        for _ in 0..rep { len[i] = v; i += 1 }
                    }
                    (Huff::new(&len[..nl]), Huff::new(&len[nl..]))
                };
                loop {
                    let s = lit.dec(&mut r)?;
                    if s < 256 { o.push(s as u8) } else if s == 256 { break } else {
                        let s = s - 257; if s >= 29 { return Err(bad("símbolo inválido")) }
                        let n = LB[s] as usize + r.bits(LE[s] as u32)? as usize;
                        let ds = dist.dec(&mut r)?; if ds >= 30 { return Err(bad("distância inválida")) }
                        let dd = DB[ds] as usize + r.bits(DE[ds] as u32)? as usize;
                        if dd > o.len() { return Err(bad("distância fora da janela")) }
                        for _ in 0..n { o.push(o[o.len() - dd]) }
                    }
                    if o.len() > max { return Err(bad("dados grandes demais")) }
                }
            }
            _ => return Err(bad("bloco deflate inválido")),
        }
        if o.len() > max { return Err(bad("dados grandes demais")) }
        if last == 1 { return Ok(o) }
    }
}

// ---------- deflate (Huffman fixo + LZ77 com cadeia de hash) ----------
struct Wr { o: Vec<u8>, buf: u64, n: u32 }
impl Wr {
    fn put(&mut self, v: u32, k: u32) { self.buf |= (v as u64) << self.n; self.n += k; while self.n >= 8 { self.o.push(self.buf as u8); self.buf >>= 8; self.n -= 8 } }
    /// Códigos Huffman saem do bit mais significativo para o menos.
    fn code(&mut self, c: u32, k: u32) { self.put(c.reverse_bits() >> (32 - k), k) }
    fn lit(&mut self, s: u32) {
        match s { 0..=143 => self.code(0x30 + s, 8), 144..=255 => self.code(0x190 + s - 144, 9), 256..=279 => self.code(s - 256, 7), _ => self.code(0xC0 + s - 280, 8) }
    }
}
pub fn deflate(d: &[u8]) -> Vec<u8> {
    let mut w = Wr { o: Vec::with_capacity(d.len() / 4 + 16), buf: 0, n: 0 };
    w.put(1, 1); w.put(1, 2);
    const HS: usize = 1 << 15;
    let (mut head, mut prev) = (vec![u32::MAX; HS], vec![u32::MAX; d.len()]);
    let h3 = |i: usize| ((d[i] as usize) << 10 ^ (d[i + 1] as usize) << 5 ^ d[i + 2] as usize) & (HS - 1);
    let mut i = 0;
    while i < d.len() {
        let (mut bl, mut bd) = (0usize, 0usize);
        if i + 3 <= d.len() {
            let h = h3(i); let mut c = head[h]; let mut tries = 24;
            while c != u32::MAX && tries > 0 && i - c as usize <= 32768 {
                let c_ = c as usize; let mx = (d.len() - i).min(258);
                let mut l = 0; while l < mx && d[c_ + l] == d[i + l] { l += 1 }
                if l > bl { bl = l; bd = i - c_; if l == mx { break } }
                c = prev[c_]; tries -= 1;
            }
        }
        let step = if bl >= 3 {
            let s = LB.iter().rposition(|&b| b as usize <= bl).unwrap();
            w.lit(257 + s as u32); w.put((bl - LB[s] as usize) as u32, LE[s] as u32);
            let ds = DB.iter().rposition(|&b| b as usize <= bd).unwrap();
            w.code(ds as u32, 5); w.put((bd - DB[ds] as usize) as u32, DE[ds] as u32);
            bl
        } else { w.lit(d[i] as u32); 1 };
        for j in i..i + step { if j + 3 <= d.len() { let h = h3(j); prev[j] = head[h]; head[h] = j as u32 } }
        i += step;
    }
    w.lit(256);
    if w.n > 0 { w.o.push(w.buf as u8) }
    w.o
}

pub fn zlib_compress(d: &[u8]) -> Vec<u8> {
    let mut o = vec![0x78, 0x9C]; o.extend(deflate(d)); o.extend(adler32(d).to_be_bytes()); o
}
pub fn zlib_decompress(d: &[u8], max: usize) -> io::Result<Vec<u8>> {
    if d.len() < 6 || d[0] & 15 != 8 || (((d[0] as u32) << 8) | d[1] as u32) % 31 != 0 { return Err(bad("cabeçalho zlib inválido")) }
    inflate(&d[2..], max)
}
pub fn gzip_compress(d: &[u8]) -> Vec<u8> {
    let mut o = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255]; o.extend(deflate(d));
    o.extend(crc32(d).to_le_bytes()); o.extend((d.len() as u32).to_le_bytes()); o
}
pub fn gzip_decompress(d: &[u8], max: usize) -> io::Result<Vec<u8>> {
    if d.len() < 18 || d[0] != 0x1f || d[1] != 0x8b || d[2] != 8 { return Err(bad("cabeçalho gzip inválido")) }
    let f = d[3]; let mut p = 10;
    if f & 4 != 0 { p += 2 + u16::from_le_bytes([d[p], d[p + 1]]) as usize }
    for m in [8u8, 16] { if f & m != 0 { while *d.get(p).ok_or_else(|| bad("gzip truncado"))? != 0 { p += 1 } p += 1 } }
    if f & 2 != 0 { p += 2 }
    let o = inflate(d.get(p..).ok_or_else(|| bad("gzip truncado"))?, max)?;
    let t = &d[d.len() - 8..];
    if u32::from_le_bytes(t[..4].try_into().unwrap()) != crc32(&o) { return Err(bad("CRC do gzip não confere")) }
    Ok(o)
}

#[cfg(test)] mod t { use super::*;
    #[test] fn roundtrip() {
        let mut d = vec![]; for i in 0..50000u32 { d.push((i % 7 * 3 + i / 1000 % 5) as u8) } d.extend(b"abcabcabcabc hello hello hello");
        assert_eq!(zlib_decompress(&zlib_compress(&d), 1 << 20).unwrap(), d);
        assert_eq!(gzip_decompress(&gzip_compress(&d), 1 << 20).unwrap(), d);
        assert!(zlib_compress(&d).len() < d.len() / 4);
        assert_eq!(inflate(&deflate(&[]), 10).unwrap(), Vec::<u8>::new());
    }
    #[test] fn known() { // "hello" por zlib de verdade (bloco fixo) e crc32 conhecido
        assert_eq!(zlib_decompress(&[0x78,0x9c,0xcb,0x48,0xcd,0xc9,0xc9,0x07,0x00,0x06,0x2c,0x02,0x15], 10).unwrap(), b"hello");
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }
}
