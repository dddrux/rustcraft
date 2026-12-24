//! Gerador de skins (homem e mulher): a mesma semente dá sempre a mesma skin.

struct Rng(u32);
impl Rng {
    fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as usize % n }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[self.n(v.len())] }
}

/// Tom `k` de uma cor (0 = base): sombra puxa para o roxo, luz para o amarelo.
fn tone(c: u32, k: i32) -> u32 {
    let f = if k < 0 { [0.86, 0.83, 0.9] } else { [1.12, 1.10, 1.05] };
    let ch = |i: usize| ((c >> (16 - 8 * i) & 255) as f32 * f32::powi(f[i], k.abs()) + if k > 0 { 4.0 * k as f32 } else { 0.0 }).min(255.0) as u32;
    ch(0) << 24 | ch(1) << 16 | ch(2) << 8 | 255
}

const SKINS: [u32; 6] = [0xF6CCAC, 0xEDBB94, 0xD9A074, 0xB97F56, 0x8F5B3C, 0x6A4030];
const HAIRS: [u32; 8] = [0x2A1F22, 0x4A2E22, 0x6E4428, 0x9A3D22, 0xC07030, 0xD9B46A, 0xEAD9A8, 0x8A8A92];
const EYES: [u32; 5] = [0x3F9A6A, 0x3D6FC0, 0x7A4A24, 0x8A7A30, 0x5A6A78];
const TOPS: [u32; 8] = [0xE6D8C0, 0x9C2F3A, 0x2F6B52, 0x31508C, 0x6B4A8A, 0xD99A36, 0x3A3A44, 0xD88A96];
const PANTS: [u32; 5] = [0x2F3F68, 0x23232B, 0x8A7454, 0x4A5240, 0x6A7CA0];
const SHOES: [u32; 4] = [0x5A3422, 0x26222A, 0xD8D4CC, 0x8A2F30];

/// Face de uma caixa vista de fora: f frente, b costas, r/l lados, t topo, u base.
type Px<'a> = &'a mut dyn FnMut(u8, usize, usize) -> u32;

fn boxed(s: &mut [u32], u: usize, v: usize, [w, h, d]: [usize; 3], f: Px) {
    for (face, ox, oy, fw, fh) in [(b'r', 0, d, d, h), (b'f', d, d, w, h), (b'l', d + w, d, d, h), (b'b', 2 * d + w, d, w, h), (b't', d, 0, w, d), (b'u', d + w, 0, w, d)] {
        for y in 0..fh { for x in 0..fw { s[(v + oy + y) * 64 + u + ox + x] = f(face, x, y) } }
    }
}

/// Pixels 64×64 (0xRRGGBBAA; 0 = transparente na 2ª camada).
pub fn generate(female: bool, seed: u32) -> Vec<u32> {
    let mut r = Rng(seed.wrapping_mul(2654435761) | 1);
    for _ in 0..8 { r.n(2); }
    let (skin, hair, eye) = (r.pick(&SKINS), r.pick(&HAIRS), r.pick(&EYES));
    let top = r.pick(&TOPS);
    let (mut shirt, pants, shoe) = (r.pick(&TOPS), r.pick(&PANTS), r.pick(&SHOES));
    if shirt == top { shirt = 0xF2EEE6 }
    // cabelo: mulher 0 longo, 1 chanel, 2 rabo de cavalo; homem 0 curto, 1 topete, 2 bagunçado
    let style = r.n(3);
    let outfit = r.n(3);   // 0 suéter, 1 jaqueta aberta, 2 moletom
    let beard = !female && r.n(3) == 0;
    let (glasses, clip, fringe) = (r.n(6) == 0, female && r.n(2) == 0, r.n(3));
    let mut s = vec![0u32; 64 * 64];
    // mechas: tom por coluna em volta da cabeça, com brilho perto do topo
    let locks: [i32; 16] = std::array::from_fn(|_| r.pick(&[-1, -1, 0, 0, 1]));
    let around = |f: u8, x: usize| x + match f { b'r' => 0, b'l' => 4, b'b' => 8, _ => 12 };
    let strand = |f: u8, x: usize, y: usize| tone(hair, locks[(around(f, x) + y / 3) % 16] + (y == 1 || y == 2) as i32 - (y >= 6) as i32);
    let brow = tone(hair, -1);

    // cabeça
    boxed(&mut s, 0, 0, [8, 8, 8], &mut |f, x, y| match f {
        b'u' => tone(skin, -2),
        b't' => strand(f, x, y % 6),
        b'f' => {
            let side = x == 0 || x == 7;
            if y < 2 || (y == 2 && side) || (female && side) { return strand(f, x, y) }
            match y {
                3 if matches!(x, 1 | 2 | 5 | 6) => brow,
                4 | 5 if matches!(x, 1 | 6) => if y == 4 { 0xFBF8F6FF } else { 0xE4DCDCFF },
                4 | 5 if matches!(x, 2 | 5) => tone(eye, if y == 4 { -3 } else { 0 }),
                6 if female && matches!(x, 1 | 6) => tone(skin, 0) & 0xFFE0E0FF,
                6 if matches!(x, 3 | 4) => tone(skin, -1),
                7 if matches!(x, 3 | 4) => if female { [0xD0626AFF, 0xB94A58FF][(skin < 0xB00000) as usize] } else { tone(skin, -2) },
                5 | 6 if beard && side => tone(hair, -1),
                7 if beard => tone(hair, -1),
                6 if beard && matches!(x, 2 | 5) => tone(hair, 0),
                _ => tone(skin, -((y == 7) as i32)),
            }
        }
        _ => {
            // lados e nuca: homem deixa orelha e têmpora à mostra
            let front = if f == b'r' { x } else { 7 - x };   // 7 = encostado no rosto (lado direito), 0 no esquerdo
            let bare = !female && f != b'b' && (y >= 5 && (2..6).contains(&front) || y >= 6);
            if bare { tone(skin, if y == 5 && front == 3 { -2 } else { -1 }) } else if !female && y >= 4 && style != 2 { tone(hair, -2 + (x % 2) as i32) } else { strand(f, x, y) }
        }
    });
    // chapéu: volume do cabelo, franja, presilha e óculos
    boxed(&mut s, 32, 0, [8, 8, 8], &mut |f, x, y| match f {
        b'u' => 0,
        b't' => if female || style != 0 || (1..7).contains(&x) { strand(f, x, y % 6) } else { 0 },
        b'f' => {
            if glasses && y == 4 && matches!(x, 0 | 3 | 4 | 7) { return 0x8A7458FF }   // armação fina
            let lim = match (fringe, female) { (0, _) => [3, 3, 2, 2, 1, 1, 1, 2][x], (1, true) => [3; 8][x], (1, false) => [1, 1, 1, 0, 0, 0, 1, 1][x], _ => [2, 1, 1, 0, 0, 1, 1, 2][x] };
            let lock = female && (x == 0 || x == 7) && y < if style == 2 { 5 } else { 8 };
            if y < lim || lock { strand(f, x, y) } else { 0 }
        }
        _ => {
            if clip && f == b'r' && y == 2 && (5..7).contains(&x) { return 0xF2C14EFF }
            let front = if f == b'r' { x } else if f == b'l' { 7 - x } else { 0 };
            let on = if female { match style { 1 => y < 7 || x % 3 != 0, 2 => y < 3 || f == b'b' && y < 5 || front < 4 && y < 5, _ => true } }
                     else { match style { 0 => y < 2, 1 => y < 2 || f == b'b' && y < 4, _ => y < 3 + (around(f, x) * 7 % 3) } };
            if on { strand(f, x, y) } else { 0 }
        }
    });
    // tronco
    let tex = r.n(3);   // 0 liso, 1 listrado, 2 tricô
    let knit = |x: usize, y: usize| match tex { 1 if y % 3 == 1 => 1, 2 if x == 1 || x == 6 => if y % 2 == 0 { 1 } else { -1 }, _ => 0 };
    boxed(&mut s, 16, 16, [8, 12, 4], &mut |f, x, y| {
        if f == b't' { return tone(if (2..6).contains(&x) { skin } else { top }, -1) }
        if f == b'u' { return tone(pants, -1) }
        if y >= 11 { return if f == b'f' && (x == 3 || x == 4) { 0xE0B048FF } else { tone(shoe, -1) } }
        let side = matches!(f, b'r' | b'l') as i32;
        if f == b'f' {
            let neck = y == 0 && (2..6).contains(&x) || female && y == 1 && (3..5).contains(&x);
            if neck { return tone(skin, -((y == 0) as i32)) }
            if outfit == 1 && (2..6).contains(&x) { return tone(shirt, -((y > 7) as i32) - (x == 2 || x == 5) as i32) }
            if outfit == 2 && (1..5).contains(&y) && (x == 2 || x == 5) { return 0xEEEAE4FF }   // cordões
            if outfit == 2 && (7..10).contains(&y) && (1..7).contains(&x) { return tone(top, if y == 7 { -2 } else { -1 }) }   // bolso
            if female && y == 5 && matches!(x, 1 | 2 | 5 | 6) { return tone(top, 1) }
        }
        if y == 10 { return tone(top, -1 - (x % 2) as i32) }
        tone(top, knit(x, y) - side - (y >= 8) as i32 - (female && y == 6) as i32)
    });
    // 2ª camada do tronco: cabelo comprido, gola do moletom/lapelas
    boxed(&mut s, 16, 32, [8, 12, 4], &mut |f, x, y| {
        if female && style == 0 && f == b'b' && y < [6, 8, 9, 10, 10, 9, 8, 6][x.min(7)] { return tone(hair, locks[x] - (y > 6) as i32) }
        if female && style == 2 && f == b'b' && (2..6).contains(&x) && y < if x == 2 || x == 5 { 6 } else { 8 } { return if y == 1 { tone(shirt, 0) } else { tone(hair, locks[x + 4]) } }
        if female && style == 0 && f == b'f' && matches!(x, 0 | 1 | 6 | 7) && y < [4, 6, 0, 0, 0, 0, 5, 3][x.min(7)] { return tone(hair, locks[x + 8] - (y > 3) as i32) }
        if outfit == 1 && f == b'f' && (x == 2 || x == 5) && y < 7 { return tone(top, 1) }
        if outfit == 2 && f == b'b' && y < 4 && x >= y / 2 + 1 && x < 7 - y / 2 { return tone(top, if y == 3 { -2 } else { -1 }) }
        0
    });
    // braços e pernas
    let short = r.n(4) == 0;   // manga curta
    for (u, v, ou, ov, left) in [(40, 16, 40, 32, false), (32, 48, 48, 48, true)] {
        let watch = left && r.n(2) == 0;
        boxed(&mut s, u, v, [4, 12, 4], &mut |f, x, y| {
            if f == b't' { return tone(top, 0) }
            if f == b'u' || y >= 10 || short && y >= 4 { return tone(skin, -((f == b'u' || matches!(f, b'r' | b'l') || y == 11) as i32)) }
            if y == 9 || short && y == 3 { return tone(top, -1 - (x % 2) as i32) }
            tone(top, knit(1, y) - matches!(f, b'r' | b'l') as i32 - (y == 5) as i32)
        });
        boxed(&mut s, ou, ov, [4, 12, 4], &mut |f, _, y| if watch && y == 9 && !matches!(f, b't' | b'u') { 0x2C2C34FF } else { 0 });
    }
    let skirt = female && r.n(3) == 0;
    for (u, v, ou, ov) in [(0, 16, 0, 32), (16, 48, 0, 48)] {
        boxed(&mut s, u, v, [4, 12, 4], &mut |f, x, y| {
            if f == b'u' || y == 11 { return tone(shoe, -3) }
            if y >= 9 { return if f == b'f' && y == 9 && (x == 1 || x == 2) { tone(shoe, 2) } else { tone(shoe, -((y == 10) as i32)) } }
            let side = matches!(f, b'r' | b'l') as i32;
            if skirt && y >= 4 { return tone(skin, -side - (y == 4) as i32) }
            tone(pants, (f == b'f' && (x == 1 || x == 2) && (1..7).contains(&y)) as i32 - side - (y == 0) as i32 - (skirt && x % 2 == 1) as i32)
        });
        boxed(&mut s, ou, ov, [4, 12, 4], &mut |f, x, y| if !matches!(f, b't' | b'u') && y == 8 && !skirt && outfit != 0 { tone(shoe, (x % 2) as i32) } else if skirt && y < 4 && !matches!(f, b't' | b'u') { tone(pants, -((x % 2) as i32)) } else { 0 });
    }
    s
}

/// PNG RGBA 64×64.
pub fn to_png(px: &[u32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(64 * 257);
    for row in px.chunks(64) { raw.push(0); for c in row { raw.extend(c.to_be_bytes()) } }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let head = [&64u32.to_be_bytes()[..], &64u32.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
    for (tag, body) in [(b"IHDR", head), (b"IDAT", rc_world::flate::zlib_compress(&raw)), (b"IEND", vec![])] {
        out.extend((body.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(tag); out.extend(body);
        let crc = rc_world::flate::crc32(&out[start..]);
        out.extend(crc.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn gera_skins_validas_e_variadas() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..60 { for female in [false, true] {
            let px = super::generate(female, seed);
            assert!(crate::skin::Skin::from_png(&super::to_png(&px)).is_some());
            assert!((8..16).all(|y| px[y * 64 + 8..y * 64 + 16].iter().all(|c| c & 255 == 255)), "rosto opaco");
            assert_eq!(px, super::generate(female, seed));
            seen.insert(px);
        } }
        assert!(seen.len() > 110, "{}", seen.len());
    }
}
