//! Malha de chunks em threads de CPU, em paralelo com o render (soft, GL ou Vulkan): o quadro nunca espera o mesher.
//! O resultado é idêntico ao `mesh::chunk` síncrono (mesma função, sobre uma cópia 3x3 do mundo).
use crate::{lod, mesh};
use rc_core::ChunkPos;
use rc_gfx::Batch;
use rc_world::{Blocks, World};
use std::sync::{mpsc, Arc, Mutex};

pub struct Mesher { #[cfg(target_arch = "wasm32")] job: (Arc<Mutex<mpsc::Receiver<(ChunkPos, World, u8)>>>, Arc<Blocks>), tx: Option<mpsc::Sender<(ChunkPos, World, u8)>>, rx: mpsc::Receiver<(ChunkPos, Batch, Option<Batch>, u8)>, th: Vec<std::thread::JoinHandle<()>> }

impl Mesher {
    pub fn new(blocks: &Blocks, n: usize) -> Self {
        let (tx, jrx) = mpsc::channel::<(ChunkPos, World, u8)>();
        let (rtx, rx) = mpsc::channel::<(ChunkPos, Batch, Option<Batch>, u8)>();
        let (jrx, bl) = (Arc::new(Mutex::new(jrx)), Arc::new(blocks.clone()));
        let th = (0..if cfg!(target_arch = "wasm32") { 0 } else { n.max(1) }).map(|_| {
            let (jrx, rtx, bl) = (jrx.clone(), rtx.clone(), bl.clone());
            std::thread::spawn(move || { rc_core::background_thread(); loop {
                let job = jrx.lock().unwrap().recv();   // o lock só segura enquanto espera trabalho
                let Ok((cp, w, lo)) = job else { break };
                let t0 = std::time::Instant::now();
                let b = if lo > 0 { lod::chunk(&w, &bl, cp, lo) } else { mesh::chunk(&w, &bl, cp) };
                let wa = (lo == 0).then(|| mesh::water(&w, &bl, cp));
                if rtx.send((cp, b, wa, lo)).is_err() { break }
                rc_core::background_pause(t0);
            } })
        }).collect();
        Self { tx: Some(tx), rx, th, #[cfg(target_arch = "wasm32")] job: (jrx, bl) }
    }
    /// Enfileira a malha de `cp` a partir de uma cópia do mundo (`World::snapshot`).
    pub fn submit(&self, cp: ChunkPos, snap: World, lod: u8) { if let Some(t) = &self.tx { let _ = t.send((cp, snap, lod)); } }
    pub fn workers(&self) -> usize { self.th.len().max(1) }
    /// Próxima malha pronta, sem bloquear.
    pub fn try_recv(&self) -> Option<(ChunkPos, Batch, Option<Batch>, u8)> {
        #[cfg(target_arch = "wasm32")] {
            let _ = &self.rx;
            let (cp, w, lo) = self.job.0.lock().unwrap().try_recv().ok()?;
            let bl = &self.job.1;
            let b = if lo > 0 { lod::chunk(&w, bl, cp, lo) } else { mesh::chunk(&w, bl, cp) };
            return Some((cp, b, (lo == 0).then(|| mesh::water(&w, bl, cp)), lo));
        }
        #[allow(unreachable_code)]
        self.rx.try_recv().ok() }
}

impl Drop for Mesher { fn drop(&mut self) { self.tx = None; for t in self.th.drain(..) { let _ = t.join(); } } }

/// Malha vários chunks de uma vez em todos os núcleos (carga inicial): o mundo aparece completo e rápido.
pub fn batch_par(w: &World, bl: &Blocks, cps: Vec<ChunkPos>) -> Vec<(ChunkPos, Batch, Batch)> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(cps.len())));
    #[cfg(target_arch = "wasm32")] for &cp in &cps { let _ = &next; out.lock().unwrap().push((cp, mesh::chunk(w, bl, cp), mesh::water(w, bl, cp))); }
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::scope(|s| { for _ in 0..rc_world::gen::workers() { s.spawn(|| loop {
        let Some(&cp) = cps.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
        let b = mesh::chunk(w, bl, cp); let wa = mesh::water(w, bl, cp); out.lock().unwrap().push((cp, b, wa));
    }); } });
    out.into_inner().unwrap()
}
