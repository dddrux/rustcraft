use super::*;
use crate::pool::Pool;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};

/// Cor do céu (fundo) enquanto não há skybox. Formato do framebuffer: 0xAARRGGBB.
const SKY: u32 = 0xFF78_A7FF;
const NEAR: f32 = 0.05;
const CULL_SIGN: f32 = 1.0;   // sinal da área (tela, y p/ baixo) das faces de TRÁS

/// Backend por software (z-buffer + triângulos gouraud), multithread: transformação por lote e rasterização por faixas de linhas.
pub struct Soft { pub w: u32, pub h: u32, pub color: Vec<u32>, pub depth: Vec<f32>, pool: Pool, slots: Vec<Mutex<Vec<T>>>, tris: Vec<T>, bins: Vec<Vec<u32>> }

/// Vértice já em tela: x, y (pixels), z (0..1), cor RGBA 0..255 — ou, se texturizado, (u/w, v/w, 1/w, 0) com u, v em texels.
type SV = (f32, f32, f32, [f32; 4]);
/// Vértice em clip space (x, y, z, w) + cor.
type CV = ([f32; 4], [f32; 4]);
/// Triângulo pronto para rasterizar.
#[derive(Clone, Copy)]
struct T { v: [SV; 3], blend: bool, ztest: bool, tile: u16 }

fn rgba(c: u32) -> [f32; 4] { [(c >> 24) as f32, ((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32] }

/// Threads usadas: núcleos-1 (deixa um para o servidor gráfico/SO), máx. 16. Options → CPU Threads força.
fn threads() -> usize {
    let t = rc_core::settings::get().threads as usize;
    if t > 0 { t.min(16) } else { std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1)).clamp(1, 16) }
}

fn clip(m: &[[f32; 4]; 4], v: &Vertex) -> CV {
    let p = [v.pos[0], v.pos[1], v.pos[2], 1.0];
    let attr = if v.tile != 0 { [v.uv[0] as f32 / 16.0, v.uv[1] as f32 / 16.0, 0.0, 0.0] } else { rgba(v.rgba) };
    (std::array::from_fn(|r| (0..4).map(|j| m[r][j] * p[j]).sum()), attr)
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
    let scr = |c: &CV| -> SV { let w = c.0[3]; let iw = 1.0 / w; ((c.0[0] * iw * 0.5 + 0.5) * sw, (1.0 - (c.0[1] * iw * 0.5 + 0.5)) * sh, c.0[2] * iw, if tile != 0 { [c.1[0] * iw, c.1[1] * iw, iw, 0.0] } else { c.1 }) };
    for i in 2..n {
        let v = [scr(&o[0]), scr(&o[i - 1]), scr(&o[i])];
        let area = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[1].1 - v[0].1) * (v[2].0 - v[0].0);
        if !blend && area * CULL_SIGN > 0.0 { continue }
        out.push(T { v, blend, ztest: true, tile })
    }
}

fn collect(m: &[[f32; 4]; 4], hm: &[[f32; 4]; 4], b: &Batch, sz: (f32, f32), out: &mut Vec<T>) {
    let m = if b.pipeline == Pipeline::Hand { hm } else { m };
    let ui = b.pipeline == Pipeline::Ui;
    let blend = matches!(b.pipeline, Pipeline::Ui | Pipeline::Translucent);
    let cv: Vec<CV> = if ui { vec![] } else { b.vertices.iter().map(|v| clip(m, v)).collect() };   // 1 transformação por vértice
    for t in b.indices.chunks_exact(3) {
        if ui {
            let g = |k: usize| b.vertices.get(t[k] as usize);
            let (Some(a), Some(c), Some(d)) = (g(0), g(1), g(2)) else { continue };
            let s = |v: &Vertex| (v.pos[0], v.pos[1], 0.0, rgba(v.rgba));
            out.push(T { v: [s(a), s(c), s(d)], blend, ztest: false, tile: 0 })
        } else {
            let g = |k: usize| cv.get(t[k] as usize).copied();
            let (Some(a), Some(c), Some(d)) = (g(0), g(1), g(2)) else { continue };
            world_tri([a, c, d], blend, b.vertices[t[0] as usize].tile, sz, out)
        }
    }
}

/// Rasteriza um triângulo na faixa de linhas [ylo, yhi): `color`/`depth` são só as linhas da faixa.
/// Bordas lineares -> intervalo [lo, hi] por linha (sem varrer a caixa inteira).
fn tri(color: &mut [u32], depth: &mut [f32], w: i32, ylo: i32, yhi: i32, t: &T, atlas: &[u32]) {
    let [a, b, c] = t.v;
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if area.abs() < 1e-6 { return }
    let (ymin, ymax) = ((a.1.min(b.1).min(c.1).floor().max(ylo as f32) as i32), (a.1.max(b.1).max(c.1).ceil().min(yhi as f32) as i32));
    if ymin >= ymax { return }
    let (xmin, xmax) = (a.0.min(b.0).min(c.0).floor().max(0.0) as i32, (a.0.max(b.0).max(c.0).ceil() as i32).min(w));
    if xmin >= xmax { return }
    let inv = 1.0 / area;
    let e0 = |px: f32, py: f32| ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) * inv;
    let e1 = |px: f32, py: f32| ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) * inv;
    let (k0, k1) = ((b.1 - c.1) * inv, (c.1 - a.1) * inv);
    let k2 = -(k0 + k1);
    let (blend, ztest) = (t.blend, t.ztest);
    let textured = t.tile != 0 && !blend && ztest;
    let flat = !textured && !blend && a.3 == b.3 && b.3 == c.3;
    let k2a = [0, 1, 2].map(|j| k0 * a.3[j] + k1 * b.3[j] + k2 * c.3[j]);   // d(u/w, v/w, 1/w) por pixel em x
    let tb = (t.tile as usize).wrapping_sub(1).wrapping_mul(crate::atlas::STRIDE);
    let q = |k: usize| a.3[k].round().clamp(0.0, 255.0) as u32;
    let fc = 0xFF00_0000 | q(0) << 16 | q(1) << 8 | q(2);
    let rk = [k0, k1, k2].map(|k| if k.abs() > 1e-9 { 1.0 / k } else { 0.0 });   // 1/k: sem divisão por linha
    let (dy0, dy1) = ((c.0 - b.0) * inv, (a.0 - c.0) * inv);   // variação de f0/f1 por linha
    let px0 = xmin as f32 + 0.5001;
    let (mut f0, mut f1) = (e0(px0, ymin as f32 + 0.5003), e1(px0, ymin as f32 + 0.5003));
    for y in ymin..ymax {
        let f2 = 1.0 - f0 - f1;
        let (mut lo, mut hi) = (0i32, xmax - xmin - 1);
        for ((f, k), r) in [(f0, k0), (f1, k1), (f2, k2)].into_iter().zip(rk) {
            if k > 1e-9 { lo = lo.max((-f * r - 1e-4).ceil() as i32) }
            else if k < -1e-9 { hi = hi.min((-f * r + 1e-4).floor() as i32) }
            else if f < -1e-4 { lo = 1; hi = 0 }
        }
        let (g0, g1) = (f0, f1); f0 += dy0; f1 += dy1;
        let (f0, f1, f2) = (g0, g1, 1.0 - g0 - g1);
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
            let mut i = lo;
            while i <= hi {
                let n = (hi - i + 1).min(span);
                let e = i + n - 1;   // último pixel do trecho (sempre dentro do triângulo)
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
                for (j, (px, dp)) in cr.iter_mut().zip(dr.iter_mut()).enumerate() {
                    let z = z0 + dz * (i as usize + j) as f32;
                    if z < *dp { *dp = z; *px = tex[((((vf >> sh) & msk) << (4 - m)) + ((uf >> sh) & msk)) as usize & (tex.len() - 1)] }
                    uf += duf; vf += dvf;
                }
                i += n;
            }
            continue;
        }
        if flat && ztest && lo <= hi {   // caso dominante (terreno): z incremental, laço sem desvios (vetorizável)
            let (dz, z0) = (k0 * (a.2 - c.2) + k1 * (b.2 - c.2), c.2 + f0 * (a.2 - c.2) + f1 * (b.2 - c.2));
            let (cs, ds) = (&mut color[row + lo as usize..=row + hi as usize], &mut depth[row + lo as usize..=row + hi as usize]);
            for (n, (px, d)) in cs.iter_mut().zip(ds.iter_mut()).enumerate() {
                let z = z0 + dz * (lo as usize + n) as f32;
                let m = z < *d;
                *d = if m { z } else { *d }; *px = if m { fc } else { *px };
            }
            continue;
        }
        for i in lo..=hi {
            let (idx, fi) = (row + i as usize, i as f32);
            let (w0, w1) = (f0 + k0 * fi, f1 + k1 * fi);
            let z = c.2 + w0 * (a.2 - c.2) + w1 * (b.2 - c.2);
            if ztest && z >= depth[idx] { continue }
            if flat { color[idx] = fc }
            else {
                let w2 = 1.0 - w0 - w1;
                let ch = |k: usize| w0 * a.3[k] + w1 * b.3[k] + w2 * c.3[k];
                let (r, g, bl, al) = (ch(0), ch(1), ch(2), if blend { ch(3) / 255.0 } else { 1.0 });
                let d = color[idx];
                let mix = |s: f32, d: u32| (s * al + d as f32 * (1.0 - al)).round().clamp(0.0, 255.0) as u32;
                color[idx] = 0xFF00_0000 | mix(r, (d >> 16) & 255) << 16 | mix(g, (d >> 8) & 255) << 8 | mix(bl, d & 255);
            }
            if ztest && !blend { depth[idx] = z }
        }
    }
}

impl Soft {
    pub fn new(w: u32, h: u32) -> Self {
        let mut s = Self { w: 0, h: 0, color: vec![], depth: vec![], pool: Pool::new(0), slots: vec![], tris: vec![], bins: vec![] };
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
        self.depth.clear(); self.depth.resize(n, 1.0);
    }
}

impl Backend for Soft {
    fn name(&self) -> &'static str { "soft" }
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { Some((self.w, self.h, &self.color)) }
    fn resize(&mut self, w: u32, h: u32) { if (w, h) != (self.w, self.h) { self.set_size(w, h) } }
    fn render(&mut self, l: &DrawList) -> usize {
        let (nt, w) = (self.pool.threads(), self.w as usize);
        let pool = &self.pool;
        // fase 1: transforma/recorta cada lote em paralelo (a ordem dos lotes é preservada; buffers reaproveitados entre quadros)
        let (next, sz) = (AtomicUsize::new(0), (self.w as f32, self.h as f32));
        self.slots.resize_with(l.batches.len(), Default::default);
        let slots = &self.slots;
        pool.run(&|| loop {
            let i = next.fetch_add(1, Relaxed);
            let Some(b) = l.batches.get(i) else { break };
            let mut o = slots[i].lock().unwrap(); o.clear(); collect(&l.view_proj, &l.hand_proj, b, sz, &mut o);
        });
        self.tris.clear();
        for m in self.slots.iter_mut().take(l.batches.len()) { self.tris.extend_from_slice(m.get_mut().unwrap()) }
        // fase 2: separa os triângulos por faixa de linhas (cada faixa só vê os seus, na ordem de desenho)
        let bh = (self.h as usize / (nt * 4)).clamp(8, 32);
        let nb = (self.h as usize).div_ceil(bh);
        self.bins.resize_with(nb, Vec::new); self.bins.iter_mut().for_each(Vec::clear);
        for (i, t) in self.tris.iter().enumerate() {
            let ys = t.v.map(|v| v.1);
            let (y0, y1) = (ys[0].min(ys[1]).min(ys[2]).floor(), ys[0].max(ys[1]).max(ys[2]).ceil().min(self.h as f32));
            if !(y0.is_finite() && y1.is_finite()) || y1 <= y0.max(0.0) { continue }
            for band in (y0.max(0.0) as usize / bh)..=((y1 as usize - 1) / bh).min(nb - 1) { self.bins[band].push(i as u32) }
        }
        // fase 3: faixas disputadas por todas as threads (balanceia céu barato x terreno caro)
        let bands: Vec<_> = self.color.chunks_mut(bh * w).zip(self.depth.chunks_mut(bh * w)).enumerate().map(|(i, (c, d))| ((i * bh) as i32, c, d)).collect();
        let it = Mutex::new(bands.into_iter().enumerate());
        let (tris, bins, atlas) = (&self.tris, &self.bins, crate::atlas::pixels());
        pool.run(&|| loop {
            let Some((bi, (ylo, c, d))) = it.lock().unwrap().next() else { break };
            let rows = (c.len() / w) as i32;
            c.fill(SKY); d.fill(1.0);
            for &ti in &bins[bi] { tri(c, d, w as i32, ylo, ylo + rows, &tris[ti as usize], atlas) }
        });
        l.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}
