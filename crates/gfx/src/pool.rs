//! Pool de threads persistente (só std): criar threads a cada quadro custava ~1 ms a 300 FPS.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

#[derive(Clone, Copy)] struct Job(*const (dyn Fn() + Sync));
unsafe impl Send for Job {}
#[derive(Default)] struct St { gen: u64, job: Option<Job>, left: usize, quit: bool }
#[derive(Default)] struct Sh { m: Mutex<St>, go: Condvar, done: Condvar }

pub struct Pool { sh: Arc<Sh>, th: Vec<JoinHandle<()>> }

impl Pool {
    /// `workers` threads extras; quem chama `run` também trabalha (total = workers + 1).
    pub fn new(workers: usize) -> Self {
        let sh = Arc::new(Sh::default());
        let th = (0..workers).map(|_| { let sh = sh.clone(); std::thread::spawn(move || {
            let mut seen = 0;
            loop {
                let job = { let mut s = sh.m.lock().unwrap();
                    while s.gen == seen && !s.quit { s = sh.go.wait(s).unwrap() }
                    if s.quit { return }
                    seen = s.gen; s.job };
                if let Some(Job(f)) = job { let _ = catch_unwind(AssertUnwindSafe(|| unsafe { (*f)() })); }
                let mut s = sh.m.lock().unwrap(); s.left -= 1;
                if s.left == 0 { sh.done.notify_all() }
            }
        }) }).collect();
        Self { sh, th }
    }
    pub fn threads(&self) -> usize { self.th.len() + 1 }

    /// Executa `f` em todas as threads e só retorna quando todas terminarem (por isso o empréstimo de `f` é seguro).
    pub fn run(&self, f: &(dyn Fn() + Sync)) {
        if self.th.is_empty() { return f() }
        // SAFETY: `run` bloqueia até `left == 0`, então nenhuma thread usa `f` depois do retorno.
        let job = Job(unsafe { std::mem::transmute::<&(dyn Fn() + Sync), *const (dyn Fn() + Sync)>(f) });
        { let mut s = self.sh.m.lock().unwrap(); s.job = Some(job); s.gen += 1; s.left = self.th.len(); self.sh.go.notify_all() }
        f();
        let mut s = self.sh.m.lock().unwrap();
        while s.left > 0 { s = self.sh.done.wait(s).unwrap() }
        s.job = None;
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        { let mut s = self.sh.m.lock().unwrap(); s.quit = true; self.sh.go.notify_all() }
        for t in self.th.drain(..) { let _ = t.join(); }
    }
}
