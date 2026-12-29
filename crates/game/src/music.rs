//! Música ambiente no ritmo do MusicTicker do vanilla: faixas soltas com longos silêncios entre elas.
//! Uma lista só, `assets/music/*.ogg`, para menu, jogo e caverna (novas faixas: docs/skills/musica-de-blocos); toca com `paplay` ou `pw-play` (sem libs; sem eles, fica mudo).
use std::path::PathBuf;
#[cfg(not(target_os = "android"))] use std::process::{Child, Command, Stdio};
#[cfg(target_os = "android")] use rc_audio::Track as Child;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Menu, Game, Cave }

/// Silêncio (mín, máx) em ticks entre faixas: menu 1–30 s; jogo e caverna 10–20 min.
fn gap(m: Mood) -> (u32, u32) { if m == Mood::Menu { (20, 600) } else { (12000, 24000) } }

pub struct Music { list: Vec<PathBuf>, child: Option<(Child, Mood)>, wait: u32, menu: bool, last: Option<PathBuf>, seed: u64 }

fn find_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    let near = exe.iter().flat_map(|e| e.ancestors().skip(1));
    std::iter::once(std::path::Path::new(".")).chain(near).map(|d| d.join("assets/music")).find(|d| d.is_dir())
}

fn tracks(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ogg")).collect();
    v.sort(); v
}

#[cfg(target_arch = "wasm32")] #[link(wasm_import_module = "env")] extern "C" { fn js_music(p: *const u8, n: usize, vol: u32); fn js_music_stop(); fn js_music_playing() -> i32; }
impl Music {
    pub fn open() -> Option<Self> {
        let dir = find_dir()?;
        let list = tracks(&dir);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
        Some(Self { list, child: None, wait: 100, menu: true, last: None, seed })
    }
    fn rand(&mut self, lo: u32, hi: u32) -> u32 {
        self.seed ^= self.seed << 13; self.seed ^= self.seed >> 7; self.seed ^= self.seed << 17;
        lo + (self.seed % (hi - lo + 1) as u64) as u32
    }
    #[cfg(target_arch = "wasm32")]
    fn stop(&mut self) { unsafe { js_music_stop() } }
    #[cfg(not(target_arch = "wasm32"))]
    fn stop(&mut self) { if let Some((mut c, _)) = self.child.take() { let _ = c.kill(); let _ = c.wait(); } }
    fn start(&mut self, mood: Mood, vol: u8) {
        let n = self.list.len();
        if n == 0 { return }
        let mut i = self.rand(0, n as u32 - 1) as usize;
        if self.last.as_ref() == Some(&self.list[i]) { i = (i + 1) % n }   // não repete a anterior
        let file = self.list[i].clone();
        #[cfg(target_arch = "wasm32")] unsafe { let s = file.to_string_lossy(); js_music(s.as_ptr(), s.len(), vol as u32) }
        #[cfg(target_arch = "wasm32")] let _ = Command::new("");
        #[cfg(target_os = "android")]
        { self.child = Child::play(file.clone(), vol as f32 / 100.0).map(|c| (c, mood)); }
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))] {
        let run = |cmd: &str, arg: String| Command::new(cmd).arg(arg).arg(&file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        let v = vol as u32;
        self.child = run("paplay", format!("--volume={}", v * 65536 / 100)).or_else(|| run("pw-play", format!("--volume={:.2}", v as f32 / 100.0))).map(|c| (c, mood));
        }
        self.last = Some(file);
    }
    /// Chamado a cada tick (20/s). `vol` 0..100; 0 para na hora (outros valores valem a partir da próxima faixa).
    pub fn tick(&mut self, mood: Mood, vol: u8) {
        if vol == 0 { self.stop(); self.wait = 100; return }
        let menu = mood == Mood::Menu;
        if menu != self.menu {   // entrou ou saiu de um mundo: corta a faixa e encurta a espera
            self.menu = menu; self.stop();
            self.wait = self.rand(0, gap(mood).0 / 2);
        }
        #[cfg(target_arch = "wasm32")] { if unsafe { js_music_playing() } != 0 { return } }
        if let Some((c, m)) = &mut self.child {
            if matches!(c.try_wait(), Ok(None)) { return }
            let m = *m; self.child = None;
            let (lo, hi) = gap(m); self.wait = self.rand(lo, hi);
        }
        if self.wait > 0 { self.wait -= 1; return }
        self.start(mood, vol);
        if self.child.is_none() { self.wait = gap(mood).1 }
    }
}
impl Drop for Music { fn drop(&mut self) { self.stop() } }

#[cfg(test)]
mod testes {
    #[test] fn ha_musica_na_pasta() {
        let v = super::tracks(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/music"));
        assert!(v.len() >= 5, "{v:?}");
    }
}
