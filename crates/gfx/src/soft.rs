use super::*;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};

/// Cor do céu (fundo) enquanto não há skybox. Formato do framebuffer: 0xAARRGGBB.
const SKY: u32 = 0xFF78_A7FF;
const NEAR: f32 = 0.05;
const CULL_SIGN: f32 = 1.0;   // sinal da área (tela, y p/ baixo) das faces de TRÁS

/// Backend por software (z-buffer + triângulos gouraud), multithread: transformação por lote e rasterização por faixas de linhas.
pub struct Soft { pub w: u32, pub h: u32, pub color: Vec<u32>, pub depth: Vec<f32> }

/// Vértice já em tela: x, y (pixels), z (0..1), cor RGBA 0..255.
type SV = (f32, f32, f32, [f32; 4]);
/// Vértice em clip space (x, y, z, w) + cor.
type CV = ([f32; 4], [f32; 4]);
/// Triângulo pronto para rasterizar.
struct T { v: [SV; 3], blend: bool, ztest: bool }

fn rgba(c: u32) -> [f32; 4] { [(c >> 24) as f32, ((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32] }

/// Threads usadas: núcleos-1 (deixa um para o servidor gráfico/SO), máx. 16. `RC_THREADS` força.
fn threads() -> usize {
    std::env::var("RC_THREADS").ok().and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1))).clamp(1, 16)
}

fn clip(m: &[[f32; 4]; 4], v: &Vertex) -> CV {
    let p = [v.pos[0], v.pos[1], v.pos[2], 1.0];
    (std::array::from_fn(|r| (0..4).map(|j| m[r][j] * p[j]).sum()), rgba(v.rgba))
}

/// Descarta fora do frustum, recorta no plano near (w > NEAR), descarta faces de trás e empilha o leque em `out`.
fn world_tri(t: [CV; 3], blend: bool, (sw, sh): (f32, f32), out: &mut Vec<T>) {
    for ax in 0..2 { if t.iter().all(|c| c.0[ax] > c.0[3]) || t.iter().all(|c| c.0[ax] < -c.0[3]) { return } }
    let mut o = [t[0]; 4]; let mut n = 0;
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let (da, db) = (a.0[3] - NEAR, b.0[3] - NEAR);
        if da >= 0.0 { o[n] = a; n += 1 }
        if (da >= 0.0) != (db >= 0.0) {
            let k = da / (da - db);
            o[n] = (std::array::from_fn(|j| a.0[j] + (b.0[j] - a.0[j]) * k), std::array::from_fn(|j| a.1[j] + (b.1[j] - a.1[j]) * k)); n += 1;
        }
    }
    let scr = |c: &CV| -> SV { let w = c.0[3]; ((c.0[0] / w * 0.5 + 0.5) * sw, (1.0 - (c.0[1] / w * 0.5 + 0.5)) * sh, c.0[2] / w, c.1) };
    for i in 2..n {
        let v = [scr(&o[0]), scr(&o[i - 1]), scr(&o[i])];
        let area = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[1].1 - v[0].1) * (v[2].0 - v[0].0);
        if !blend && area * CULL_SIGN > 0.0 { continue }
        out.push(T { v, blend, ztest: true })
    }
}

fn collect(m: &[[f32; 4]; 4], b: &Batch, sz: (f32, f32), out: &mut Vec<T>) {
    let ui = b.pipeline == Pipeline::Ui;
    let blend = matches!(b.pipeline, Pipeline::Ui | Pipeline::Translucent);
    for t in b.indices.chunks_exact(3) {
        let g = |k: usize| b.vertices.get(t[k] as usize);
        let (Some(a), Some(c), Some(d)) = (g(0), g(1), g(2)) else { continue };
        if ui { let s = |v: &Vertex| (v.pos[0], v.pos[1], 0.0, rgba(v.rgba)); out.push(T { v: [s(a), s(c), s(d)], blend, ztest: false }) }
        else { world_tri([clip(m, a), clip(m, c), clip(m, d)], blend, sz, out) }
    }
}

/// Rasteriza um triângulo na faixa de linhas [ylo, yhi): `color`/`depth` são só as linhas da faixa.
/// Bordas lineares -> intervalo [lo, hi] por linha (sem varrer a caixa inteira).
fn tri(color: &mut [u32], depth: &mut [f32], w: i32, ylo: i32, yhi: i32, t: &T) {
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
    let flat = !blend && a.3 == b.3 && b.3 == c.3;
    let q = |k: usize| a.3[k].round().clamp(0.0, 255.0) as u32;
    let fc = 0xFF00_0000 | q(0) << 16 | q(1) << 8 | q(2);
    for y in ymin..ymax {
        let (px0, py) = (xmin as f32 + 0.5001, y as f32 + 0.5003);
        let (f0, f1) = (e0(px0, py), e1(px0, py));
        let f2 = 1.0 - f0 - f1;
        let (mut lo, mut hi) = (0i32, xmax - xmin - 1);
        for (f, k) in [(f0, k0), (f1, k1), (f2, k2)] {
            if k > 1e-9 { lo = lo.max((-f / k - 1e-4).ceil() as i32) }
            else if k < -1e-9 { hi = hi.min((-f / k + 1e-4).floor() as i32) }
            else if f < -1e-4 { lo = 1; hi = 0 }
        }
        let row = ((y - ylo) * w + xmin) as usize;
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
    pub fn new(w: u32, h: u32) -> Self { Self { w, h, color: vec![SKY; (w * h) as usize], depth: vec![1.0; (w * h) as usize] } }
}

impl Backend for Soft {
    fn name(&self) -> &'static str { "soft" }
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { Some((self.w, self.h, &self.color)) }
    fn resize(&mut self, w: u32, h: u32) { *self = Soft::new(w, h) }
    fn render(&mut self, l: &DrawList) -> usize {
        let (nt, w) = (threads(), self.w as usize);
        let run = |work: &(dyn Fn() + Sync)| std::thread::scope(|s| { for _ in 1..nt { s.spawn(work); } work() });
        // fase 1: transforma/recorta cada lote em paralelo (a ordem dos lotes é preservada)
        let (next, sz) = (AtomicUsize::new(0), (self.w as f32, self.h as f32));
        let slots: Vec<Mutex<Vec<T>>> = l.batches.iter().map(|_| Mutex::new(vec![])).collect();
        run(&|| loop {
            let i = next.fetch_add(1, Relaxed);
            let Some(b) = l.batches.get(i) else { break };
            let mut o = vec![]; collect(&l.view_proj, b, sz, &mut o); *slots[i].lock().unwrap() = o;
        });
        let tris: Vec<T> = slots.into_iter().flat_map(|m| m.into_inner().unwrap()).collect();
        // fase 2: faixas de linhas disputadas por todas as threads (balanceia céu barato x terreno caro)
        let bh = (self.h as usize / (nt * 4)).max(8);
        let bands: Vec<_> = self.color.chunks_mut(bh * w).zip(self.depth.chunks_mut(bh * w)).enumerate().map(|(i, (c, d))| ((i * bh) as i32, c, d)).collect();
        let it = Mutex::new(bands.into_iter());
        run(&|| loop {
            let Some((ylo, c, d)) = it.lock().unwrap().next() else { break };
            let rows = (c.len() / w) as i32;
            c.fill(SKY); d.fill(1.0);
            for t in &tris { tri(c, d, w as i32, ylo, ylo + rows, t) }
        });
        l.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}
