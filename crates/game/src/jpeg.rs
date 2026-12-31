//! Decodificador JPEG baseline 4:2:0 (o que o `ffmpeg -f mjpeg` gera), sem libs. Qualquer dado ruim = `None`.
const ZIG: [usize; 64] = [0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63];

/// Huffman canônico: tabela direta de 16 bits -> (símbolo, tamanho).
struct Huff(Vec<(u8, u8)>);
impl Huff {
    fn new(counts: &[u8], symbols: &[u8]) -> Option<Self> {
        let mut t = vec![(0u8, 0u8); 1 << 16];
        let (mut code, mut k) = (0usize, 0);
        for len in 1..=16 {
            for _ in 0..counts[len - 1] {
                let span = 1usize << (16 - len);
                t.get_mut(code * span..(code + 1) * span)?.fill((*symbols.get(k)?, len as u8));
                code += 1; k += 1;
            }
            code <<= 1;
        }
        Some(Self(t))
    }
}
struct Bits<'a> { d: &'a [u8], at: usize, acc: u64, n: u32 }
impl Bits<'_> {
    fn fill(&mut self) {
        while self.n <= 48 {
            let mut b = *self.d.get(self.at).unwrap_or(&0);
            if b == 0xFF { if self.d.get(self.at + 1) == Some(&0) { self.at += 2 } else { b = 0 } } else { self.at += 1 }   // FF00 = FF; marcador = zeros
            self.acc = self.acc << 8 | b as u64; self.n += 8;
        }
    }
    fn take(&mut self, n: u32) -> i32 { if n == 0 { return 0 } self.fill(); self.n -= n; ((self.acc >> self.n) & ((1 << n) - 1)) as i32 }
    fn symbol(&mut self, h: &Huff) -> Option<u8> {
        self.fill();
        let (s, len) = h.0[((self.acc >> (self.n - 16)) & 0xFFFF) as usize];
        if len == 0 { return None }
        self.n -= len as u32;
        Some(s)
    }
    /// Valor com sinal de `n` bits (JPEG).
    fn value(&mut self, n: u8) -> Option<i32> {
        if n > 15 { return None }
        let v = self.take(n as u32);
        Some(if n > 0 && v < 1 << (n - 1) { v - (1 << n) + 1 } else { v })
    }
}
/// IDCT separável em ponto fixo (cos * 2^11).
fn idct(c: &[i32; 64], out: &mut [u8], stride: usize) {
    static COS: std::sync::OnceLock<[[i32; 8]; 8]> = std::sync::OnceLock::new();
    let cos = COS.get_or_init(|| std::array::from_fn(|x| std::array::from_fn(|u| {
        let k = if u == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 };
        (k * ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos() * 1024.0).round() as i32
    })));
    let mut tmp = [0i32; 64];
    for y in 0..8 {
        let row = &c[y * 8..y * 8 + 8];
        if row.iter().all(|&v| v == 0) { continue }
        for x in 0..8 { tmp[y * 8 + x] = (0..8).map(|u| cos[x][u] * row[u]).sum::<i32>() >> 8 }
    }
    for x in 0..8 {
        for y in 0..8 {
            let v: i32 = (0..8).map(|u| cos[y][u] * tmp[u * 8 + x]).sum();
            out[y * stride + x] = (((v + (1 << 13)) >> 14) + 128).clamp(0, 255) as u8;
        }
    }
}
/// Devolve (largura, altura, pixels RGBA na ordem de bytes R,G,B,A).
pub fn decode(d: &[u8]) -> Option<(usize, usize, Vec<u32>)> {
    let be = |i: usize| Some(u16::from_be_bytes([*d.get(i)?, *d.get(i + 1)?]) as usize);
    let mut q = [[0i32; 64]; 4];
    let mut huff: [Option<Huff>; 8] = Default::default();   // 0..4 = DC, 4..8 = AC
    let (mut w, mut h, mut qsel) = (0, 0, [0usize; 3]);
    if be(0)? != 0xFFD8 { return None }
    let mut at = 2;
    loop {
        let (marker, len) = (be(at)?, be(at + 2)?);
        let s = d.get(at + 4..at + 2 + len)?;
        at += 2 + len;
        match marker {
            0xFFDB => for t in s.chunks_exact(65) { if t[0] > 3 { return None } for i in 0..64 { q[t[0] as usize][ZIG[i]] = t[1 + i] as i32 } },
            0xFFC4 => {
                let mut p = 0;
                while p + 17 <= s.len() {
                    let (id, counts) = (s[p], &s[p + 1..p + 17]);
                    let n: usize = counts.iter().map(|&c| c as usize).sum();
                    if id & 0xEC != 0 { return None }
                    huff[(id >> 4) as usize * 4 + (id & 3) as usize] = Some(Huff::new(counts, s.get(p + 17..p + 17 + n)?)?);
                    p += 17 + n;
                }
            }
            0xFFC0 => {
                if s.len() < 15 || s[5] != 3 || s[7] != 0x22 || s[10] != 0x11 || s[13] != 0x11 { return None }
                (h, w) = (u16::from_be_bytes([s[1], s[2]]) as usize, u16::from_be_bytes([s[3], s[4]]) as usize);
                qsel = [s[8] as usize & 3, s[11] as usize & 3, s[14] as usize & 3];
            }
            0xFFDA => {
                if s.len() < 7 || s[0] != 3 || w == 0 || h == 0 || w > 1280 || h > 720 { return None }
                let tables: [(usize, usize); 3] = std::array::from_fn(|i| ((s[2 + i * 2] >> 4) as usize & 3, 4 + (s[2 + i * 2] & 3) as usize));
                let (mw, mh) = (w.div_ceil(16), h.div_ceil(16));
                let mut plane = [vec![0u8; mw * mh * 256], vec![0u8; mw * mh * 64], vec![0u8; mw * mh * 64]];
                let mut bits = Bits { d, at, acc: 0, n: 0 };
                let mut dc = [0i32; 3];
                for my in 0..mh {
                    for mx in 0..mw {
                        for (comp, bx, by) in [(0, 0, 0), (0, 1, 0), (0, 0, 1), (0, 1, 1), (1, 0, 0), (2, 0, 0)] {
                            let (hd, ha) = (huff[tables[comp].0].as_ref()?, huff[tables[comp].1].as_ref()?);
                            let qt = &q[qsel[comp]];
                            let mut c = [0i32; 64];
                            let n = bits.symbol(hd)?;
                            dc[comp] = (dc[comp] + bits.value(n)?).clamp(-4096, 4095);
                            c[0] = (dc[comp] * qt[0]).clamp(-4096, 4096);   // limite: dado ruim não estoura a IDCT
                            let (mut k, mut flat) = (1, true);
                            while k < 64 {
                                let rs = bits.symbol(ha)?;
                                if rs == 0 { break }
                                k += (rs >> 4) as usize;
                                let v = bits.value(rs & 15)?;
                                if v != 0 { let z = *ZIG.get(k)?; c[z] = (v * qt[z]).clamp(-4096, 4096); flat = false }
                                k += 1;
                            }
                            let stride = if comp == 0 { mw * 16 } else { mw * 8 };
                            let (x, y) = if comp == 0 { (mx * 16 + bx * 8, my * 16 + by * 8) } else { (mx * 8, my * 8) };
                            let out = &mut plane[comp][y * stride + x..];
                            if flat {
                                let v = ((c[0] + 4) / 8 + 128).clamp(0, 255) as u8;
                                for r in 0..8 { out[r * stride..r * stride + 8].fill(v) }
                            } else { idct(&c, out, stride) }
                        }
                    }
                }
                let mut px = Vec::with_capacity(w * h);
                for y in 0..h {
                    let (ly, cy) = (&plane[0][y * mw * 16..], y / 2 * mw * 8);
                    px.extend((0..w).map(|x| {
                        let (l, u, v) = (ly[x] as i32, plane[1][cy + x / 2] as i32 - 128, plane[2][cy + x / 2] as i32 - 128);
                        let c = |v: i32| v.clamp(0, 255) as u32;
                        let (r, g, b) = (c(l + (359 * v >> 8)), c(l - ((88 * u + 183 * v) >> 8)), c(l + (454 * u >> 8)));
                        0xFF00_0000 | b << 16 | g << 8 | r
                    }));
                }
                return Some((w, h, px));
            }
            0xFFD9 => return None,
            _ => {}
        }
    }
}
