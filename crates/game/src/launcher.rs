//! Launcher inicial: Início (logo, atualizar, JOGAR) e Skins (nick e skin), no estilo dos menus do jogo.
use crate::hud::{put_text, quad, ring};
use crate::{edit::Field, files, menu, skin, Game};
use rc_gfx::Batch;
use rc_platform::{keys, Event};
use std::sync::Mutex;

/// Chamado pelo botão Atualizar (o cliente registra a busca de releases).
pub static CHECK: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
enum Act { Home, Skins, Play, Update, Save, Wear(usize), More, Add, Remove }
struct Card { name: String, png: Option<Vec<u8>>, skin: skin::Skin, path: Option<std::path::PathBuf> }
#[derive(Default)]
struct Ui { skins: bool, nick: Field, msg: String, cards: Vec<Card>, page: usize, on: usize, /// `clock` em que o JOGAR foi apertado
    start: Option<f32> }
static UI: Mutex<Ui> = Mutex::new(Ui { skins: false, nick: Field::new(), msg: String::new(), cards: Vec::new(), page: 0, on: 0, start: None });
const PER: usize = 4;
/// Duração do carregamento entre o launcher e o jogo (s).
const LOAD: f32 = 2.0;

/// Copia o PNG para `skins/` sem sobrescrever outro.
fn import(from: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let png = std::fs::read(from).map_err(|e| e.to_string())?;
    if skin::Skin::from_png(&png).is_none() { return Err("A skin precisa ser um PNG 64x64 ou 64x32".into()) }
    std::fs::create_dir_all("skins").map_err(|e| e.to_string())?;
    let stem = from.file_stem().unwrap_or_default().to_string_lossy();
    let to = (0..100).map(|n| std::path::PathBuf::from(if n == 0 { format!("skins/{stem}.png") } else { format!("skins/{stem}-{n}.png") }))
        .find(|p| !p.exists() || std::fs::read(p).is_ok_and(|d| d == png)).ok_or("Há skins demais com esse nome")?;
    std::fs::write(&to, png).map_err(|e| e.to_string())?;
    Ok(to)
}

/// Veste o cartão `i`. O `skin.txt` do `/skin` sai junto, senão os outros jogadores veriam a antiga.
fn wear(u: &mut Ui, i: usize) {
    let Some(c) = u.cards.get(i) else { return };
    let done = match &c.png { Some(png) => skin::wear(png), None => skin::reset() };
    match done { Ok(()) => { let _ = std::fs::remove_file("skin.txt"); u.on = i; u.msg = "Skin aplicada.".into() } Err(e) => u.msg = e.to_string() }
}

pub(crate) fn editing() -> bool { UI.lock().unwrap().skins }

/// Padrão + PNGs de `skins/` e `assets/skins/`.
fn cards() -> (Vec<Card>, usize) {
    let mut out = vec![Card { name: "Padrão".into(), png: None, skin: skin::default_skin(), path: None }];
    let worn = std::fs::read("skin.png").ok();
    let mut paths: Vec<_> = ["skins", "assets/skins"].iter().filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|d| d.flatten()).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png") && p.file_stem().is_some_and(|n| n != "padrao")).collect();
    paths.sort();
    for p in paths {
        let Ok(png) = std::fs::read(&p) else { continue };
        let Some(skin) = skin::Skin::from_png(&png) else { continue };
        out.push(Card { name: p.file_stem().unwrap_or_default().to_string_lossy().chars().take(12).collect(), png: Some(png), skin, path: Some(p) });
    }
    let on = worn.as_ref().map_or(0, |w| out.iter().position(|c| c.png.as_ref() == Some(w)).unwrap_or(usize::MAX));
    (out, on)
}

/// Botões (retângulo em pixels, rótulo, ação); o mesmo para desenhar e clicar.
fn layout(u: &Ui, w: f32, h: f32) -> Vec<([f32; 4], String, Act)> {
    let s = menu::scale(h as u32);
    let r = |x: f32, y: f32, bw: f32, bh: f32| [x, y, bw * s, bh * s];
    let mut v = vec![
        (r(4.0 * s, 6.0 * s, 68.0, 20.0), "Início".into(), Act::Home),
        (r(4.0 * s, 30.0 * s, 68.0, 20.0), "Skins".into(), Act::Skins),
        (r(4.0 * s, h - 24.0 * s, 68.0, 20.0), crate::social::my_nick(), Act::Skins),
        (r(w - 110.0 * s, h - 29.0 * s, 104.0, 24.0), "JOGAR".into(), Act::Play),
        (r(w - 184.0 * s, h - 29.0 * s, 70.0, 24.0), "Atualizar".into(), Act::Update),
    ];
    if u.skins {
        v.push((r(84.0 * s + 134.0 * s, 8.0 * s, 70.0, 20.0), "Salvar nick".into(), Act::Save));
        let cw = ((w - 84.0 * s) / s / PER as f32 - 6.0).min(70.0);
        for (k, i) in (u.page * PER..u.cards.len().min((u.page + 1) * PER)).enumerate() {
            v.push((r(84.0 * s + k as f32 * (cw + 6.0) * s, 48.0 * s, cw, 120.0), u.cards[i].name.clone(), Act::Wear(i)));
        }
        v.push((r(84.0 * s, 174.0 * s, 70.0, 18.0), "Adicionar".into(), Act::Add));
        // só as que estão em `skins/` podem sair
        if u.cards.get(u.on).and_then(|c| c.path.as_ref()).is_some_and(|p| p.starts_with("skins")) { v.push((r(158.0 * s, 174.0 * s, 70.0, 18.0), "Remover".into(), Act::Remove)) }
        if u.cards.len() > PER { v.push((r(232.0 * s, 174.0 * s, 50.0, 18.0), "Mais".into(), Act::More)) }
    }
    v
}

/// Frente do boneco, pixel a pixel (camada base e externa).
fn doll(b: &mut Batch, k: &skin::Skin, x: f32, y: f32, px: f32) {
    let parts = [(&skin::HEAD, 4, 0), (&skin::TORSO, 4, 8), (&skin::ARM_R, 0, 8), (&skin::ARM_L, 12, 8), (&skin::LEG_R, 4, 20), (&skin::LEG_L, 8, 20)];
    for (p, ox, oy) in parts {
        for uv in [p.uv, p.over] {
            let [w, h, d] = p.size.map(|v| v as usize);
            for j in 0..h { for i in 0..w {
                let c = k.pixel(uv[0] as usize + d + i, uv[1] as usize + d + j);
                if c & 255 < 128 { continue }
                let (ax, ay) = (x + (ox + i) as f32 * px, y + (oy + j) as f32 * px);
                quad(b, ax, ay, ax + px, ay + px, c | 255);
            } }
        }
    }
}

pub(crate) fn draw(b: &mut Batch, w: u32, h: u32, cur: (f32, f32), t: f32) {
    let u = UI.lock().unwrap();
    let (w, h) = (w as f32, h as f32);
    let s = menu::scale(h as u32);
    crate::title::background(b, w, h, s, t, false);
    if let Some(t0) = u.start {   // carregamento: logo, barra em blocos e porcentagem
        let k = ((t - t0) / LOAD).clamp(0.0, 1.0);
        crate::title::logo(b, w / 2.0, h * 0.28, (w * 0.7).min(230.0 * s));
        let (x, y) = (w / 2.0 - 82.0 * s, h * 0.66);
        ring(b, x, y, 164.0 * s, 12.0 * s, s, 0xC8C8C8FF);
        for i in 0..(k * 40.0) as usize {   // blocos com brilho correndo
            let glow = (i + 40 - (t * 30.0) as usize % 40) % 40 < 5;
            let bx = x + (2.0 + i as f32 * 4.0) * s;
            quad(b, bx, y + 2.0 * s, bx + 3.0 * s, y + 10.0 * s, if glow { 0x6FBF4FFF } else { 0x3C8527FF });
        }
        let text = format!("Carregando{} {}%", ".".repeat((t * 3.0) as usize % 4), (k * 100.0) as u32);
        put_text(b, ((w - crate::font::width(&text) * s) / 2.0).round(), y + 20.0 * s, s, &text, 0xD8D8E0FF);
        return;
    }
    quad(b, 0.0, 0.0, 76.0 * s, h, 0x00000090);
    quad(b, 76.0 * s, h - 34.0 * s, w, h, 0x00000090);
    quad(b, 76.0 * s, 0.0, 77.0 * s, h, 0xFFFFFF28);
    quad(b, 77.0 * s, h - 34.0 * s, w, h - 33.0 * s, 0xFFFFFF28);
    put_text(b, 84.0 * s, h - 27.0 * s, s, "Rustcraft", 0xD8D8E0FF);
    put_text(b, 84.0 * s, h - 15.0 * s, s, &format!("Versão {}", option_env!("RC_VERSION").unwrap_or("dev")), 0xA0A0A0FF);
    if u.skins {
        ring(b, 84.0 * s, 8.0 * s, 128.0 * s, 20.0 * s, s, 0x999999FF);
        quad(b, 85.0 * s, 9.0 * s, 211.0 * s, 27.0 * s, 0x000000FF);
        u.nick.draw(b, 90.0 * s, 14.0 * s, s, 118.0 * s, 0xFFFFFFFF, t.fract() < 0.5);
        put_text(b, 84.0 * s, 34.0 * s, s, &u.msg, 0xFFD84AFF);
    } else {
        let lw = (w - 100.0 * s).min(230.0 * s);
        crate::title::logo(b, (w + 76.0 * s) / 2.0, h * 0.32, lw);
        if let Some(n) = crate::NOTICE.lock().ok().and_then(|n| n.clone()).or_else(|| (!u.msg.is_empty()).then(|| u.msg.clone())) {
            put_text(b, 84.0 * s, h - 46.0 * s, s, &n, 0xFFD84AFF);
        }
    }
    for ([x, y, bw, bh], label, act) in layout(&u, w, h) {
        let hov = cur.0 >= x && cur.0 < x + bw && cur.1 >= y && cur.1 < y + bh;
        let on = match act { Act::Home => !u.skins, Act::Skins => u.skins && label == "Skins", Act::Wear(i) => i == u.on, _ => false };
        quad(b, x, y, x + bw, y + bh, if act == Act::Play { 0x3C8527FF } else { 0x00000090 });
        if hov || on { quad(b, x, y, x + bw, y + bh, 0xFFFFFF18) }
        ring(b, x, y, bw, bh, s, if hov || on || act == Act::Play { 0xC8C8C8FF } else { 0xFFFFFF28 });
        let tx = (x + (bw - crate::font::width(&label) * s) / 2.0).round();
        if let Act::Wear(i) = act {
            put_text(b, tx, (y + 5.0 * s).round(), s, &label, 0xD8D8E0FF);
            let px = ((bw - 8.0 * s) / 16.0).min(3.0 * s);
            doll(b, &u.cards[i].skin, x + (bw - 16.0 * px) / 2.0, y + 20.0 * s, px);
        } else {
            put_text(b, tx, (y + bh / 2.0 - 4.0 * s).round(), s, &label, if hov { 0xFFFFFFFF } else { 0xD8D8E0FF });
        }
        if act == Act::Play && hov {   // setas de seleção
            let d = if t.fract() < 0.5 { 9.0 } else { 12.0 } * s;
            put_text(b, x + d, y + bh / 2.0 - 4.0 * s, s, ">", 0xFFFFFFFF);
            put_text(b, x + bw - d - 5.0 * s, y + bh / 2.0 - 4.0 * s, s, "<", 0xFFFFFFFF);
        }
    }
}

impl Game {
    pub(crate) fn open_launcher(&mut self) {
        *UI.lock().unwrap() = Ui::default();
        files::close(menu::LAUNCHER);
        self.menu = menu::LAUNCHER;
    }
    /// Uma vez por volta do laço: fim do carregamento.
    pub(crate) fn launcher_tick(&mut self) {
        if self.menu != menu::LAUNCHER { return }
        let mut u = UI.lock().unwrap();
        if u.start.is_some_and(|t0| self.clock - t0 >= LOAD) { u.start = None; self.menu = menu::MAIN; return }
    }
    /// Arquivos vindos do gerenciador (vazio = cancelou; a lista é relida porque pode ter havido exclusão).
    pub(crate) fn launcher_picked(&mut self, got: Vec<std::path::PathBuf>) {
        let mut u = UI.lock().unwrap();
        u.msg.clear();
        let (mut last, mut err) = (None, None);
        for p in got { match import(&p) { Ok(to) => last = Some(to), Err(e) => err = Some(e) } }
        (u.cards, u.on) = cards();
        u.page = 0;
        if let Some(i) = last.and_then(|to| u.cards.iter().position(|c| c.path.as_ref() == Some(&to))) { u.page = i / PER; wear(&mut u, i) }
        if let Some(e) = err { u.msg = e }
    }
    pub(crate) fn launcher_input(&mut self, e: Event) {
        if UI.lock().unwrap().start.is_some() && !matches!(e, Event::Resize { .. }) { return }
        match e {
            Event::MouseMove { dx, dy } => self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)),
            Event::MousePos { x, y } => self.cur = (x, y),
            Event::Resize { w, h } => self.size = (w, h),
            Event::Key { code: keys::ENTER, down: true } => { let skins = editing(); self.launcher_act(if skins { Act::Save } else { Act::Play }) }
            Event::Char(_) | Event::Key { down: true, .. } => { let (sh, ct) = (self.keys[16], self.keys[17]); let mut u = UI.lock().unwrap(); if u.skins { u.nick.input(e, sh, ct, 16, |c| c.is_alphanumeric() || c == '_'); } }
            Event::Button { btn: 0, down: true } => {
                let (x, y) = self.cur;
                let hit = layout(&UI.lock().unwrap(), self.size.0 as f32, self.size.1 as f32).into_iter().find(|([a, b, w, h], ..)| x >= *a && x < a + w && y >= *b && y < b + h);
                if let Some((_, _, act)) = hit { if let Some(s) = &self.sounds { s.click() } self.launcher_act(act) }
            }
            _ => {}
        }
    }
    fn launcher_act(&mut self, act: Act) {
        let mut u = UI.lock().unwrap();
        match act {
            Act::Home => { u.skins = false; u.msg.clear() }
            Act::Skins => { (u.cards, u.on) = cards(); u.page = 0; u.nick.set(crate::social::my_nick()); u.msg.clear(); u.skins = true }
            Act::Play => { u.skins = false; u.start = Some(self.clock) }
            Act::Update => {
                u.skins = false;
                u.msg = match CHECK.get() { Some(f) if option_env!("RC_VERSION").is_some() => { f(); "Buscando atualizações...".into() } _ => "Atualização só nas versões publicadas".into() };
            }
            Act::Save => {
                if u.nick.chars().count() < 3 { u.msg = "Use de 3 a 16 letras, números ou _".into() }
                else if std::fs::write("nick.txt", &*u.nick).is_ok() { self.nick = u.nick.to_string(); u.msg = "Nick salvo.".into() }
                else { u.msg = "Não deu para salvar o nick".into() }
            }
            Act::Wear(i) => wear(&mut u, i),
            Act::Add => files::open(menu::LAUNCHER, files::SKINS),
            Act::Remove => {
                let Some(p) = u.cards.get(u.on).and_then(|c| c.path.clone()) else { return };
                match std::fs::rename(&p, p.with_extension("png.removida")) {
                    Ok(()) => { (u.cards, u.on) = cards(); u.page = 0; wear(&mut u, 0); u.msg = "Skin removida.".into() }
                    Err(e) => u.msg = e.to_string(),
                }
            }
            Act::More => u.page = (u.page + 1) % u.cards.len().div_ceil(PER).max(1),
        }
    }
}
