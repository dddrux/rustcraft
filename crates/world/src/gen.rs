//! Geração de chunks em threads de CPU: o jogo pede uma lista (mais próximos primeiro) e só recolhe o que ficou pronto.
//! `gen_chunk` é puro, então o resultado é idêntico ao da geração síncrona, em qualquer ordem.
use crate::{Chunk, World};
use rc_core::ChunkPos;
use std::collections::HashSet;
use std::sync::{mpsc, Arc, Condvar, Mutex};

#[derive(Default)]
struct St { q: Vec<ChunkPos>, busy: HashSet<ChunkPos>, quit: bool }

pub struct Gen { seed: u32, done: std::cell::Cell<bool>, st: Arc<(Mutex<St>, Condvar)>, rx: mpsc::Receiver<(ChunkPos, Chunk)>, th: Vec<std::thread::JoinHandle<()>> }

/// Nº de threads de trabalho: todos os núcleos menos o da thread principal (mínimo 2).
pub fn workers() -> usize { if rc_core::single_cpu() { 1 } else { std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1).max(2)) } }

impl Gen {
    pub fn new(seed: u32, n: usize) -> Self {
        let (tx, rx) = mpsc::channel();
        let st = Arc::new((Mutex::new(St::default()), Condvar::new()));
        let th = (0..if cfg!(target_arch = "wasm32") { 0 } else { n.max(1) }).map(|_| {
            let (st, tx) = (st.clone(), tx.clone());
            std::thread::spawn(move || { rc_core::background_thread(); loop {
                let cp = {
                    let (m, cv) = &*st;
                    let mut g = m.lock().unwrap();
                    while g.q.is_empty() && !g.quit { g = cv.wait(g).unwrap(); }
                    if g.quit { return }
                    let cp = g.q.pop().unwrap(); g.busy.insert(cp); cp
                };
                let t0 = std::time::Instant::now();
                if tx.send((cp, World::gen_chunk(seed, cp))).is_err() { return }
                rc_core::background_pause(t0);
            } })
        }).collect();
        Self { seed, done: Default::default(), st, rx, th }
    }
    /// Substitui a fila de espera por `want` (ordem: mais próximo primeiro); o que já está sendo gerado não repete.
    pub fn request(&self, want: &[ChunkPos]) {
        self.done.set(false);
        let (m, cv) = &*self.st;
        let mut g = m.lock().unwrap();
        let q: Vec<ChunkPos> = want.iter().rev().filter(|k| !g.busy.contains(k)).copied().collect();
        let novo = !q.is_empty(); g.q = q;
        if novo { cv.notify_all(); }
    }
    /// Próximo chunk pronto, sem bloquear.
    pub fn try_recv(&self) -> Option<(ChunkPos, Chunk)> {
        #[cfg(target_arch = "wasm32")] {   // sem threads: gera 1 chunk por pedido
            let _ = &self.rx;
            if self.done.replace(true) { return None }
            let cp = self.st.0.lock().unwrap().q.pop()?;
            return Some((cp, World::gen_chunk(self.seed, cp)));
        }
        #[allow(unreachable_code)]
        let r = self.rx.try_recv().ok()?;
        self.st.0.lock().unwrap().busy.remove(&r.0);
        Some(r)
    }
}

impl Drop for Gen {
    fn drop(&mut self) {
        { let (m, cv) = &*self.st; m.lock().unwrap().quit = true; cv.notify_all(); }
        for t in self.th.drain(..) { let _ = t.join(); }
    }
}
