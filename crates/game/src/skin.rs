//! Skin no formato do Minecraft (PNG 64×64, ou 64×32 antigo). `skin.png` na pasta do jogo troca a padrão.
use std::sync::RwLock;

const DEFAULT: &[u8] = include_bytes!("../../../assets/skins/padrao.png");
/// Parte do corpo: canto da camada base e da 2ª camada no PNG, e o tamanho da caixa (largura, altura, fundo).
pub struct Part { pub(crate) uv: [usize; 2], pub(crate) over: [usize; 2], pub(crate) size: [usize; 3] }
pub const HEAD: Part = Part { uv: [0, 0], over: [32, 0], size: [8, 8, 8] };
pub const TORSO: Part = Part { uv: [16, 16], over: [16, 32], size: [8, 12, 4] };
pub const ARM_R: Part = Part { uv: [40, 16], over: [40, 32], size: [4, 12, 4] };
pub const ARM_L: Part = Part { uv: [32, 48], over: [48, 48], size: [4, 12, 4] };
pub const LEG_R: Part = Part { uv: [0, 16], over: [0, 32], size: [4, 12, 4] };
pub const LEG_L: Part = Part { uv: [16, 48], over: [0, 48], size: [4, 12, 4] };

pub struct Skin(Vec<u32>);

thread_local!(static OTHER: std::cell::Cell<Option<&'static Skin>> = const { std::cell::Cell::new(None) });

/// Monta o corpo de outra pessoa: dentro de `f`, `current()` devolve a skin dela.
pub fn with<T>(s: &'static Skin, f: impl FnOnce() -> T) -> T {
    let old = OTHER.replace(Some(s));
    let r = f();
    OTHER.set(old);
    r
}

impl Skin {
    /// 64×64 pixels 0xRRGGBBAA.
    pub fn from_pixels(px: Vec<u32>) -> Skin { assert_eq!(px.len(), 64 * 64); Skin(px) }

    /// Cor do ponto `p` na face `i` (0 -x, 1 +x, 2 topo, 3 base, 4 frente, 5 costas).
    /// `p`: x e z a partir do centro da caixa, y a partir do topo dela. 0 = transparente (só na 2ª camada).
    pub fn color(&self, part: &Part, over: bool, i: usize, p: [f32; 3]) -> u32 {
        let [mut w, h, d] = part.size;
        // modelo fino: o PNG tem braços de 3 px; as colunas esticam na caixa de 4 px sem pegar o vazio
        let mut p = p;
        if w == 4 && (part.uv == ARM_R.uv || part.uv == ARM_L.uv) && self.slim() { w = 3; p[0] *= 0.75 }
        let at = |v: f32, n: usize| (v.max(0.0) as usize).min(n - 1);
        let (x, y, z) = (p[0] + w as f32 / 2.0, p[1], p[2] + d as f32 / 2.0);
        let (u, v) = match i {
            0 => (at(d as f32 - z, d), d + at(y, h)),
            1 => (d + w + at(z, d), d + at(y, h)),
            2 => (d + at(x, w), at(d as f32 - z, d)),
            3 => (d + w + at(x, w), at(d as f32 - z, d)),
            4 => (d + at(x, w), d + at(y, h)),
            _ => (2 * d + w + at(w as f32 - x, w), d + at(y, h)),
        };
        let o = if over { part.over } else { part.uv };
        let c = self.0[(o[1] + v) * 64 + o[0] + u];
        if over { if c & 0xFF < 128 { 0 } else { c | 0xFF } } else { c | 0xFF }
    }

    /// Skin no modelo fino: a 4ª coluna do braço direito é transparente.
    pub(crate) fn slim(&self) -> bool { (20..32).all(|y| self.pixel(54, y) & 0xFF == 0 && self.pixel(55, y) & 0xFF == 0) }

    pub fn from_png(data: &[u8]) -> Option<Skin> {
        let (w, h, px) = decode(data, 64)?;
        if w != 64 || (h != 64 && h != 32) { return None }
        let mut s = px;
        if h == 32 {
            // formato antigo: chapéu todo opaco é fundo, e o lado esquerdo espelha o direito
            if (0..16).all(|y| (32..64).all(|x| s[y * 64 + x] & 0xFF >= 128)) { for y in 0..16 { s[y * 64 + 32..y * 64 + 64].fill(0) } }
            s.resize(64 * 64, 0);
            for (from, to) in [(LEG_R, LEG_L), (ARM_R, ARM_L)] {
                // faces: (x na origem, x no destino, y, largura, altura); as laterais trocam de lugar
                for (a, b, y, fw, fh) in [(4, 4, 0, 4, 4), (8, 8, 0, 4, 4), (0, 8, 4, 4, 12), (4, 4, 4, 4, 12), (8, 0, 4, 4, 12), (12, 12, 4, 4, 12)] {
                    for r in 0..fh { for c in 0..fw { s[(to.uv[1] + y + r) * 64 + to.uv[0] + b + c] = s[(from.uv[1] + y + r) * 64 + from.uv[0] + a + fw - 1 - c] } }
                }
            }
        }
        Some(Skin(s))
    }
}

static CURRENT: RwLock<Option<&'static Skin>> = RwLock::new(None);

impl Skin { pub(crate) fn pixel(&self, x: usize, y: usize) -> u32 { self.0.get(y * 64 + x).copied().unwrap_or(0) } }
pub(crate) fn default_skin() -> Skin { Skin::from_png(DEFAULT).expect("skin padrão inválida") }
/// Volta à skin padrão.
pub(crate) fn reset() -> std::io::Result<()> {
    if std::path::Path::new("skin.png").exists() { std::fs::rename("skin.png", "skin.anterior.png")? }
    *CURRENT.write().unwrap() = None;
    Ok(())
}

/// A skin em uso.
pub fn current() -> &'static Skin {
    if let Some(s) = OTHER.get() { return s }
    if let Some(s) = *CURRENT.read().unwrap() { return s }
    let s = std::fs::read("skin.png").ok().and_then(|d| Skin::from_png(&d))
        .unwrap_or_else(|| Skin::from_png(DEFAULT).expect("skin padrão inválida"));
    *CURRENT.write().unwrap().get_or_insert(Box::leak(Box::new(s)))
}

/// Passa a usar o PNG e grava em `skin.png`; a que estava lá vai para `skin.anterior.png`.
pub fn wear(png: &[u8]) -> std::io::Result<()> {
    let s = Skin::from_png(png).ok_or_else(|| std::io::Error::other("skin inválida"))?;
    if std::path::Path::new("skin.png").exists() { std::fs::rename("skin.png", "skin.anterior.png")? }
    std::fs::write("skin.png", png)?;
    *CURRENT.write().unwrap() = Some(Box::leak(Box::new(s)));   // poucos KB por troca
    Ok(())
}

/// PNG sem entrelaçamento: RGB/RGBA/cinza de 8 bits ou paleta de 1 a 8 bits. Devolve pixels 0xRRGGBBAA.
pub(crate) fn decode(d: &[u8], max: usize) -> Option<(usize, usize, Vec<u32>)> {
    if !d.starts_with(b"\x89PNG\r\n\x1a\n") { return None }
    let be = |b: &[u8]| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let (mut p, mut head, mut pal, mut trns, mut idat) = (8, None, &d[..0], &d[..0], Vec::new());
    while p + 8 <= d.len() {
        let n = be(&d[p..]);
        let body = d.get(p + 8..p.checked_add(8)?.checked_add(n)?)?;
        match &d[p + 4..p + 8] {
            b"IHDR" if n == 13 => head = Some((be(body), be(&body[4..]), body[8] as usize, body[9], body[12])),
            b"PLTE" => pal = body,
            b"tRNS" => trns = body,
            b"IDAT" => idat.extend_from_slice(body),
            _ => {}
        }
        p += n + 12;
    }
    let (w, h, bits, kind, lace) = head?;
    let ch = match kind { 0 | 3 => 1, 2 => 3, 4 => 2, 6 => 4, _ => return None };
    if lace != 0 || w == 0 || h == 0 || w > max || h > max || !(bits == 8 || kind == 3 && matches!(bits, 1 | 2 | 4)) { return None }
    let (row, step) = ((w * ch * bits + 7) / 8, ch);
    let mut raw = rc_world::flate::zlib_decompress(&idat, (row + 1) * h).ok()?;
    if raw.len() < (row + 1) * h { return None }
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let s = y * (row + 1);
        let filter = raw[s];
        for x in 0..row {
            let i = s + 1 + x;
            let a = if x >= step { raw[i - step] as i32 } else { 0 };
            let b = if y > 0 { raw[i - row - 1] as i32 } else { 0 };
            let c = if y > 0 && x >= step { raw[i - row - 1 - step] as i32 } else { 0 };
            let pred = match filter {
                0 => 0, 1 => a, 2 => b, 3 => (a + b) / 2,
                4 => { let q = a + b - c; let (pa, pb, pc) = ((q - a).abs(), (q - b).abs(), (q - c).abs()); if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c } }
                _ => return None,
            };
            raw[i] = raw[i].wrapping_add(pred as u8);
        }
        let line = &raw[s + 1..s + 1 + row];
        for x in 0..w {
            let q = &line[if bits == 8 { x * ch } else { x * bits / 8 }..];
            let rgba = match kind {
                0 => [q[0], q[0], q[0], 255],
                2 => [q[0], q[1], q[2], 255],
                4 => [q[0], q[0], q[0], q[1]],
                6 => [q[0], q[1], q[2], q[3]],
                _ => {
                    let k = if bits == 8 { q[0] as usize } else { (q[0] >> (8 - bits - x * bits % 8)) as usize & ((1 << bits) - 1) };
                    let c = pal.get(k * 3..k * 3 + 3)?;
                    [c[0], c[1], c[2], trns.get(k).copied().unwrap_or(255)]
                }
            };
            out.push(u32::from_be_bytes(rgba));
        }
    }
    Some((w, h, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn braco_fino_nao_pega_o_vazio() {
        let mut px = vec![0x336699FFu32; 64 * 64];
        for y in 16..32 { for x in 54..56 { px[y * 64 + x] = 0 } }
        let s = super::Skin::from_pixels(px);
        for i in 0..6 { for x in [-1.9f32, 1.9] { for y in [0.5f32, 11.5] { assert_eq!(s.color(&super::ARM_R, false, i, [x, y, 0.0]) >> 8, 0x336699) } } }
    }
    #[test]
    fn skin_padrao_antiga_e_invalida() {
        let s = Skin::from_png(DEFAULT).unwrap();
        assert_ne!(s.color(&HEAD, false, 4, [0.0, 4.0, -4.0]), 0);
        assert_eq!(s.color(&HEAD, true, 3, [0.0, 8.0, 0.0]), 0, "2ª camada transparente");
        assert!(Skin::from_png(b"nada").is_none() && Skin::from_png(&DEFAULT[..60]).is_none());
        // 64×32 antiga: PNG RGBA montado aqui, com um pixel marcado na perna direita
        let mut raw = vec![0u8; 32 * 257];
        raw[20 * 257 + 1 + 4 * 4..][..4].copy_from_slice(&[10, 20, 30, 255]);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        for (tag, body) in [(b"IHDR", [&64u32.to_be_bytes()[..], &32u32.to_be_bytes(), &[8, 6, 0, 0, 0]].concat()), (b"IDAT", rc_world::flate::zlib_compress(&raw))] {
            png.extend((body.len() as u32).to_be_bytes()); png.extend(tag); png.extend(body); png.extend([0; 4]);
        }
        let old = Skin::from_png(&png).unwrap();
        assert_eq!(old.0[20 * 64 + 4], 0x0A141EFF);
        assert_eq!(old.0[52 * 64 + 23], 0x0A141EFF, "perna esquerda é o espelho da direita");
    }
}

/// Skin do Eco: a padrão do jogador com os olhos todos brancos (2x2 cada, sem pupila).
pub(crate) fn eco() -> &'static Skin {
    static S: std::sync::OnceLock<Skin> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let mut s = Skin::from_png(DEFAULT).expect("skin padrão inválida");
        for x in [1, 2, 5, 6] {
            for y in [12, 13] {
                s.0[y * 64 + 8 + x] = 0xFFFF_FFFF; // olho inteiro branco (2x2)
                s.0[y * 64 + 40 + x] = 0; // 2ª camada não cobre os olhos
            }
        }
        s
    })
}
