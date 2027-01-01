//! Launcher: Início (logo, atualizar, JOGAR), Skins (nick e skin), Mods e Novidades (notas de atualização).
//! Dois modos: dentro do jogo (celular, console) ou em janela própria (Windows/Linux, `SPAWN` registrado),
//! em que o JOGAR abre o jogo em outro processo e só este modo tem as animações.
use crate::hud::{pq, put_text, quad, ring};
use crate::{edit::Field, files, menu, skin, Game};
use rc_gfx::Batch;
use rc_platform::{keys, Event};
use std::{process::Child, sync::{atomic::AtomicBool, Mutex, OnceLock}};

/// Registrado pelo cliente no desktop: abre o jogo em outro processo (liga o launcher separado).
pub static SPAWN: OnceLock<fn() -> std::io::Result<Child>> = OnceLock::new();
/// Este processo é o jogo aberto pelo launcher: vai direto ao menu principal.
pub static DIRECT: AtomicBool = AtomicBool::new(false);
/// Notas de uma versão mais nova que a instalada: (versão, texto da release).
pub static NEWS: Mutex<Option<(u64, String)>> = Mutex::new(None);
/// Resultado da última busca de atualização (só o launcher mostra).
pub static STATUS: Mutex<Option<String>> = Mutex::new(None);
/// Notas desta versão, embutidas no binário (o `release.sh` publica o mesmo arquivo).
const NOTES: &str = include_str!("../../../NOTAS.md");
fn separate() -> bool { SPAWN.get().is_some() }

/// Chamado pelo botão Atualizar (o cliente registra a busca de releases).
pub static CHECK: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
enum Act { Home, Mods, Toggle(usize), Skins, News, Who, Play, Update, Save, Wear(usize), More, Add, Remove, Up, Down }
#[derive(Clone, Copy, PartialEq, Default)]
enum View { #[default] Home, Mods, Skins, News }
struct Card { name: String, png: Option<Vec<u8>>, skin: skin::Skin, path: Option<std::path::PathBuf> }
#[derive(Default)]
struct Ui { view: View, nick: Field, msg: String, cards: Vec<Card>, page: usize, on: usize, /// `clock` em que o JOGAR foi apertado
    start: Option<f32>,
    /// jogo aberto pelo launcher separado, e `clock` da última troca (abriu/fechou)
    child: Option<Child>, child_t: f32, scroll: usize,
    /// animações: quanto cada botão está realçado (0..1), relógios e o giro do boneco
    ease: Vec<(Act, f32)>, last_t: f32, born: Option<f32>, view_t: f32, pick_t: f32, held: bool, drag: Option<f32>, yaw: f32 }
static UI: Mutex<Ui> = Mutex::new(Ui { view: View::Home, nick: Field::new(), msg: String::new(), cards: Vec::new(), page: 0, on: 0, start: None,
    child: None, child_t: -9.0, scroll: 0, ease: Vec::new(), last_t: 0.0, born: None, view_t: -9.0, pick_t: -9.0, held: false, drag: None, yaw: 0.5 });
const PER: usize = 4;
/// Linhas de mods que cabem na tela e a primeira visível.
fn mod_rows(u: &Ui, h: f32, s: f32) -> (usize, usize) {
    let fit = (((h / s - 64.0) / 38.0) as usize).max(1);
    (fit, u.scroll.min(crate::mods::with(|m| m.len()).saturating_sub(fit)))
}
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

pub(crate) fn editing() -> bool { UI.lock().unwrap().view == View::Skins }
/// O jogo aberto por este launcher ainda está rodando?
pub(crate) fn running() -> bool { UI.lock().unwrap().child.is_some() }
/// Launcher parado atrás do jogo: pode desenhar devagar.
pub(crate) fn idle(clock: f32) -> bool { let u = UI.lock().unwrap(); u.child.is_some() && clock - u.child_t > 1.0 }

/// Quebra o texto em linhas de até `max` unidades da fonte.
fn wrap(text: &str, max: f32) -> Vec<String> {
    let mut out = vec![];
    for line in text.lines() {
        let line = line.trim_start_matches('#').trim_end();
        let mut cur = String::new();
        for word in line.split_whitespace() {
            let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && crate::font::width(&next) > max { out.push(std::mem::replace(&mut cur, word.to_string())) } else { cur = next }
        }
        out.push(cur);
    }
    out
}
/// Linhas do painel de novidades: a versão nova (se houver) e depois a instalada.
fn news(max: f32) -> Vec<String> {
    let mut text = String::new();
    if let Some((v, n)) = NEWS.lock().unwrap().as_ref() { text = format!("Nova versão {v}\n{}\n\nVersão instalada\n", n.trim()) }
    text.push_str(NOTES.trim());
    wrap(&text, max)
}
/// (largura em unidades, linhas visíveis) do painel de novidades.
fn panel(w: f32, h: f32, s: f32) -> (f32, usize) { (w / s - 96.0, (((h / s - 34.0) - 40.0) / 11.0).max(1.0) as usize) }
/// Primeira abertura depois de atualizar? Guarda a versão já vista em `versao.txt`.
fn updated() -> bool {
    let Some(v) = option_env!("RC_VERSION") else { return false };
    if std::fs::read_to_string("versao.txt").is_ok_and(|old| old.trim() == v) { return false }
    let _ = std::fs::write("versao.txt", v);
    true
}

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
        (r(4.0 * s, 54.0 * s, 68.0, 20.0), "Novidades".into(), Act::News),
        (r(4.0 * s, 78.0 * s, 68.0, 20.0), "Mods".into(), Act::Mods),
        (r(4.0 * s, h - 24.0 * s, 68.0, 20.0), crate::social::my_nick(), Act::Who),
        (r(w - 110.0 * s, h - 29.0 * s, 104.0, 24.0), if u.child.is_some() { "JOGANDO" } else { "JOGAR" }.into(), Act::Play),
        (r(w - 184.0 * s, h - 29.0 * s, 70.0, 24.0), "Atualizar".into(), Act::Update),
    ];
    if u.view == View::News {
        let (max, fit) = panel(w, h, s);
        let n = news(max).len();
        if u.scroll > 0 { v.push((r(w - 96.0 * s, 6.0 * s, 42.0, 16.0), "Subir".into(), Act::Up)) }
        if u.scroll + fit < n { v.push((r(w - 50.0 * s, 6.0 * s, 46.0, 16.0), "Descer".into(), Act::Down)) }
    }
    if u.view == View::Mods {
        let (fit, first) = mod_rows(u, h, s);
        let n = crate::mods::with(|m| {
            for (k, (i, md)) in m.iter().enumerate().skip(first).take(fit).enumerate() {
                v.push((r(w - 70.0 * s, (32.0 + 38.0 * k as f32) * s, 62.0, 20.0), if md.on { "Ligado" } else { "Desligado" }.into(), Act::Toggle(i)));
            }
            m.len()
        });
        if first > 0 { v.push((r(w - 96.0 * s, 6.0 * s, 42.0, 16.0), "Subir".into(), Act::Up)) }
        if first + fit < n { v.push((r(w - 50.0 * s, 6.0 * s, 46.0, 16.0), "Descer".into(), Act::Down)) }
    }
    if u.view == View::Skins {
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

/// Desloca e esmaece tudo o que foi desenhado desde o vértice `from`.
fn shift(b: &mut Batch, from: usize, dx: f32, dy: f32, alpha: f32) {
    for v in &mut b.vertices[from..] {
        v.pos[0] += dx; v.pos[1] += dy;
        v.rgba = v.rgba & !255 | ((v.rgba & 255) as f32 * alpha) as u32;
    }
}
/// Progresso 0..1 de uma animação em `n` degraus (o `steps()` do CSS).
fn steps(t: f32, delay: f32, dur: f32, n: f32) -> f32 { (((t - delay) / dur).clamp(0.0, 1.0) * n).floor() / n }
/// Mistura duas cores RGBA.
fn mix(a: u32, c: u32, k: f32) -> u32 { (0..4).fold(0, |out, i| { let (x, y) = ((a >> (i * 8) & 255) as f32, (c >> (i * 8) & 255) as f32); out | ((x + (y - x) * k) as u32) << (i * 8) }) }

/// Boneco 3D: cada pixel visível da skin vira um paralelogramo. Cabe no retângulo `[x, y, w, h]`.
fn model(b: &mut Batch, k: &skin::Skin, [x, y, w, h]: [f32; 4], yaw: f32) {
    let unit = (w / 18.0).min(h / 34.0);
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), 0.2f32.sin_cos());
    let turn = |p: [f32; 3]| { let rz = p[2] * cy - p[0] * sy; [p[0] * cy + p[2] * sy, p[1] * cp + rz * sp, rz * cp - p[1] * sp] };
    let mut parts = [(&skin::HEAD, 0.0, -12.0), (&skin::TORSO, 0.0, -2.0), (&skin::ARM_R, -6.0, -2.0), (&skin::ARM_L, 6.0, -2.0), (&skin::LEG_R, -2.0, 10.0), (&skin::LEG_L, 2.0, 10.0)];
    parts.sort_by(|a, c| turn([a.1, a.2, 0.0])[2].total_cmp(&turn([c.1, c.2, 0.0])[2]));
    for (i, (part, px, py)) in parts.into_iter().enumerate() {
        let [pw, ph, pd] = part.size.map(|v| v as f32);
        let head = i < parts.len() && part.uv == skin::HEAD.uv;
        for (layer, (uv, grow)) in [(part.uv, 0.0), (part.over, if head { 0.5 } else { 0.25 })].into_iter().enumerate() {
            let [gw, gh, gd] = [pw, ph, pd].map(|v| v / 2.0 + grow);
            let ([u, v], [tw, th, td]) = (uv.map(|v| v as usize), part.size.map(|v| v as usize));
            // origem, eixo U, eixo V, recorte na textura, sombra
            let faces = [
                ([-gw, -gh, gd], [2.0 * gw, 0.0, 0.0], [0.0, 2.0 * gh, 0.0], (u + td, v + td, tw, th), 0.0),
                ([-gw, -gh, -gd], [0.0, 0.0, 2.0 * gd], [0.0, 2.0 * gh, 0.0], (u, v + td, td, th), 0.25),
                ([gw, -gh, gd], [0.0, 0.0, -2.0 * gd], [0.0, 2.0 * gh, 0.0], (u + td + tw, v + td, td, th), 0.25),
                ([gw, -gh, -gd], [-2.0 * gw, 0.0, 0.0], [0.0, 2.0 * gh, 0.0], (u + 2 * td + tw, v + td, tw, th), 0.1),
                ([-gw, -gh, -gd], [2.0 * gw, 0.0, 0.0], [0.0, 0.0, 2.0 * gd], (u + td, v, tw, td), 0.0),
                ([-gw, gh, gd], [2.0 * gw, 0.0, 0.0], [0.0, 0.0, -2.0 * gd], (u + td + tw, v, tw, td), 0.4),
            ];
            for (o, au, av, (tx, ty, cols, rows), shade) in faces {
                let (o, au, av) = (turn([o[0] + px, o[1] + py, o[2]]), turn(au), turn(av));
                if au[0] * av[1] - au[1] * av[0] <= 0.0 { continue }   // face virada para trás
                let at = |i: usize, j: usize| {
                    let (a, c) = (i as f32 / cols as f32, j as f32 / rows as f32);
                    (x + w / 2.0 + (o[0] + au[0] * a + av[0] * c) * unit, y + h / 2.0 + (o[1] + au[1] * a + av[1] * c) * unit)
                };
                for j in 0..rows { for i in 0..cols {
                    let c = k.pixel(tx + i, ty + j);
                    if c & 255 < 128 { continue }
                    let c = if layer == 0 { mix(c | 255, 0x000000FF, shade) } else { c | 255 };
                    pq(b, [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], c);
                } }
            }
        }
    }
}

/// Rosto 8x8 (com o chapéu) para o canto do menu.
fn face(b: &mut Batch, k: &skin::Skin, x: f32, y: f32, px: f32) {
    for u in [8usize, 40] { for j in 0..8 { for i in 0..8 {
        let c = k.pixel(u + i, 8 + j);
        if c & 255 >= 128 { quad(b, x + i as f32 * px, y + j as f32 * px, x + (i + 1) as f32 * px, y + (j + 1) as f32 * px, c | 255) }
    } } }
}

/// Líquido do JOGAR enquanto o jogo abre: sobe de baixo para cima com duas ondas, crista clara e bolhas.
/// `k` = 0..1 do enchimento; cheio, fica da cor do botão.
fn liquid(b: &mut Batch, x: f32, y: f32, w: f32, h: f32, s: f32, k: f32, t: f32) {
    let cols = (w / s).round() as i32;
    let rows = (h / s).round();
    let calm = (k * std::f32::consts::PI).sin().max(0.0).sqrt();   // onda some no começo e no fim
    let level = k * k * (3.0 - 2.0 * k) * rows;
    // altura (em pixels do jogo) da superfície na coluna `i`
    let surface = |i: i32, phase: f32, lift: f32| {
        let i = i as f32;
        let wave = (i * 0.13 + t * 5.0 + phase).sin() * 2.2 + (i * 0.29 - t * 3.4 + phase * 2.0).sin() * 1.1;
        (level + (wave + lift) * calm).round().clamp(0.0, rows)
    };
    let mut column = |i: i32, from: f32, to: f32, c: u32| {   // de `from` a `to`, medidos a partir do fundo
        if to > from { let cx = x + i as f32 * s; quad(b, cx, y + h - to * s, cx + s, y + h - from * s, c) }
    };
    for i in 0..cols { column(i, 0.0, surface(i, 2.4, 2.5), 0x6FBF4F70) }   // onda de trás
    for i in 0..cols {
        let top = surface(i, 0.0, 0.0);
        column(i, 0.0, top.min(5.0), 0x2F6D1EFF);
        column(i, 5.0, top, 0x3C8527FF);
        column(i, (top - 4.0).max(0.0), top, 0x52A636FF);
        if top < rows { column(i, (top - 1.0).max(0.0), top, 0xC4F5A8FF) }
    }
    for n in 0..11 {   // bolhas subindo
        let seed = n as f32 * 0.618;
        let i = ((seed.fract() * (cols - 4) as f32) + (t * 4.0 + seed * 9.0).sin() * 1.5) as i32 + 1;
        let up = (t * (0.7 + (seed * 3.0).fract() * 0.8) + seed * 5.0).fract() * rows;
        let size = if n % 3 == 0 { 2.0 } else { 1.0 };
        if up + size < surface(i, 0.0, 0.0) - 2.0 { for d in 0..size as i32 { column(i + d, up, up + size, 0xC4F5A8A0) } }
    }
}

pub(crate) fn draw(b: &mut Batch, w: u32, h: u32, cur: (f32, f32), t: f32) {
    let mut u = UI.lock().unwrap();
    let (w, h) = (w as f32, h as f32);
    let s = menu::scale(h as u32);
    let sep = separate();
    crate::title::background(b, w, h, s, t, false);
    if let (false, Some(t0)) = (sep, u.start) {   // carregamento: logo, barra em blocos e porcentagem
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
    let buttons = layout(&u, w, h);
    // realce de cada botão anda em direção ao alvo (0,12 s)
    let dt = (t - u.last_t).clamp(0.0, 0.1); u.last_t = t;
    let inside = |[x, y, bw, bh]: [f32; 4]| cur.0 >= x && cur.0 < x + bw && cur.1 >= y && cur.1 < y + bh;
    for (r, _, act) in &buttons {
        let on = match *act { Act::Home => u.view == View::Home, Act::Skins => u.view == View::Skins, Act::News => u.view == View::News, Act::Mods => u.view == View::Mods, Act::Wear(i) => i == u.on, _ => false };
        let goal = if inside(*r) || on && matches!(act, Act::Home | Act::Mods | Act::Skins | Act::News) { 1.0 } else { 0.0 };
        match u.ease.iter_mut().find(|e| e.0 == *act) { Some(e) => e.1 += (goal - e.1).clamp(-dt / 0.12, dt / 0.12), None => u.ease.push((*act, 0.0)) }
    }
    let born = t - *u.born.get_or_insert(t);
    let age = |k: f32| if sep { k } else { 1.0 };
    let enter = age(steps(born, 0.0, 0.25, 5.0));
    let foot = age(steps(born, 0.0, 0.35, 7.0));
    let view = age(steps(t - u.view_t, 0.0, 0.3, 6.0));

    let from = b.vertices.len();
    quad(b, 0.0, 0.0, 76.0 * s, h, 0x00000090);
    quad(b, 76.0 * s, 0.0, 77.0 * s, h, 0xFFFFFF28);
    shift(b, from, 0.0, 0.0, enter);
    let from = b.vertices.len();
    quad(b, 76.0 * s, h - 34.0 * s, w, h, 0x00000090);
    quad(b, 77.0 * s, h - 34.0 * s, w, h - 33.0 * s, 0xFFFFFF28);
    put_text(b, 84.0 * s, h - 27.0 * s, s, "Rustcraft", 0xD8D8E0FF);
    put_text(b, 84.0 * s, h - 15.0 * s, s, &format!("Versão {}", option_env!("RC_VERSION").unwrap_or("dev")), 0xA0A0A0FF);
    shift(b, from, 0.0, 12.0 * s * (1.0 - foot), foot);

    let from = b.vertices.len();
    let notice = STATUS.lock().ok().and_then(|n| n.clone()).filter(|_| u.msg.starts_with("Buscando"));
    let update = crate::NOTICE.lock().ok().and_then(|n| n.clone());
    match u.view {
        View::Mods => {
            put_text(b, 84.0 * s, 10.0 * s, s, "Mods", 0x8FA8FFFF);
            let empty = "Coloque pastas ou .zip em mods/";
            put_text(b, 84.0 * s, 20.0 * s, s, if u.msg.is_empty() { "Pastas ou .zip em mods/" } else { &u.msg }, 0xA0A0A0FF);
            let (fit, first) = mod_rows(&u, h, s);
            let max = ((w / s - 196.0).max(40.0)) * s;
            let cut = |t: &str| { let mut t = t.to_string(); while crate::font::width(&t) * s > max && t.pop().is_some() {} t };
            crate::mods::with(|m| {
                if m.is_empty() { put_text(b, 84.0 * s, 40.0 * s, s, empty, 0xD8D8E0FF) }
                for (k, md) in m.iter().skip(first).take(fit).enumerate() {
                    let y = (32.0 + 38.0 * k as f32) * s;
                    quad(b, 82.0 * s, y - 2.0 * s, w - 6.0 * s, y + 34.0 * s, 0x00000090);
                    quad(b, 84.0 * s, y, 116.0 * s, y + 32.0 * s, 0x404048FF);   // sem foto: quadro vazio
                    for (i, &c) in md.icon.iter().enumerate() {
                        let (x, py) = (84.0 * s + (i % crate::mods::ICON) as f32 * s, y + (i / crate::mods::ICON) as f32 * s);
                        if c & 0xFF > 127 { quad(b, x, py, x + s, py + s, c | 0xFF) }
                    }
                    put_text(b, 122.0 * s, y + 2.0 * s, s, &cut(&md.name), 0xFFFFFFFF);
                    put_text(b, 122.0 * s, y + 13.0 * s, s, &cut(&md.about), 0xA0A0A0FF);
                    let (status, color) = md.status.label();
                    put_text(b, 122.0 * s, y + 24.0 * s, s, &cut(status), color);
                }
            });
        }
        View::Skins => {
            ring(b, 84.0 * s, 8.0 * s, 128.0 * s, 20.0 * s, s, 0x999999FF);
            quad(b, 85.0 * s, 9.0 * s, 211.0 * s, 27.0 * s, 0x000000FF);
            u.nick.draw(b, 90.0 * s, 14.0 * s, s, 118.0 * s, 0xFFFFFFFF, t.fract() < 0.5);
            put_text(b, 84.0 * s, 34.0 * s, s, &u.msg, 0xFFD84AFF);
        }
        View::Home => {
            let lw = (w - 100.0 * s).min(230.0 * s);
            let rise = age(steps(born, 0.0, 0.5, 10.0));
            let logo = b.vertices.len();
            crate::title::logo(b, (w + 76.0 * s) / 2.0, h * 0.32, lw);
            shift(b, logo, 0.0, 12.0 * s * (1.0 - rise), rise);
            if let Some(n) = update.or_else(|| (!u.msg.is_empty()).then(|| u.msg.clone())) {
                put_text(b, 84.0 * s, h - 46.0 * s, s, &n, 0xFFD84AFF);
            }
        }
        View::News => {
            let (max, fit) = panel(w, h, s);
            put_text(b, 84.0 * s, 10.0 * s, s, "Novidades", 0x8FA8FFFF);
            if let Some(n) = update.or(notice).or_else(|| (!u.msg.is_empty()).then(|| u.msg.clone())) {
                put_text(b, 84.0 * s, 22.0 * s, s, &n, 0xFFD84AFF);
            }
            quad(b, 82.0 * s, 33.0 * s, w - 6.0 * s, h - 38.0 * s, 0x00000090);
            let lines = news(max);
            u.scroll = u.scroll.min(lines.len().saturating_sub(fit));
            for (i, line) in lines.iter().skip(u.scroll).take(fit).enumerate() {
                put_text(b, 88.0 * s, (38.0 + 11.0 * i as f32) * s, s, line, 0xD8D8E0FF);
            }
        }
    }
    shift(b, from, 0.0, 12.0 * s * (1.0 - view), view);

    let mut navs = 0.0;
    for ([x, y, bw, bh], label, act) in buttons {
        let hov = inside([x, y, bw, bh]);
        let on = match act { Act::Home => u.view == View::Home, Act::Skins => u.view == View::Skins, Act::News => u.view == View::News, Act::Mods => u.view == View::Mods, Act::Wear(i) => i == u.on, _ => false };
        let ease = age(u.ease.iter().find(|e| e.0 == act).map_or(0.0, |e| e.1));
        let ease = if sep { (ease * 3.0).round() / 3.0 } else { 0.0 };
        let from = b.vertices.len();
        let nav = matches!(act, Act::Home | Act::Mods | Act::Skins | Act::News | Act::Who);
        let play = act == Act::Play;
        // vermelho enquanto o jogo roda (0,8 s de transição)
        let red = if !play || !sep { 0.0 } else { let k = ((t - u.child_t) / 0.8).clamp(0.0, 1.0); if u.child.is_some() { k } else { 1.0 - k } };
        let fill = if play { mix(0x3C8527FF, 0xA3241CFF, red) } else { 0x00000090 };
        let going = if play && sep { u.start } else { None };
        quad(b, x, y, x + bw, y + bh, if going.is_some() { 0x00000090 } else { fill });
        if let Some(t0) = going { liquid(b, x, y, bw, bh, s, ((t - t0) / LOAD).clamp(0.0, 1.0), t) }
        if (hov && red == 0.0) || on { quad(b, x, y, x + bw, y + bh, 0xFFFFFF18) }
        let edge = if play { mix(0xC8C8C8FF, 0xFF8A80FF, red) } else if hov || on { 0xC8C8C8FF } else { 0xFFFFFF28 };
        ring(b, x, y, bw, bh, s, edge);
        let tx = (x + (bw - crate::font::width(&label) * s) / 2.0).round();
        let color = if hov { 0xFFFFFFFF } else { 0xD8D8E0FF };
        let ty = (y + bh / 2.0 - 4.0 * s).round();
        if let Act::Wear(i) = act {
            put_text(b, tx, (y + 5.0 * s).round(), s, &label, 0xD8D8E0FF);
            if sep {
                let yaw = if i == u.on { u.yaw } else { 0.5 };
                model(b, &u.cards[i].skin, [x + 3.0 * s, y + 18.0 * s, bw - 6.0 * s, bh - 22.0 * s], yaw);
            } else {
                let px = ((bw - 8.0 * s) / 16.0).min(3.0 * s);
                doll(b, &u.cards[i].skin, x + (bw - 16.0 * px) / 2.0, y + 20.0 * s, px);
            }
        } else if nav && sep {   // alinhado à esquerda; desliza no realce
            if act == Act::Who {
                let mine = std::fs::read("skin.png").ok().and_then(|p| skin::Skin::from_png(&p)).unwrap_or_else(skin::default_skin);
                face(b, &mine, x + 4.0 * s, y + 4.0 * s, 1.5 * s);
                let mut name = label.clone();
                while crate::font::width(&name) > bw / s - 24.0 && name.pop().is_some() {}
                put_text(b, x + 20.0 * s, ty, s, &name, color);
            } else {
                put_text(b, (x + (6.0 + 5.0 * ease) * s).round(), ty, s, &label, color);
            }
        } else if going.is_none() {
            put_text(b, tx, ty, s, &label, color);
        }
        if play && hov && red == 0.0 && going.is_none() {   // setas de seleção
            let d = if t.fract() < 0.5 { 9.0 } else { 12.0 } * s;
            put_text(b, x + d, ty, s, ">", 0xFFFFFFFF);
            put_text(b, x + bw - d - 5.0 * s, ty, s, "<", 0xFFFFFFFF);
        }
        if !sep { continue }
        let press = if u.held && hov { 2.0 * s } else { 0.0 };
        if nav {   // entram da esquerda, um depois do outro
            let k = steps(born, 0.07 * navs, 0.35, 7.0); navs += 1.0;
            shift(b, from, -24.0 * s * (1.0 - k), 0.0, k);
        } else if let Act::Wear(i) = act {   // levanta no realce; o escolhido dá um pulinho
            let q = ((t - u.pick_t) / 0.35).clamp(0.0, 1.0);
            let jump = if i == u.on && q < 1.0 { (q * std::f32::consts::PI).sin() * 6.0 * s } else { 0.0 };
            shift(b, from, 0.0, (press - 3.0 * s * ease - jump).round() + 12.0 * s * (1.0 - view), view);
        } else if play || act == Act::Update {
            shift(b, from, 0.0, press + 12.0 * s * (1.0 - foot), foot);
        } else {
            shift(b, from, 0.0, press + 12.0 * s * (1.0 - view), view);
        }
    }
}

impl Game {
    pub(crate) fn open_launcher(&mut self) {
        let mut u = UI.lock().unwrap();
        *u = Ui { yaw: 0.5, view_t: -9.0, pick_t: -9.0, child_t: -9.0, ..Ui::default() };
        if updated() { u.view = View::News }
        files::close(menu::LAUNCHER);
        self.menu = menu::LAUNCHER;
    }
    /// Uma vez por volta do laço: fim do carregamento e do jogo aberto por fora.
    pub(crate) fn launcher_tick(&mut self) {
        if self.menu != menu::LAUNCHER { return }
        let mut u = UI.lock().unwrap();
        if let Some(done) = u.child.as_mut().and_then(|c| c.try_wait().unwrap_or(None)) {
            u.child = None; u.child_t = self.clock;
            u.msg = if done.success() { String::new() } else { "O jogo fechou com um erro".into() };
            self.music = crate::music::Music::open();
        }
        if !u.start.is_some_and(|t0| self.clock - t0 >= LOAD) { return }
        u.start = None;
        let Some(spawn) = SPAWN.get() else { self.menu = menu::MAIN; return };
        match spawn() {
            Ok(c) => { u.child = Some(c); u.child_t = self.clock; self.music = None }
            Err(e) => u.msg = format!("Não deu para abrir o jogo: {e}"),
        }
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
        if !separate() && UI.lock().unwrap().start.is_some() && !matches!(e, Event::Resize { .. }) { return }
        match e {
            Event::MouseMove { dx, dy } => self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)),
            Event::MousePos { x, y } => {
                self.cur = (x, y);
                let mut u = UI.lock().unwrap();
                if let Some(last) = u.drag { u.yaw += (x - last) / 60.0; u.drag = Some(x) }   // arrastar gira o boneco
            }
            Event::Button { btn: 0, down: false } => { let mut u = UI.lock().unwrap(); u.held = false; u.drag = None }
            Event::Scroll(d) => { let mut u = UI.lock().unwrap(); if matches!(u.view, View::News | View::Mods) { u.scroll = u.scroll.saturating_add_signed(-d as isize * 2) } }
            Event::Resize { w, h } => self.size = (w, h),
            Event::Key { code: keys::ENTER, down: true } => { let skins = editing(); self.launcher_act(if skins { Act::Save } else { Act::Play }) }
            Event::Char(_) | Event::Key { down: true, .. } => { let (sh, ct) = (self.keys[16], self.keys[17]); let mut u = UI.lock().unwrap(); if u.view == View::Skins { u.nick.input(e, sh, ct, 16, |c| c.is_alphanumeric() || c == '_'); } }
            Event::Button { btn: 0, down: true } => {
                let (x, y) = self.cur;
                let hit = { let mut u = UI.lock().unwrap(); u.held = true; layout(&u, self.size.0 as f32, self.size.1 as f32) }.into_iter().find(|([a, b, w, h], ..)| x >= *a && x < a + w && y >= *b && y < b + h);
                if let Some((_, _, act)) = hit { if let Some(s) = &self.sounds { s.click() } self.launcher_act(act) }
            }
            _ => {}
        }
    }
    fn launcher_act(&mut self, act: Act) {
        let mut u = UI.lock().unwrap();
        let before = u.view;
        match act {
            Act::Home => { u.view = View::Home; u.msg.clear() }
            Act::Skins | Act::Who => { (u.cards, u.on) = cards(); u.page = 0; u.nick.set(crate::social::my_nick()); u.msg.clear(); u.view = View::Skins }
            Act::News => { u.view = View::News; u.scroll = 0; u.msg.clear() }
            Act::Mods => { crate::mods::reload(); u.view = View::Mods; u.scroll = 0; u.msg.clear() }
            Act::Toggle(i) => u.msg = if crate::mods::toggle(i).is_ok() { String::new() } else { "Não deu para salvar".into() },
            Act::Up => u.scroll = u.scroll.saturating_sub(3),
            Act::Down => u.scroll += 3,
            Act::Play => if u.start.is_none() && u.child.is_none() { u.view = View::Home; u.msg.clear(); u.start = Some(self.clock) },
            Act::Update => {
                u.view = View::News; u.scroll = 0;
                *STATUS.lock().unwrap() = None;
                u.msg = match CHECK.get() { Some(f) if option_env!("RC_VERSION").is_some() => { f(); "Buscando atualizações...".into() } _ => "Atualização só nas versões publicadas".into() };
            }
            Act::Save => {
                if u.nick.chars().count() < 3 { u.msg = "Use de 3 a 16 letras, números ou _".into() }
                else if std::fs::write("nick.txt", &*u.nick).is_ok() { self.nick = u.nick.to_string(); u.msg = "Nick salvo.".into() }
                else { u.msg = "Não deu para salvar o nick".into() }
            }
            // no launcher separado, apertar o já escolhido só começa a girar
            Act::Wear(i) if separate() && i == u.on => u.drag = Some(self.cur.0),
            Act::Wear(i) => { wear(&mut u, i); u.pick_t = self.clock; u.yaw = 0.5 }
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
        if u.view != before { u.view_t = self.clock }
    }
}
