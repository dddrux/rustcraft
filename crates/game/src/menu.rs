//! Menus no estilo vanilla 1.12: pausa (ESC), Options, Video (gráficos) e Controls. Só há botões do que existe no jogo;
//! o resto do layout vanilla (Advancements, Statistics, Skin, Music…) fica como espaço vazio.
//! Botão esq/dir altera a opção; sliders arrastam; tudo grava em `options.txt`.
use crate::hud::{put_text, quad};
use rc_core::settings::{Gfx, Settings};
use rc_gfx::{Batch, Pipeline};

pub const PAUSE: u8 = 1; pub const OPTIONS: u8 = 2; pub const GRAPHICS: u8 = 3; pub const CONTROLS: u8 = 4;
pub const MAIN: u8 = 5; pub const MULTIPLAYER: u8 = 6;
pub const WORLDS: u8 = 7; pub const CREATE: u8 = 8; pub const DIRECT: u8 = 9; pub const DELETE: u8 = 10;
pub const DEAD: u8 = 11; pub const RESPAWN: usize = 47;
pub const PLAY: usize = 30; pub const CREATE_NEW: usize = 31; pub const CREATE_OK: usize = 32; pub const DELETE_ASK: usize = 33; pub const DELETE_OK: usize = 34; pub const JOIN: usize = 35; pub const DIRECT_OPEN: usize = 36; pub const DIRECT_OK: usize = 37; pub const LAN: usize = 38; pub const FIELD: usize = 47;
pub const SINGLE: usize = 40; pub const MULTI: usize = 41; pub const PORT: usize = 42; pub const REFRESH: usize = 44; pub const QUIT: usize = 45; pub const WORLD: usize = 100; pub const OPTS: usize = 46;
pub const DONE: usize = 99; pub const GFX: usize = 20; pub const CTRL: usize = 21;
/// Sliders (ids de `Settings::step`): distância, FOV, sensibilidade.
pub fn slider(id: usize) -> bool { id < 3 || id == 15 || id == 18 }
/// `frac` = Some(0..1) nos sliders.
pub struct Btn { pub id: usize, pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub label: String, pub frac: Option<f32> }

pub fn scale(h: u32) -> f32 { rc_core::settings::gui_scale(h) }
/// Texto do botão `i` (`*` = vale após reiniciar).
pub fn label(i: usize, s: &Settings) -> String {
    let on = |b: bool| if b { "Sim" } else { "Não" };
    match i {
        16 => format!("Balanço da câmera: {}", on(s.bob)), 17 => format!("Inverter mouse: {}", on(s.invert)),
        19 => if s.gui == 0 { "Escala da GUI: Auto".into() } else { format!("Escala da GUI: {}", s.gui) },
        18 => if s.sfx == 0 { "Efeitos: Não".into() } else { format!("Efeitos: {}%", s.sfx) },
        15 => if s.music == 0 { "Música: Não".into() } else { format!("Música: {}%", s.music) },
        0 => format!("Distância: {} chunks", s.view), 1 => if s.fov == 70 { "Campo de visão: Normal".into() } else { format!("Campo de visão: {}", s.fov) }, 2 => format!("Sensibilidade: {}%", s.sens),
        3 => if s.fps == 0 { "FPS máx.: Ilimitado".into() } else { format!("FPS máx.: {}", s.fps) },
        4 => format!("Tela cheia: {}", on(s.fullscreen)), 5 => format!("VSync*: {}", on(s.vsync)),
        6 => format!("Gráficos*: {}", match s.gfx { Gfx::Auto => "Auto", Gfx::Gl => "OpenGL", Gfx::Soft => "Software", Gfx::Vulkan => "Vulkan" }),
        7 => format!("Escala*: {}x", s.scale), 8 => if s.threads == 0 { "Threads*: Auto".into() } else { format!("Threads*: {}", s.threads) },
        9 => if s.aa == 0 { "Suavização*: Não".into() } else { format!("Suavização*: {}x", s.aa) },
        23 => format!("Mostrar FPS: {}", on(s.show_fps)),
        22 => format!("Shaders 16x: {}", on(s.shadows)),
        14 => format!("Névoa: {}", on(s.fog)),
        13 => format!("LOD distante: {}", on(s.lod)),
        12 => format!("Desempenho auto: {}", on(s.auto)),
        10 => format!("Mipmaps: {}", on(s.mips)), 11 => format!("Ícones 3D: {}", on(s.icons3d)),
        i if (crate::binds::KEY0..=crate::binds::RESET).contains(&i) => crate::binds::button_label(i),
        RESPAWN => "Renascer".into(), GFX => "Vídeo...".into(), CTRL => "Controles...".into(), DONE => "Concluído".into(),
        SINGLE => "Um jogador".into(), MULTI => "Multijogador".into(), LAN => "Abrir na LAN".into(), QUIT => "Sair".into(), OPTS => "Opções...".into(),
        _ => String::new(),
    }
}
fn frac(i: usize, s: &Settings) -> Option<f32> {
    match i { 0 => Some((s.view as f32 - 2.0) / 62.0), 1 => Some((s.fov as f32 - 50.0) / 60.0), 2 => Some((s.sens as f32 - 25.0) / 175.0), 15 => Some(s.music as f32 / 100.0), 18 => Some(s.sfx as f32 / 100.0), _ => None }
}
/// Move o slider `i` para a fração `f` (0..1), com os mesmos passos de `Settings::step`.
pub fn slide(i: usize, s: &mut Settings, f: f32) {
    let f = f.clamp(0.0, 1.0);
    match i { 0 => s.view = 2 + (f * 62.0).round() as u8, 1 => s.fov = 50 + 5 * (f * 12.0).round() as u8, 2 => s.sens = 25 + 25 * (f * 7.0).round() as u8, 15 => s.music = 10 * (f * 10.0).round() as u8, 18 => s.sfx = 10 * (f * 10.0).round() as u8, _ => {} }
}
/// Botões da tela `menu` (pixels, centralizados; grade lógica 320x240 × escala). Posições seguem o vanilla; slots sem função não existem.
pub fn buttons(menu: u8, st: &Settings, w: u32, h: u32) -> Vec<Btn> {
    let (s, cx) = (scale(h), w as f32 / 2.0);
    let (ox, oy) = (cx - 160.0 * s, (h as f32 - 240.0 * s) / 2.0);
    let b = |id: usize, x: f32, y: f32, bw: f32| Btn { id, x: ox + x * s, y: oy + y * s, w: bw * s, h: 20.0 * s, label: label(id, st), frac: if menu == PAUSE { None } else { frac(id, st) } };
    let (l, r, done) = (5.0, 165.0, b(DONE, 60.0, 198.0, 200.0));   // colunas largas (150) e "Concluído"
    match menu {
        DEAD => vec![b(RESPAWN, 60.0, 120.0, 200.0)],
        MAIN => vec![b(SINGLE, 60.0, 90.0, 200.0), b(MULTI, 60.0, 114.0, 200.0), b(OPTS, 60.0, 150.0, 98.0), b(QUIT, 162.0, 150.0, 98.0)],
        WORLDS | MULTIPLAYER | CREATE | DIRECT | DELETE => crate::screens::buttons(menu, &|id, x, y, bw, l| Btn { id, x: ox + x * s, y: oy + y * s, w: bw * s, h: if id >= WORLD { 27.0 * s } else { 20.0 * s }, label: l, frac: None }),
        PAUSE => vec![b(0, 60.0, 72.0, 200.0).named("Voltar ao jogo"), b(1, 60.0, 144.0, 98.0).named("Opções..."), b(LAN, 162.0, 144.0, 98.0), b(3, 60.0, 168.0, 200.0).named("Sair do jogo")].into_iter().filter(|k| k.id != LAN || !crate::net::UI.lock().unwrap().lan).collect(),
        OPTIONS => vec![b(1, l, 36.0, 150.0), b(15, r, 36.0, 150.0), b(16, l, 60.0, 150.0), b(17, r, 60.0, 150.0), b(18, l, 84.0, 150.0), b(19, r, 84.0, 150.0), b(GFX, l, 108.0, 150.0), b(CTRL, r, 108.0, 150.0), b(23, l, 132.0, 150.0), done],
        GRAPHICS => vec![b(0, l, 36.0, 150.0), b(3, r, 36.0, 150.0), b(4, l, 60.0, 150.0), b(5, r, 60.0, 150.0), b(6, l, 84.0, 150.0), b(7, r, 84.0, 150.0), b(8, l, 108.0, 150.0), b(9, r, 108.0, 150.0), b(10, l, 132.0, 150.0), b(11, r, 132.0, 150.0), b(12, l, 156.0, 150.0), b(13, r, 156.0, 150.0), b(14, l, 180.0, 150.0), b(22, r, 180.0, 150.0), b(DONE, 60.0, 214.0, 200.0)],
        _ => (0..10).map(|i| b(crate::binds::KEY0 + i, if i < 5 { l } else { r }, 60.0 + (i % 5) as f32 * 23.0, 150.0))
            .chain([b(2, 85.0, 36.0, 150.0), b(crate::binds::RESET, 60.0, 176.0, 200.0), done]).collect(),
    }
}
impl Btn { fn named(mut self, t: &str) -> Self { self.label = t.into(); self } }
pub fn hit(menu: u8, st: &Settings, w: u32, h: u32, x: f32, y: f32) -> Option<usize> {
    buttons(menu, st, w, h).iter().find(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h).map(|b| b.id)
}
fn center(b: &mut Batch, w: f32, y: f32, s: f32, t: &str, c: u32) { put_text(b, ((w - crate::font::width(t) * s) / 2.0).round(), y, s, t, c) }
/// Fundo de terra escurecida: textura `dirt` do atlas repetida (a UI não amostra textura, então 1 quad por texel).
fn dirt(b: &mut Batch, w: f32, h: f32, s: f32) {
    let (base, px, t) = ((rc_gfx::atlas::tile("dirt", 0) as usize - 1) * rc_gfx::atlas::STRIDE, rc_gfx::atlas::pixels(), 2.0 * s);
    for j in 0..(h / t).ceil() as usize { for i in 0..(w / t).ceil() as usize {
        let c = px[base + (j % 16) * 16 + i % 16];
        let k = |n: u32| ((c >> n) & 255) / 4;
        let (x, y) = (i as f32 * t, j as f32 * t);
        quad(b, x, y, (x + t).min(w), (y + t).min(h), k(16) << 24 | k(8) << 16 | k(0) << 8 | 255);
    } }
}
fn button(b: &mut Batch, k: &Btn, hov: bool, s: f32) {
    let (x1, y1) = (k.x + k.w, k.y + k.h);
    quad(b, k.x, k.y, x1, y1, 0x000000FF);
    if let Some(f) = k.frac {   // slider: trilho escuro + cursor em forma de botão
        quad(b, k.x + s, k.y + s, x1 - s, y1 - s, 0x3A3A3AFF);
        crate::hud::grain(b, k.x + s, k.y + s, x1 - s, y1 - s, s, 0x1C);
        let hx = k.x + s + f * (k.w - 10.0 * s);
        let hc = if hov { 0x7D8BC9FF } else { 0x8B8B8BFF };
        quad(b, hx, k.y + s, hx + 8.0 * s, y1 - s, 0x000000FF); quad(b, hx + s, k.y + 2.0 * s, hx + 7.0 * s, y1 - 2.0 * s, hc);
        quad(b, hx + s, k.y + 2.0 * s, hx + 7.0 * s, k.y + 3.0 * s, 0xC0C0C0FF);
    } else {   // botão: preenchimento cinza, luz em cima/esquerda, sombra embaixo/direita
        quad(b, k.x + s, k.y + s, x1 - s, y1 - s, if hov { 0x7D8BC9FF } else { 0x747474FF });
        crate::hud::grain(b, k.x + s, k.y + s, x1 - s, y1 - s, s, 0x22);
        quad(b, k.x + s, k.y + s, x1 - s, k.y + 2.0 * s, 0xFFFFFF60); quad(b, k.x + s, k.y + s, k.x + 2.0 * s, y1 - s, 0xFFFFFF40);
        quad(b, k.x + s, y1 - 3.0 * s, x1 - s, y1 - s, 0x00000050); quad(b, x1 - 2.0 * s, k.y + s, x1 - s, y1 - s, 0x00000040);
    }
    if hov { for (a, c, d, e) in [(k.x, k.y, x1, k.y + s), (k.x, y1 - s, x1, y1), (k.x, k.y, k.x + s, y1), (x1 - s, k.y, x1, y1)] { quad(b, a, c, d, e, 0xFFFFFFFF) } }
    let col = if hov { 0xFFFFA0FF } else { 0xFFFFFFFF };
    put_text(b, (k.x + (k.w - crate::font::width(&k.label) * s) / 2.0).round(), (k.y + 6.0 * s).round(), s, &k.label, col);
}
pub fn draw(menu: u8, title: bool, st: &Settings, w: u32, h: u32, cur: (f32, f32)) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = scale(h);
    // antes do mundo: terra como no vanilla; no jogo: fundo translúcido (o mundo aparece atrás)
    if menu == DEAD { quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x60000090) }
    else if title || menu >= MAIN { dirt(&mut b, w as f32, h as f32, s) }
    else { quad(&mut b, 0.0, 0.0, w as f32, h as f32, if menu == PAUSE { 0x101010A0 } else { 0x10101050 }) }
    let hov = hit(menu, st, w, h, cur.0, cur.1);
    for k in buttons(menu, st, w, h) {
        if k.id >= WORLD { crate::screens::row(&mut b, &k, s) } else if crate::screens::disabled(k.id) { button(&mut b, &k, false, s); quad(&mut b, k.x, k.y, k.x + k.w, k.y + k.h, 0x00000090) } else { button(&mut b, &k, hov == Some(k.id), s) }
    }
    let oy = (h as f32 - 240.0 * s) / 2.0;
    if menu >= MAIN && menu != MAIN && menu != DEAD { for (y, t) in crate::screens::texts(menu) { center(&mut b, w as f32, oy + y * s, s, &t, 0xA0A0A0FF) } }
    if menu == PAUSE { let u = crate::net::UI.lock().unwrap(); if u.lan { center(&mut b, w as f32, oy + 192.0 * s, s, &u.msg, 0xA0A0A0FF) } }
    let (t, y) = match menu { MAIN | WORLDS | CREATE | DIRECT | DELETE => ("", 0.0), MULTIPLAYER => ("Multijogador", 12.0), PAUSE => ("Jogo pausado", 40.0), DEAD => ("Você morreu!", 60.0), OPTIONS => ("Opções", 15.0), GRAPHICS => ("Opções de vídeo", 15.0), _ => ("Controles", 15.0) };
    center(&mut b, w as f32, oy + y * s, s, t, 0xFFFFFFFF);
    if menu == GRAPHICS { center(&mut b, w as f32, oy + 203.0 * s, s, "* vale após reiniciar", 0xA0A0A0FF) }
    b
}
