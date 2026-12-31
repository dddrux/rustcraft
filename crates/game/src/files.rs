//! Gerenciador de arquivos embutido (skins no launcher e vídeos no Telão).
//! Setas movem, Shift estende, Ctrl+A marca tudo, Ctrl+Del manda para `.lixeira/`, Enter abre, Backspace sobe.
use crate::hud::{put_text, quad, ring};
use crate::{menu, Game};
use rc_gfx::Batch;
use rc_platform::{keys, Event};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(crate) const SKINS: &[&str] = &["png"];
pub(crate) const VIDEOS: &[&str] = &["mp4", "mkv", "webm", "avi", "mov", "m4v", "mp3", "ogg"];
const ROWS: usize = 11;

struct Item { name: String, path: PathBuf, dir: bool }
struct Browser { owner: u8, exts: &'static [&'static str], dir: PathBuf, items: Vec<Item>, cur: usize, anchor: usize, marked: BTreeSet<usize>, scroll: usize, confirm: bool, msg: String }
static STATE: Mutex<Option<Browser>> = Mutex::new(None);

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
        .unwrap_or_else(|| if cfg!(target_os = "android") { "/sdcard".into() } else { game_dir() })
}
fn game_dir() -> PathBuf { std::env::current_dir().unwrap_or_else(|_| ".".into()) }

impl Browser {
    /// Lista `dir` (vazio = unidades do Windows).
    fn go(&mut self, dir: PathBuf) {
        let mut items: Vec<Item> = if dir.as_os_str().is_empty() {
            (b'A'..=b'Z').map(|l| format!("{}:\\", l as char)).filter(|d| Path::new(d).exists()).map(|d| Item { path: d.clone().into(), name: d, dir: true }).collect()
        } else {
            match std::fs::read_dir(&dir) {
                Ok(rd) => rd.flatten().filter_map(|e| {
                    let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                    let is_dir = path.is_dir();
                    let ext = path.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                    (!name.starts_with('.') && (is_dir || self.exts.contains(&ext.as_str()))).then_some(Item { name, path, dir: is_dir })
                }).collect(),
                Err(e) => { self.msg = format!("Não deu para abrir: {}", e.kind()); return }
            }
        };
        items.sort_by_key(|i| (!i.dir, i.name.to_lowercase()));
        (self.dir, self.items, self.msg) = (dir, items, String::new());
        self.select(0, false);
        self.scroll = 0;
    }
    fn up(&mut self) {
        let from = self.dir.clone();
        match self.dir.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(p) => self.go(p.into()),
            None if cfg!(windows) => self.go(PathBuf::new()),
            None => return,
        }
        if let Some(i) = self.items.iter().position(|x| x.path == from) { self.select(i, false) }
    }
    /// Move o cursor para `i`; com `extend` marca do ponto de partida até ele.
    fn select(&mut self, i: usize, extend: bool) {
        self.confirm = false;
        self.cur = i.min(self.items.len().saturating_sub(1));
        if !extend { self.anchor = self.cur }
        self.marked = if self.items.is_empty() { BTreeSet::new() } else { (self.anchor.min(self.cur)..=self.anchor.max(self.cur)).collect() };
        self.scroll = self.scroll.min(self.cur).max((self.cur + 1).saturating_sub(ROWS));
    }
    fn all(&mut self) { self.confirm = false; self.marked = (0..self.items.len()).filter(|&i| !self.items[i].dir).collect() }
    fn files(&self) -> Vec<PathBuf> { self.marked.iter().filter_map(|&i| self.items.get(i)).filter(|i| !i.dir).map(|i| i.path.clone()).collect() }
    /// Enter/Abrir: entra na pasta ou devolve os arquivos marcados.
    fn open(&mut self) -> Option<Vec<PathBuf>> {
        if let Some(i) = self.items.get(self.cur).filter(|i| i.dir && self.marked.len() < 2) { let p = i.path.clone(); self.go(p); return None }
        Some(self.files()).filter(|f| !f.is_empty())
    }
    /// Primeiro pede confirmação; depois move para `.lixeira/` da própria pasta (só arquivos).
    fn delete(&mut self) {
        let files = self.files();
        if files.is_empty() { self.msg = "Marque arquivos para apagar (pastas não)".into(); return }
        if !self.confirm { self.confirm = true; self.msg = format!("Apagar {} arquivo(s)? Repita Ctrl+Del", files.len()); return }
        let bin = self.dir.join(".lixeira");
        let mut done = 0;
        if std::fs::create_dir_all(&bin).is_ok() {
            for f in &files {
                let name = f.file_name().unwrap_or_default().to_string_lossy();
                let to = (0..1000).map(|n| bin.join(if n == 0 { name.to_string() } else { format!("{n}-{name}") })).find(|p| !p.exists());
                if to.is_some_and(|to| std::fs::rename(f, to).is_ok()) { done += 1 }
            }
        }
        let at = self.cur;
        self.go(self.dir.clone());
        self.select(at, false);
        self.msg = format!("{done} de {} movido(s) para .lixeira", files.len());
    }
}

pub(crate) fn open(owner: u8, exts: &'static [&'static str]) {
    let mut b = Browser { owner, exts, dir: PathBuf::new(), items: Vec::new(), cur: 0, anchor: 0, marked: BTreeSet::new(), scroll: 0, confirm: false, msg: String::new() };
    // vídeos começam na pasta de vídeos do usuário, se houver
    let start = ["Vídeos", "Videos"].iter().map(|d| home().join(d)).find(|p| exts == VIDEOS && p.is_dir()).unwrap_or_else(home);
    b.go(start);
    if b.dir.as_os_str().is_empty() { b.go(game_dir()) }
    *STATE.lock().unwrap() = Some(b);
}
pub(crate) fn active(menu: u8) -> bool { STATE.lock().unwrap().as_ref().is_some_and(|b| b.owner == menu) }
/// Fecha (ESC); devolve se estava aberto nesta tela.
pub(crate) fn close(menu: u8) -> bool { let on = active(menu); if on { *STATE.lock().unwrap() = None } on }

#[derive(Clone, Copy, PartialEq)]
enum Act { Up, Home, Game, Open, All, Delete, Cancel, Row(usize) }

/// Painel lógico 300x232 centralizado: (retângulo, rótulo, ação), o mesmo para desenhar e clicar.
fn layout(b: &Browser, w: f32, h: f32) -> (f32, f32, f32, Vec<([f32; 4], &'static str, Act)>) {
    let s = menu::scale(h as u32);
    let (ox, oy) = (((w - 300.0 * s) / 2.0).round(), ((h - 232.0 * s) / 2.0).round());
    let r = |x: f32, y: f32, bw: f32, bh: f32| [ox + x * s, oy + y * s, bw * s, bh * s];
    let mut v = vec![(r(4.0, 4.0, 50.0, 16.0), "Subir", Act::Up), (r(58.0, 4.0, 50.0, 16.0), "Pessoal", Act::Home), (r(112.0, 4.0, 50.0, 16.0), "Jogo", Act::Game),
        (r(4.0, 210.0, 70.0, 18.0), "Abrir", Act::Open), (r(78.0, 210.0, 70.0, 18.0), "Marcar tudo", Act::All), (r(152.0, 210.0, 70.0, 18.0), "Apagar", Act::Delete), (r(226.0, 210.0, 70.0, 18.0), "Cancelar", Act::Cancel)];
    for (k, i) in (b.scroll..b.items.len().min(b.scroll + ROWS)).enumerate() { v.push((r(4.0, 36.0 + k as f32 * 14.0, 292.0, 14.0), "", Act::Row(i))) }
    (ox, oy, s, v)
}

pub(crate) fn draw(out: &mut Batch, w: u32, h: u32, cur: (f32, f32)) {
    let state = STATE.lock().unwrap();
    let Some(b) = state.as_ref() else { return };
    let (ox, oy, s, items) = layout(b, w as f32, h as f32);
    quad(out, ox, oy, ox + 300.0 * s, oy + 232.0 * s, 0x101018F0);
    ring(out, ox, oy, 300.0 * s, 232.0 * s, s, 0xFFFFFF50);
    // caminho: mostra o fim quando não cabe
    let mut path = if b.dir.as_os_str().is_empty() { "Unidades".into() } else { b.dir.display().to_string() };
    while crate::font::width(&path) > 288.0 { path.remove(0); }
    put_text(out, ox + 6.0 * s, oy + 25.0 * s, s, &path, 0x8FA8FFFF);
    if b.items.is_empty() { put_text(out, ox + 6.0 * s, oy + 40.0 * s, s, "Nada para mostrar aqui", 0xA0A0A0FF) }
    put_text(out, ox + 6.0 * s, oy + 196.0 * s, s, if b.msg.is_empty() { "Shift+setas marca, Ctrl+A tudo, Ctrl+Del apaga" } else { &b.msg }, if b.msg.is_empty() { 0x808090FF } else { 0xFFD84AFF });
    for ([x, y, bw, bh], label, act) in items {
        let hov = cur.0 >= x && cur.0 < x + bw && cur.1 >= y && cur.1 < y + bh;
        if let Act::Row(i) = act {
            let it = &b.items[i];
            if b.marked.contains(&i) { quad(out, x, y, x + bw, y + bh, 0x3D6BE0FF) } else if hov { quad(out, x, y, x + bw, y + bh, 0xFFFFFF18) }
            if i == b.cur { ring(out, x, y, bw, bh, s, 0xFFFFFF80) }
            let mut name = if it.dir { format!("{}/", it.name.trim_end_matches(['/', '\\'])) } else { it.name.clone() };
            if crate::font::width(&name) > 282.0 { while crate::font::width(&name) > 270.0 { name.pop(); } name.push_str("...") }
            put_text(out, x + 3.0 * s, y + 3.0 * s, s, &name, if it.dir { 0xFFE08AFF } else { 0xFFFFFFFF });
        } else {
            quad(out, x, y, x + bw, y + bh, if hov { 0xFFFFFF28 } else { 0x00000090 });
            ring(out, x, y, bw, bh, s, if hov { 0xC8C8C8FF } else { 0xFFFFFF30 });
            put_text(out, (x + (bw - crate::font::width(label) * s) / 2.0).round(), (y + bh / 2.0 - 4.0 * s).round(), s, label, 0xE0E0E8FF);
        }
    }
}

impl Game {
    pub(crate) fn files_input(&mut self, e: Event) {
        let (shift, ctrl) = (self.keys[keys::SHIFT as usize], self.keys[keys::CTRL as usize]);
        match e {
            Event::MouseMove { dx, dy } => self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)),
            Event::MousePos { x, y } => self.cur = (x, y),
            Event::Resize { w, h } => self.size = (w, h),
            _ => {}
        }
        let mut state = STATE.lock().unwrap();
        let Some(b) = state.as_mut() else { return };
        let mut chosen = None;
        let mut cancel = false;
        match e {
            Event::Scroll(d) => b.scroll = (b.scroll as i32 - d).clamp(0, b.items.len().saturating_sub(ROWS) as i32) as usize,
            Event::Key { code, down: true } => match code {
                keys::UP | keys::LEFT => b.select(b.cur.saturating_sub(1), shift),
                keys::DOWN | keys::RIGHT => b.select(b.cur + 1, shift),
                keys::HOME => b.select(0, shift),
                keys::END => b.select(usize::MAX, shift),
                keys::ENTER => chosen = b.open(),
                keys::BACKSPACE => b.up(),
                keys::DELETE if ctrl => b.delete(),
                65 if ctrl => b.all(),
                _ => {}
            },
            Event::Button { btn: 0, down: true } => {
                let (x, y) = self.cur;
                let hit = layout(b, self.size.0 as f32, self.size.1 as f32).3.into_iter().find(|([a, c, w, h], ..)| x >= *a && x < a + w && y >= *c && y < c + h);
                let Some((_, _, act)) = hit else { return };
                if let Some(s) = &self.sounds { s.click() }
                match act {
                    Act::Up => b.up(),
                    Act::Home => b.go(home()),
                    Act::Game => b.go(game_dir()),
                    Act::Open => chosen = b.open(),
                    Act::All => b.all(),
                    Act::Delete => b.delete(),
                    Act::Cancel => cancel = true,
                    Act::Row(i) if ctrl => { b.cur = i; b.anchor = i; b.confirm = false; if !b.marked.remove(&i) { b.marked.insert(i); } }
                    Act::Row(i) if shift => b.select(i, true),
                    Act::Row(i) if i == b.cur && b.marked.len() == 1 && b.marked.contains(&i) => chosen = b.open(),   // 2º clique abre
                    Act::Row(i) => b.select(i, false),
                }
            }
            _ => {}
        }
        if chosen.is_none() && !cancel { return }
        *state = None;
        drop(state);
        match (self.menu, chosen) {
            (menu::LAUNCHER, got) => self.launcher_picked(got.unwrap_or_default()),
            (menu::TV, Some(f)) => self.telao_play(f[0].to_string_lossy().into_owned()),
            (menu::TV, None) => self.menu = 0,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marca_e_apaga_na_lixeira() {
        let dir = std::env::temp_dir().join(format!("rc-files-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for f in ["a.png", "b.png", "c.txt"] { std::fs::write(dir.join(f), "x").unwrap() }
        let mut b = Browser { owner: 0, exts: SKINS, dir: PathBuf::new(), items: Vec::new(), cur: 0, anchor: 0, marked: BTreeSet::new(), scroll: 0, confirm: false, msg: String::new() };
        b.go(dir.clone());
        assert_eq!(b.items.len(), 3);   // pasta + 2 PNG
        b.select(1, false);
        b.select(2, true);
        assert_eq!(b.files().len(), 2);
        b.all();
        assert_eq!(b.marked.len(), 2);
        b.delete();
        assert!(dir.join("a.png").exists());   // só pediu confirmação
        b.delete();
        assert!(!dir.join("a.png").exists() && dir.join(".lixeira/b.png").exists() && dir.join("c.txt").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
