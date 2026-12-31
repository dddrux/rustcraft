//! Campo de texto com cursor e seleção: setas, Home/End, Shift seleciona, Ctrl pula palavra,
//! Ctrl+A/C/X/V, Backspace/Delete. Usado por todos os campos do jogo.
use crate::hud::{put_text, quad};
use rc_gfx::Batch;
use rc_platform::{keys, Event};
use std::sync::Mutex;

/// Área de transferência interna (só dentro do jogo).
static CLIP: Mutex<String> = Mutex::new(String::new());
pub(crate) fn clipboard() -> String { CLIP.lock().unwrap().clone() }

#[derive(Default, Clone)]
pub struct Field { text: String, cur: usize, anchor: Option<usize> }
impl std::ops::Deref for Field { type Target = str; fn deref(&self) -> &str { &self.text } }
impl std::fmt::Display for Field { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.text) } }

impl Field {
    pub const fn new() -> Self { Field { text: String::new(), cur: 0, anchor: None } }
    pub fn set(&mut self, t: impl Into<String>) { self.text = t.into(); self.cur = self.len_chars(); self.anchor = None }
    pub fn clear(&mut self) { self.set("") }
    fn len_chars(&self) -> usize { self.text.chars().count() }
    fn at(&self, i: usize) -> usize { self.text.char_indices().nth(i).map_or(self.text.len(), |x| x.0) }
    /// Trecho selecionado (em caracteres), se houver.
    pub fn selection(&self) -> Option<(usize, usize)> { self.anchor.filter(|&a| a != self.cur).map(|a| (a.min(self.cur), a.max(self.cur))) }
    fn remove(&mut self, a: usize, b: usize) { let r = self.at(a)..self.at(b); self.text.replace_range(r, ""); self.cur = a; self.anchor = None }
    /// Apaga a seleção; devolve se havia uma.
    fn cut(&mut self) -> bool { match self.selection() { Some((a, b)) => { self.remove(a, b); true } None => false } }
    /// Próxima fronteira de palavra para a esquerda (`-1`) ou direita.
    fn word(&self, dir: i32) -> usize {
        let c: Vec<char> = self.text.chars().collect();
        let mut i = self.cur;
        let peek = |i: usize| if dir < 0 { i.checked_sub(1).map(|j| c[j]) } else { c.get(i).copied() };
        for space in [dir < 0, dir > 0] { while peek(i).is_some_and(|x| x.is_whitespace() == space) { i = (i as i32 + dir) as usize } }
        i
    }
    pub fn insert(&mut self, s: &str, max: usize) {
        self.cut();
        let room = max.saturating_sub(self.len_chars());
        let s: String = s.chars().filter(|c| !c.is_control()).take(room).collect();
        let p = self.at(self.cur);
        self.text.insert_str(p, &s);
        self.cur += s.chars().count();
        self.anchor = None;
    }
    /// Aplica o evento; `ok` filtra os caracteres aceitos. `true` = o evento era de edição.
    pub fn input(&mut self, e: Event, shift: bool, ctrl: bool, max: usize, ok: impl Fn(char) -> bool) -> bool {
        self.cur = self.cur.min(self.len_chars());
        let n = self.len_chars();
        let code = match e {
            Event::Char(c) => { if !ctrl && ok(c) { self.insert(c.encode_utf8(&mut [0; 4]), max) } return true }
            Event::Key { code, down: true } => code,
            _ => return false,
        };
        match code {
            keys::LEFT | keys::RIGHT | keys::HOME | keys::END => {
                let sel = self.selection();
                let to = match code {
                    keys::HOME => 0,
                    keys::END => n,
                    keys::LEFT if ctrl => self.word(-1),
                    keys::RIGHT if ctrl => self.word(1),
                    keys::LEFT => match sel { Some((a, _)) if !shift => a, _ => self.cur.saturating_sub(1) },
                    _ => match sel { Some((_, b)) if !shift => b, _ => (self.cur + 1).min(n) },
                };
                self.anchor = shift.then(|| self.anchor.unwrap_or(self.cur));
                self.cur = to;
            }
            keys::BACKSPACE => if !self.cut() && self.cur > 0 { let a = if ctrl { self.word(-1) } else { self.cur - 1 }; self.remove(a, self.cur) },
            keys::DELETE => if !self.cut() {
                if self.cur < n { let b = if ctrl { self.word(1) } else { self.cur + 1 }; self.remove(self.cur, b) }
                else if ctrl && n > 0 { self.remove(self.word(-1), n) }   // no fim do texto, Ctrl+Del apaga a palavra anterior
            },
            65 if ctrl => { self.anchor = Some(0); self.cur = n }
            67 | 88 if ctrl => if let Some((a, b)) = self.selection() {
                *CLIP.lock().unwrap() = self.text[self.at(a)..self.at(b)].into();
                if code == 88 { self.remove(a, b) }
            },
            86 if ctrl => { let t: String = clipboard().chars().filter(|&c| ok(c)).collect(); self.insert(&t, max) }
            _ => return false,
        }
        true
    }
    /// Desenha o texto com seleção e cursor, rolando para o cursor caber em `room` pixels.
    pub fn draw(&self, b: &mut Batch, x: f32, y: f32, s: f32, room: f32, col: u32, caret: bool) {
        let c: Vec<char> = self.text.chars().collect();
        let cur = self.cur.min(c.len());
        let adv = |a: usize, z: usize| if z > a { (crate::font::width(&c[a..z].iter().collect::<String>()) + 1.0) * s } else { 0.0 };
        let mut first = 0;
        while first < cur && adv(first, cur) > room - 2.0 * s { first += 1 }
        let mut last = cur;
        while last < c.len() && adv(first, last + 1) <= room { last += 1 }
        if let Some((a, z)) = self.selection() {
            let (a, z) = (a.clamp(first, last), z.clamp(first, last));
            if z > a { quad(b, x + adv(first, a) - s, y - s, x + adv(first, z), y + 9.0 * s, 0x3D6BE0FF) }
        }
        put_text(b, x, y, s, &c[first..last].iter().collect::<String>(), col);
        if caret { let cx = x + adv(first, cur) - s; quad(b, cx, y - s, cx + s, y + 9.0 * s, 0xFFFFFFFF) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(f: &mut Field, code: u32, shift: bool, ctrl: bool) { f.input(Event::Key { code, down: true }, shift, ctrl, 99, |_| true); }
    #[test]
    fn selecao_e_apagar() {
        let mut f = Field::new();
        f.set("olá mundo bom");
        key(&mut f, keys::LEFT, true, false);
        key(&mut f, keys::LEFT, true, false);
        assert_eq!(f.selection(), Some((11, 13)));
        key(&mut f, keys::DELETE, false, true);
        assert_eq!(&*f, "olá mundo b");
        key(&mut f, keys::DELETE, false, true);   // fim do texto: palavra anterior
        assert_eq!(&*f, "olá mundo ");
        key(&mut f, keys::HOME, false, false);
        key(&mut f, keys::DELETE, false, true);
        assert_eq!(&*f, "mundo ");
        key(&mut f, 65, false, true);
        f.input(Event::Char('x'), false, false, 99, |_| true);
        assert_eq!(&*f, "x");
        key(&mut f, 65, false, true);
        key(&mut f, keys::BACKSPACE, false, false);
        assert_eq!(&*f, "");
    }
}
