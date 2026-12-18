//! Malha de chunks em threads de CPU, em paralelo com o render (soft, GL ou Vulkan): o quadro nunca espera o mesher.
//! O resultado é idêntico ao `mesh::chunk` síncrono (mesma função, sobre uma cópia 3x3 do mundo).
use crate::mesh;
use rc_core::ChunkPos;
use rc_gfx::Batch;
use rc_world::{Blocks, World};
use std::sync::{mpsc, Arc, Mutex};

pub struct Mesher { tx: Option<mpsc::Sender<(ChunkPos, World)>>, rx: mpsc::Receiver<(ChunkPos, Batch)>, th: Vec<std::thread::JoinHandle<()>> }

impl Mesher {
    pub fn new(blocks: &Blocks, n: usize) -> Self {
        let (tx, jrx) = mpsc::channel::<(ChunkPos, World)>();
        let (rtx, rx) = mpsc::channel::<(ChunkPos, Batch)>();
        let (jrx, bl) = (Arc::new(Mutex::new(jrx)), Arc::new(blocks.clone()));
        let th = (0..n.max(1)).map(|_| {
            let (jrx, rtx, bl) = (jrx.clone(), rtx.clone(), bl.clone());
            std::thread::spawn(move || loop {
                let job = jrx.lock().unwrap().recv();   // o lock só segura enquanto espera trabalho
                let Ok((cp, w)) = job else { break };
                if rtx.send((cp, mesh::chunk(&w, &bl, cp))).is_err() { break }
            })
        }).collect();
        Self { tx: Some(tx), rx, th }
    }
    /// Enfileira a malha de `cp` a partir de uma cópia do mundo (`World::snapshot`).
    pub fn submit(&self, cp: ChunkPos, snap: World) { if let Some(t) = &self.tx { let _ = t.send((cp, snap)); } }
    /// Próxima malha pronta, sem bloquear.
    pub fn try_recv(&self) -> Option<(ChunkPos, Batch)> { self.rx.try_recv().ok() }
}

impl Drop for Mesher { fn drop(&mut self) { self.tx = None; for t in self.th.drain(..) { let _ = t.join(); } } }
