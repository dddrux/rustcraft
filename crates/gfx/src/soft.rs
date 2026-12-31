use super::*;
use crate::pool::Pool;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};

/// Cor do céu (fundo) enquanto não há skybox. Formato do framebuffer: 0xAARRGGBB.
const SKY: u32 = 0xFF78_A7FF;
const NEAR: f32 = 0.05;
/// Profundidade em ponto fixo (z 0..1 -> 0..2^30): o laço por pixel fica 100% inteiro (o Ferrix roda i586, sem SSE: float = x87 lento).
const ZS: f32 = 1073741824.0;
const ZMAX: i32 = 1 << 30;
const CULL_SIGN: f32 = 1.0;   // sinal da área (tela, y p/ baixo) das faces de TRÁS

/// Backend por software (z-buffer + triângulos gouraud), multithread: transformação por lote e rasterização por faixas de linhas.
pub struct Soft { video: (usize, usize, Vec<u32>), pub w: u32, pub h: u32, pub color: Vec<u32>, pub depth: Vec<i32>, pool: Pool, slots: Vec<Mutex<Vec<T>>>, bins: Vec<Vec<(u32, u32)>>, bbox: std::collections::HashMap<u64, [f32; 6]> }

/// Vértice já em tela: x, y (pixels), z (0..1), cor RGBA 0..255 — ou, se texturizado, (u/w, v/w, 1/w, 0) com u, v em texels.
type SV = (f32, f32, f32, [f32; 4]);
/// Vértice em clip space (x, y, z, w) + cor.
type CV = ([f32; 4], [f32; 4]);
/// Triângulo pronto para rasterizar.
#[derive(Clone, Copy)]
struct T { v: [SV; 3], blend: bool, ztest: bool, tile: u16, ghost: bool }

/// float -> inteiro por arredondamento com a soma mágica (|x| < 4M): sem `fldcw`/saturação do `as i32` em x87 (i586). `fl`/`ce` = piso/teto (tolerância 1e-5).
#[inline(always)] fn fi(x: f32) -> i32 { ((x + 12582912.0).to_bits() as i32).wrapping_sub(0x4B40_0000) }
#[inline(always)] fn fl(x: f32) -> i32 { fi(x - 0.49999) }
#[inline(always)] fn ce(x: f32) -> i32 { fi(x + 0.49999) }
#[inline(always)] fn zfix(z: f32) -> i32 { { let v = z.clamp(0.0, 0.999) * ZS; v as i32 } }
fn rgba(c: u32) -> [f32; 4] { [(c >> 24) as f32, ((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32] }

/// Threads usadas: núcleos-1 (deixa um para o servidor gráfico/SO), máx. 16. Options → CPU Threads força.
fn threads() -> usize {
    let t = rc_core::settings::get().threads as usize;
    if t > 0 { t.min(16) } else { std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)).clamp(1, 16) }
}

fn clip(m: &[[f32; 4]; 4], v: &Vertex, day: f32) -> CV {
    let p = [v.pos[0], v.pos[1], v.pos[2], 1.0];
    let attr = if v.tile != 0 { [v.uv[0] as f32 / 16.0, v.uv[1] as f32 / 16.0, { let (r, g) = ((v.rgba >> 24) as f32, ((v.rgba >> 16) & 255) as f32); if r != g { (r * day).max(g) } else { r * day } }, 0.0] } else { let c = rgba(v.rgba); [c[0] * day, c[1] * day, c[2] * day, c[3]] };
    (std::array::from_fn(|r| m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + m[r][3]), attr)
}

/// Descarta fora do frustum, recorta no plano near (w > NEAR), descarta faces de trás e empilha o leque em `out`.
fn world_tri(t: [CV; 3], blend: bool, tile: u16, (sw, sh): (f32, f32), out: &mut Vec<T>) {
    for ax in 0..2 { if t.iter().all(|c| c.0[ax] > c.0[3]) || t.iter().all(|c| c.0[ax] < -c.0[3]) { return } }
    let mut o = [t[0]; 4]; let mut n = 0;
    if t.iter().all(|c| c.0[3] > NEAR) { o[..3].copy_from_slice(&t); n = 3 } else {   // caminho rápido: nada a recortar
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            let (da, db) = (a.0[3] - NEAR, b.0[3] - NEAR);
            if da >= 0.0 { o[n] = a; n += 1 }
            if (da >= 0.0) != (db >= 0.0) {
                let k = da / (da - db);
                o[n] = (std::array::from_fn(|j| a.0[j] + (b.0[j] - a.0[j]) * k), std::array::from_fn(|j| a.1[j] + (b.1[j] - a.1[j]) * k)); n += 1;
            }
        }
    }
    let scr = |c: &CV| -> SV { let w = c.0[3]; let iw = 1.0 / w; ((c.0[0] * iw * 0.5 + 0.5) * sw, (1.0 - (c.0[1] * iw * 0.5 + 0.5)) * sh, c.0[2] * iw, if tile != 0 { [c.1[0] * iw, c.1[1] * iw, iw, c.1[2] * iw] } else { c.1 }) };
    for i in 2..n {
        let v = [scr(&o[0]), scr(&o[i - 1]), scr(&o[i])];
        let area = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[1].1 - v[0].1) * (v[2].0 - v[0].0);
        if !blend && area * CULL_SIGN > 0.0 { continue }
        out.push(T { v, blend, ztest: true, tile, ghost: false })
    }
}

/// Caixa da malha (mín xyz, máx xyz), calculada 1x por malha estática.
fn bounds(b: &Batch) -> [f32; 6] {
    let mut r = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for v in &b.vertices { for k in 0..3 { r[k] = r[k].min(v.pos[k]); r[k + 3] = r[k + 3].max(v.pos[k]) } }
    if b.vertices.is_empty() { r = [0.0; 6] }
    r
}
/// true = os 8 cantos da caixa estão fora do mesmo plano do frustum (ou atrás do near): nenhum triângulo da malha aparece, então nem transforma os vértices.
fn culled(m: &[[f32; 4]; 4], b: &[f32; 6]) -> bool {
    let mut out = [true; 5];
    for k in 0..8 {
        let p = [b[(k & 1) * 3], b[1 + ((k >> 1) & 1) * 3], b[2 + ((k >> 2) & 1) * 3]];
        let c: [f32; 4] = std::array::from_fn(|r| m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + m[r][3]);
        out[0] &= c[0] > c[3]; out[1] &= c[0] < -c[3]; out[2] &= c[1] > c[3]; out[3] &= c[1] < -c[3]; out[4] &= c[3] < NEAR;
    }
    out.iter().any(|&o| o)
}

/// O soft não amostra textura em lotes com mistura: água = azul liso × luz, com o alfa da textura.
fn water_rgba(c: u32) -> u32 { let l = c >> 24; (0x3A * l / 255) << 24 | (0x72 * l / 255) << 16 | (0xCF * l / 255) << 8 | 0xB4 }

fn collect(m: &[[f32; 4]; 4], hm: &[[f32; 4]; 4], b: &Batch, bb: Option<&[f32; 6]>, sz: (f32, f32), day: f32, out: &mut Vec<T>) {
    let m = if b.pipeline == Pipeline::Hand { hm } else { m };
    if let Some(bb) = bb { if b.pipeline != Pipeline::Hand && culled(m, bb) { return } }
    let ui = b.pipeline == Pipeline::Ui;
    let blend = matches!(b.pipeline, Pipeline::Ui | Pipeline::Translucent | Pipeline::Water);
    let water = b.pipeline == Pipeline::Water;
    let day = if matches!(b.pipeline, Pipeline::Translucent | Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) { 1.0 } else { day };
    let mut cv: Vec<Option<CV>> = if ui { vec![] } else { vec![None; b.vertices.len()] };
    let mut vert = |i: u32| -> Option<CV> {
        let slot = cv.get_mut(i as usize)?;
        Some(*slot.get_or_insert_with(|| { let mut v = b.vertices[i as usize]; if water { v.rgba = water_rgba(v.rgba) } clip(m, &v, day) }))
    };
    let first = out.len();
    for t in b.ranges(b.indices.len()).flat_map(|(s, e)| b.indices[s..e].chunks_exact(3)) {
        if ui {
            let g = |k: usize| b.vertices.get(t[k] as usize);
            let (Some(a), Some(c), Some(d)) = (g(0), g(1), g(2)) else { continue };
            let s = |v: &Vertex| (v.pos[0], v.pos[1], 0.0, rgba(v.rgba));
            out.push(T { v: [s(a), s(c), s(d)], blend, ztest: false, tile: 0, ghost: false })
        } else {
            let (Some(a), Some(c), Some(d)) = (vert(t[0]), vert(t[1]), vert(t[2])) else { continue };
            world_tri([a, c, d], blend, if water { 0 } else { b.vertices[t[0] as usize].tile }, sz, out)
        }
    }
    if b.pipeline == Pipeline::Ghost { out[first..].iter_mut().for_each(|t| t.ghost = true) }
}

/// Rasteriza um triângulo na faixa de linhas [ylo, yhi): `color`/`depth` são só as linhas da faixa.
/// Bordas lineares -> intervalo [lo, hi] por linha (sem varrer a caixa inteira).
fn tri(color: &mut [u32], depth: &mut [i32], w: i32, ylo: i32, yhi: i32, t: &T, atlas: &[u32], video: &(usize, usize, Vec<u32>)) {
    let [a, b, c] = t.v;
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if area.abs() < 1e-6 { return }
    // `fl`/`ce` erram por 1 em inteiros ímpares >= 256: o limite da faixa é reaplicado em inteiro
    let (ymin, ymax) = (fl(a.1.min(b.1).min(c.1).max(ylo as f32)).max(ylo), ce(a.1.max(b.1).max(c.1).min(yhi as f32)).min(yhi));
    if ymin >= ymax { return }
    let (xmin, xmax) = (fl(a.0.min(b.0).min(c.0).max(0.0)), ce(a.0.max(b.0).max(c.0).min(w as f32)).min(w));
    if xmin >= xmax { return }
    let inv = 1.0 / area;
    let e0 = |px: f32, py: f32| ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) * inv;
    let e1 = |px: f32, py: f32| ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) * inv;
    let (k0, k1) = ((b.1 - c.1) * inv, (c.1 - a.1) * inv);
    let k2 = -(k0 + k1);
    let (blend, ztest) = (t.blend, t.ztest);
    let textured = t.tile != 0 && !blend && ztest;
    let flat = !t.ghost && !textured && !blend && a.3 == b.3 && b.3 == c.3;
    if t.tile == crate::VIDEO {   // telão: textura própria, perspectiva por pixel, sem luz
        let (vw, vh, px) = video;
        if px.is_empty() { return }
        for y in ymin..ymax {
            for x in xmin..xmax {
                let (f0, f1) = (e0(x as f32 + 0.5001, y as f32 + 0.5003), e1(x as f32 + 0.5001, y as f32 + 0.5003));
                let f2 = 1.0 - f0 - f1;
                if f0 < -1e-4 || f1 < -1e-4 || f2 < -1e-4 { continue }
                let i = ((y - ylo) * w + x) as usize;
                let z = zfix(f0 * a.2 + f1 * b.2 + f2 * c.2);
                if z >= depth[i] { continue }
                let g = |j: usize| f0 * a.3[j] + f1 * b.3[j] + f2 * c.3[j];
                let r = 1.0 / g(2);
                let (u, v) = (((g(0) * r / 256.0 * *vw as f32) as usize).min(vw - 1), ((g(1) * r / 256.0 * *vh as f32) as usize).min(vh - 1));
                let p = px[v * vw + u];
                (color[i], depth[i]) = (0xFF00_0000 | (p & 255) << 16 | (p & 0xFF00) | (p >> 16) & 255, z);
            }
        }
        return;
    }
    let k2a = [0, 1, 2].map(|j| k0 * a.3[j] + k1 * b.3[j] + k2 * c.3[j]);   // d(u/w, v/w, 1/w) por pixel em x
    let tb = (t.tile as usize).wrapping_sub(1).wrapping_mul(crate::atlas::STRIDE);
    let q = |k: usize| fi(a.3[k].clamp(0.0, 255.0)) as u32;
    let fc = 0xFF00_0000 | q(0) << 16 | q(1) << 8 | q(2);
    let rk = [k0, k1, k2].map(|k| if k.abs() > 1e-9 { 1.0 / k } else { 0.0 });   // 1/k: sem divisão por linha
    let (dy0, dy1) = ((c.0 - b.0) * inv, (a.0 - c.0) * inv);   // variação de f0/f1 por linha
    let px0 = xmin as f32 + 0.5001;
    let (mut f0, mut f1) = (e0(px0, ymin as f32 + 0.5003), e1(px0, ymin as f32 + 0.5003));
    for y in ymin..ymax {
        let f2 = 1.0 - f0 - f1;
        let (mut lo, mut hi) = (0i32, xmax - xmin - 1);
        for ((f, k), r) in [(f0, k0), (f1, k1), (f2, k2)].into_iter().zip(rk) {
            if k > 1e-9 { lo = lo.max(ce(-f * r - 1e-4)) }
            else if k < -1e-9 { hi = hi.min(fl(-f * r + 1e-4)) }
            else if f < -1e-4 { lo = 1; hi = 0 }
        }
        let (g0, g1) = (f0, f1); f0 += dy0; f1 += dy1;
        let (f0, f1) = (g0, g1);
        let row = ((y - ylo) * w + xmin) as usize;
        if textured && lo <= hi {   // perspectiva exata a cada 16 px (interpolação linear dentro do trecho) + mipmap pelo tamanho do texel na tela
            let (dz, z0) = (k0 * (a.2 - c.2) + k1 * (b.2 - c.2), c.2 + f0 * (a.2 - c.2) + f1 * (b.2 - c.2));
            let f2 = 1.0 - f0 - f1;
            let at = |i: i32| { let fi = i as f32; let g = |j: usize| f0 * a.3[j] + f1 * b.3[j] + f2 * c.3[j] + k2a[j] * fi; let r = 1.0 / g(2); (g(0) * r, g(1) * r) };
            // perspectiva exata a cada 16 px; linha inteira de uma vez quando 1/w quase não varia (paredes de frente)
            let g2 = |i: i32| f0 * a.3[2] + f1 * b.3[2] + f2 * c.3[2] + k2a[2] * i as f32;
            let (iw0, iw1) = (g2(lo), g2(hi));
            let span = if (iw1 - iw0).abs() < 0.008 * iw0.abs() { i32::MAX } else { 16 };
            let (cs, ds) = (&mut color[row..], &mut depth[row..]);
            let dzi = (dz * ZS) as i32;
            {   // linha inteira atrás do que já foi desenhado: pula antes do setup de textura (exato)
                let mut zt = zfix(z0 + dz * lo as f32);
                if !ds[lo as usize..=hi as usize].iter().any(|&d| { let r = zt < d; zt += dzi; r }) { continue }
            }
            let mut i = lo;
            while i <= hi {
                let n = (hi - i + 1).min(span);
                let e = i + n - 1;   // último pixel do trecho (sempre dentro do triângulo)
                let lit = |i: i32| { let x = i as f32; let g = |j: usize| f0 * a.3[j] + f1 * b.3[j] + f2 * c.3[j] + (k0 * a.3[j] + k1 * b.3[j] + k2 * c.3[j]) * x; (g(3) / g(2)).clamp(0.0, 255.0) * (256.0 / 255.0) + 0.5 };
                let (l0, l1) = (lit(i), lit(e));
                let (mut lf, dl) = ((l0 * 65536.0) as i32, ((l1 - l0) / (e - i).max(1) as f32 * 65536.0) as i32);
                let ((u0, v0), (u1, v1)) = (at(i), at(e));
                let k = (e - i).max(1) as f32;
                let (du, dv) = ((u1 - u0) / k, (v1 - v0) / k);
                let d = du.abs().max(dv.abs());
                let m = if d < 1.4 { 0 } else if d < 2.8 { 1 } else if d < 5.6 { 2 } else if d < 11.2 { 3 } else { 4 };
                let tex = &atlas[tb + crate::atlas::MIP[m]..][..256 >> (2 * m)];
                let (sh, msk) = (16 + m as i32, (16 >> m) - 1);
                let (mut uf, mut vf) = ((u0 * 65536.0 + 131.0) as i32, (v0 * 65536.0 + 131.0) as i32);
                let (duf, dvf) = ((du * 65536.0) as i32, (dv * 65536.0) as i32);
                let (cr, dr) = (&mut cs[i as usize..=e as usize], &mut ds[i as usize..=e as usize]);
                let mut zi = zfix(z0 + dz * i as f32);
                let tm = tex.len() - 1;
                for (n, (px, dp)) in cr.iter_mut().zip(dr.iter_mut()).enumerate() {
                    if zi < *dp && !(t.ghost && (row / w as usize + i as usize + n) & 1 == 0) { let c = tex[((((vf >> sh) & msk) << (4 - m)) + ((uf >> sh) & msk)) as usize & tm]; if c >> 24 != 0 { *dp = zi; let l = (lf >> 16) as u32; *px = if l >= 256 { c } else { 0xFF00_0000 | (((c & 0x00FF_00FF) * l >> 8) & 0x00FF_00FF) | (((c & 0x0000_FF00) * l >> 8) & 0x0000_FF00) } } }
                    uf = uf.wrapping_add(duf); vf = vf.wrapping_add(dvf); zi += dzi; lf += dl;
                }
                i += n;
            }
            continue;
        }
        if flat && ztest && lo <= hi {   // caso dominante (terreno): z incremental, laço sem desvios (vetorizável)
            let (dz, z0) = (k0 * (a.2 - c.2) + k1 * (b.2 - c.2), c.2 + f0 * (a.2 - c.2) + f1 * (b.2 - c.2));
            let (cs, ds) = (&mut color[row + lo as usize..=row + hi as usize], &mut depth[row + lo as usize..=row + hi as usize]);
            let (mut zi, dzi) = (zfix(z0 + dz * lo as f32), (dz * ZS) as i32);
            for (px, d) in cs.iter_mut().zip(ds.iter_mut()) {
                if zi < *d { *d = zi; *px = fc }
                zi += dzi;
            }
            continue;
        }
        // cor opaca no caminho translúcido (céu, sol): sem mistura; incrementa em vez de recalcular
        if blend && a.3[3] == 255.0 && b.3[3] == 255.0 && c.3[3] == 255.0 && lo <= hi {
            let span = &mut color[row + lo as usize..=row + hi as usize];
            if a.3 == b.3 && b.3 == c.3 { span.fill(fc); continue }
            let fx = lo as f32;
            let (w0, w1) = (f0 + k0 * fx, f1 + k1 * fx);
            let mut v = [0, 1, 2].map(|j| ((c.3[j] + w0 * (a.3[j] - c.3[j]) + w1 * (b.3[j] - c.3[j])) * 65536.0) as i32);
            let d = [0, 1, 2].map(|j| ((k0 * (a.3[j] - c.3[j]) + k1 * (b.3[j] - c.3[j])) * 65536.0) as i32);
            for px in span { let q = |x: i32| (x >> 16).clamp(0, 255) as u32; *px = 0xFF00_0000 | q(v[0]) << 16 | q(v[1]) << 8 | q(v[2]); for j in 0..3 { v[j] = v[j].wrapping_add(d[j]) } }
            continue;
        }
        for i in lo..=hi {
            let (idx, fi) = (row + i as usize, i as f32);
            let (w0, w1) = (f0 + k0 * fi, f1 + k1 * fi);
            let z = zfix(c.2 + w0 * (a.2 - c.2) + w1 * (b.2 - c.2));
            if ztest && z >= depth[idx] || t.ghost && (row / w as usize + i as usize) & 1 == 0 { continue }
            if flat { color[idx] = fc }
            else {
                let w2 = 1.0 - w0 - w1;
                let ch = |k: usize| w0 * a.3[k] + w1 * b.3[k] + w2 * c.3[k];
                let (r, g, bl, al) = (ch(0), ch(1), ch(2), if blend { ch(3) / 255.0 } else { 1.0 });
                let d = color[idx];
                let mix = |s: f32, d: u32| (s * al + d as f32 * (1.0 - al) + 0.5).clamp(0.0, 255.0) as u32;   // sem roundf (chamada à libm por pixel)
                color[idx] = 0xFF00_0000 | mix(r, (d >> 16) & 255) << 16 | mix(g, (d >> 8) & 255) << 8 | mix(bl, d & 255);
            }
            if ztest && !blend { depth[idx] = z }
        }
    }
}

impl Soft {
    pub fn new(w: u32, h: u32) -> Self {
        let mut s = Self { video: Default::default(), w: 0, h: 0, color: vec![], depth: vec![], pool: Pool::new(0), slots: vec![], bins: vec![], bbox: Default::default() };
        s.set_size(w, h); s
    }
    /// Redimensiona reaproveitando buffers e threads (arrastar a janela não recria o pool a cada evento).
    fn set_size(&mut self, w: u32, h: u32) {
        // threads úteis: ~1 por 50 mil pixels (mais que isso só gera sincronização)
        let nt = threads().min((w as usize * h as usize / 50_000).max(1));
        if self.pool.threads() != nt { self.pool = Pool::new(nt - 1) }
        let n = w as usize * h as usize;
        (self.w, self.h) = (w, h);
        self.color.clear(); self.color.resize(n, SKY);
        self.depth.clear(); self.depth.resize(n, ZMAX);
    }
}

impl Backend for Soft {
    fn name(&self) -> &'static str { "soft" }
    fn forget(&mut self, ids: &[u64]) { for i in ids { self.bbox.remove(i); } }
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { Some((self.w, self.h, &self.color)) }
    fn resize(&mut self, w: u32, h: u32) { if (w, h) != (self.w, self.h) { self.set_size(w, h) } }
    fn video(&mut self, w: u32, h: u32, rgba: &[u32]) -> bool { self.video = (w as usize, h as usize, rgba.to_vec()); true }
    fn render(&mut self, l: &DrawList) -> usize {
        let (nt, w) = (self.pool.threads(), self.w as usize);
        let t0 = std::time::Instant::now();
        let pool = &self.pool;
        // fase 1: transforma/recorta cada lote em paralelo (a ordem dos lotes é preservada; buffers reaproveitados entre quadros)
        let (next, sz) = (AtomicUsize::new(0), (self.w as f32, self.h as f32));
        self.slots.resize_with(l.batches.len(), Default::default);
        for b in &l.batches { if b.id != 0 && b.pipeline != Pipeline::Ui && !self.bbox.contains_key(&b.id) { self.bbox.insert(b.id, bounds(b)); } }
        let (slots, bbox) = (&self.slots, &self.bbox);
        pool.run(&|| loop {
            let i = next.fetch_add(1, Relaxed);
            let Some(b) = l.batches.get(i) else { break };
            let mut o = slots[i].lock().unwrap(); o.clear(); collect(&l.view_proj, &l.hand_proj, b, bbox.get(&b.id), sz, l.day, &mut o);
        });
        let t1 = t0.elapsed();
        // opacos/recortados da frente p/ trás (o z-test descarta o que está atrás sem texturizar); translúcidos, UI e mão mantêm a ordem original, por último
        let mut ord: Vec<(f32, usize)> = vec![];
        for (i, m) in self.slots.iter_mut().take(l.batches.len()).enumerate() {
            if matches!(l.batches[i].pipeline, Pipeline::Opaque | Pipeline::Cutout) {
                let t = m.get_mut().unwrap();
                ord.push((t.iter().fold(f32::MAX, |a, t| a.min(t.v[0].2)), i));
            }
        }
        ord.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // 1º lote translúcido = fundo (céu): vai antes de tudo
        let back = l.batches.first().is_some_and(|b| b.pipeline == Pipeline::Translucent) as usize;
        let mut order: Vec<usize> = (0..back).chain(ord.iter().map(|o| o.1)).collect();
        order.extend((back..l.batches.len()).filter(|&i| !matches!(l.batches[i].pipeline, Pipeline::Opaque | Pipeline::Cutout)));
        let views: Vec<&[T]> = self.slots.iter_mut().map(|m| &m.get_mut().unwrap()[..]).collect();
        // fase 2: separa os triângulos por faixa de linhas (cada faixa só vê os seus, na ordem de desenho)
        let bh = (self.h as usize / (nt * 4)).clamp(8, 32);
        let nb = (self.h as usize).div_ceil(bh);
        self.bins.resize_with(nb, Vec::new); self.bins.iter_mut().for_each(Vec::clear);
        for (slot, i, t) in order.iter().flat_map(|&s| views[s].iter().enumerate().map(move |(i, t)| (s, i, t))) {
            let ys = t.v.map(|v| v.1);
            let (y0, y1) = (ys[0].min(ys[1]).min(ys[2]).floor(), ys[0].max(ys[1]).max(ys[2]).ceil().min(self.h as f32));
            if !(y0.is_finite() && y1.is_finite()) || y1 <= y0.max(0.0) { continue }
            for band in (y0.max(0.0) as usize / bh)..=((y1 as usize - 1) / bh).min(nb - 1) { self.bins[band].push((slot as u32, i as u32)) }
        }
        let t2 = t0.elapsed();
        // fase 3: faixas disputadas por todas as threads (balanceia céu barato x terreno caro)
        let bands: Vec<_> = self.color.chunks_mut(bh * w).zip(self.depth.chunks_mut(bh * w)).enumerate().map(|(i, (c, d))| ((i * bh) as i32, c, d)).collect();
        let it = Mutex::new(bands.into_iter().enumerate());
        let (views, bins, atlas, video) = (&views, &self.bins, crate::atlas::pixels(), &self.video);
        pool.run(&|| loop {
            let Some((bi, (ylo, c, d))) = it.lock().unwrap().next() else { break };
            let rows = (c.len() / w) as i32;
            c.fill(SKY); d.fill(ZMAX);
            for &(s, i) in &bins[bi] { tri(c, d, w as i32, ylo, ylo + rows, &views[s as usize][i as usize], atlas, video) }
        });
        if std::env::var_os("RC_PROF").is_some() { eprintln!("collect {:?} bin {:?} raster {:?} tris_in {} tris_out {}", t1, t2 - t1, t0.elapsed() - t2, l.batches.iter().map(|b| b.indices.len() / 3).sum::<usize>(), views.iter().map(|v| v.len()).sum::<usize>()) }
        l.batches.iter().map(|b| b.ranges(b.indices.len()).map(|(s, e)| (e - s) / 3).sum::<usize>()).sum::<usize>()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Faixas que começam/terminam em linha ímpar >= 256 (ex.: janela 900x500) estouravam o buffer.
    #[test] fn faixa_alta_impar_nao_estoura() {
        let (w, rows) = (900i32, 31i32);
        let v = |x: f32, y: f32| (x, y, 0.5, [200.0, 200.0, 200.0, 255.0]);
        for blend in [false, true] { for ylo in (0..1200).step_by(31) {
            let t = T { v: [v(-10.0, -10.0), v(-10.0, 4000.0), v(4000.0, -10.0)], blend, ztest: !blend, tile: 0, ghost: false };
            let (mut c, mut d) = (vec![0u32; (w * rows) as usize], vec![ZMAX; (w * rows) as usize]);
            tri(&mut c, &mut d, w, ylo, ylo + rows, &t, &[], &Default::default());
            assert!(c.iter().all(|&p| p != 0), "faixa {ylo}: linha sem pintar");
        } }
    }
}
