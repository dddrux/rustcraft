//! Menus no estilo vanilla 1.12: pausa (ESC), Options, Video (gráficos) e Controls. Só há botões do que existe no jogo;
//! o resto do layout vanilla (Advancements, Statistics, Skin, Music…) fica como espaço vazio.
//! Botão esq/dir altera a opção; sliders arrastam; tudo grava em `options.txt`.
use crate::hud::{put_text, quad, ring, SELECTED, SLOT};
use rc_core::settings::{Gfx, Settings};
use rc_gfx::{Batch, Pipeline};

pub const PAUSE: u8 = 1; pub const OPTIONS: u8 = 2; pub const GRAPHICS: u8 = 3; pub const CONTROLS: u8 = 4;
pub const MAIN: u8 = 5; pub const MULTIPLAYER: u8 = 6;
pub const WORLDS: u8 = 7; pub const CREATE: u8 = 8; pub const DIRECT: u8 = 9; pub const DELETE: u8 = 10;
pub const TV: u8 = 12; pub const LAUNCHER: u8 = 13; pub const DEAD: u8 = 11; pub const RESPAWN: usize = 47;
pub const PLAY: usize = 30; pub const CREATE_NEW: usize = 31; pub const CREATE_OK: usize = 32; pub const DELETE_ASK: usize = 33; pub const DELETE_OK: usize = 34; pub const JOIN: usize = 35; pub const DIRECT_OPEN: usize = 36; pub const DIRECT_OK: usize = 37; pub const LAN: usize = 38; pub const FIELD: usize = 47; pub const MODE: usize = 50; pub const FLAT: usize = 51;
pub const CONVERT: u8 = 16; pub const CONVERT_COPY: usize = 57; pub const CONVERT_OK: usize = 58;
pub const TO_TITLE: usize = 59;
pub const SINGLE: usize = 40; pub const MULTI: usize = 41; pub const PORT: usize = 42; pub const REFRESH: usize = 44; pub const QUIT: usize = 45; pub const WORLD: usize = 100; pub const OPTS: usize = 46;
pub const PERKS: u8 = 14; pub const PERKS_BTN: usize = 48; pub const PERK0: usize = 60;
pub const PROGRESS: u8 = 15; pub const PROGRESS_BTN: usize = 49; pub const SPLIT_BTN: usize = 50; pub const DIARY_BTN: usize = 51; pub const SHAPE_BTN: usize = 52; pub const SIZE_BTN: usize = 53;
pub const DONE: usize = 99; pub const GFX: usize = 20; pub const CTRL: usize = 21;
/// Sliders (ids de `Settings::step`): distância, FOV, sensibilidade.
pub fn slider(id: usize) -> bool { id < 3 || id == 15 || id == 18 || id == 25 }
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
        25 => format!("Resolução 3D: {}%", s.res3d),
        24 => format!("Quadros 2x: {}", on(s.framegen)),
        23 => format!("Mostrar FPS: {}", on(s.show_fps)),
        22 => format!("Shaders 16x: {}", if s.shadows && s.shlite { "Leve" } else { on(s.shadows) }),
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
    match i { 0 => Some((s.view as f32 - 2.0) / 62.0), 1 => Some((s.fov as f32 - 50.0) / 60.0), 2 => Some((s.sens as f32 - 25.0) / 175.0), 15 => Some(s.music as f32 / 100.0), 18 => Some(s.sfx as f32 / 100.0), 25 => Some((s.res3d.saturating_sub(50)) as f32 / 50.0), _ => None }
}
/// Move o slider `i` para a fração `f` (0..1), com os mesmos passos de `Settings::step`.
pub fn slide(i: usize, s: &mut Settings, f: f32) {
    let f = f.clamp(0.0, 1.0);
    match i { 0 => s.view = 2 + (f * 62.0).round() as u8, 1 => s.fov = 50 + 5 * (f * 12.0).round() as u8, 2 => s.sens = 25 + 25 * (f * 7.0).round() as u8, 15 => s.music = 10 * (f * 10.0).round() as u8, 18 => s.sfx = 10 * (f * 10.0).round() as u8, 25 => s.res3d = 50 + 5 * (f * 10.0).round() as u8, _ => {} }
}
/// Botões da tela `menu` (pixels, centralizados; grade lógica 320x240 × escala). Posições seguem o vanilla; slots sem função não existem.
pub fn buttons(menu: u8, st: &Settings, w: u32, h: u32) -> Vec<Btn> {
    let (s, cx) = (scale(h), w as f32 / 2.0);
    let (ox, oy) = (cx - 160.0 * s, (h as f32 - 240.0 * s) / 2.0);
    let b = |id: usize, x: f32, y: f32, bw: f32| Btn { id, x: ox + x * s, y: oy + y * s, w: bw * s, h: 20.0 * s, label: label(id, st), frac: if menu == PAUSE { None } else { frac(id, st) } };
    let (l, r, done) = (5.0, 165.0, b(DONE, 60.0, 198.0, 200.0));   // colunas largas (150) e "Concluído"
    match menu {
        TV => vec![],
        DEAD => vec![b(RESPAWN, 60.0, 120.0, 200.0)],
        MAIN => vec![b(SINGLE, 60.0, 138.0, 200.0), b(MULTI, 60.0, 162.0, 200.0), b(OPTS, 60.0, 192.0, 98.0), b(QUIT, 162.0, 192.0, 98.0)],
        WORLDS | MULTIPLAYER | CREATE | DIRECT | DELETE | CONVERT => crate::screens::buttons(menu, &|id, x, y, bw, l| Btn { id, x: ox + x * s, y: oy + y * s, w: bw * s, h: if id >= WORLD { 27.0 * s } else { 20.0 * s }, label: l, frac: None }),
        PERKS => { let p = *crate::progress::UI.lock().unwrap(); crate::progress::TALENTS.iter().enumerate().map(|(k, t)| b(PERK0 + k, 45.0, 52.0 + 24.0 * k as f32, 230.0).named(&format!("{} {}/{}: {}", t.0, p.talents[k], crate::progress::RANKS, t.1))).chain([done]).collect() }
        PROGRESS => vec![b(PERKS_BTN, 60.0, 212.0, 98.0).named("Melhorias"), b(DONE, 162.0, 212.0, 98.0)],
        PAUSE => vec![b(0, 60.0, 72.0, 200.0).named("Voltar ao jogo"), b(PERKS_BTN, 60.0, 108.0, 98.0).named("Melhorias"), b(PROGRESS_BTN, 162.0, 108.0, 98.0).named("Progresso"), b(1, 60.0, 144.0, 98.0).named("Opções..."), b(LAN, 162.0, 144.0, 98.0), b(TO_TITLE, 60.0, 168.0, 98.0).named("Menu principal"), b(3, 162.0, 168.0, 98.0).named("Sair do jogo"), b(SPLIT_BTN, 60.0, 192.0, 98.0).named("Tela dividida"), b(DIARY_BTN, 162.0, 192.0, 98.0).named("Diário"), b(SHAPE_BTN, 60.0, 216.0, 98.0).named(&crate::build::shape_label()), b(SIZE_BTN, 162.0, 216.0, 98.0).named(&crate::build::size_label())].into_iter().filter(|k| k.id != LAN || !crate::net::UI.lock().unwrap().lan).collect(),
        OPTIONS => [(2, 1, 41.0), (16, 17, 61.0), (15, 18, 93.0), (19, 23, 125.0), (GFX, CTRL, 157.0)].iter()
            .flat_map(|&(a, c, y)| [b(a, l, y, 150.0).tall(18.0 * s), b(c, r, y, 150.0).tall(18.0 * s)]).chain([done]).collect(),
        GRAPHICS => [(0, 25, 35.0), (3, 5, 52.0), (24, 12, 69.0), (13, 8, 86.0), (22, 9, 113.0), (10, 14, 130.0), (11, 7, 147.0), (4, 6, 174.0)].iter()
            .flat_map(|&(a, c, y)| [b(a, l, y, 150.0).tall(16.0 * s), b(c, r, y, 150.0).tall(16.0 * s)]).chain([b(DONE, 60.0, 204.0, 200.0)]).collect(),
        _ => (0..10).map(|i| b(crate::binds::KEY0 + i, if i < 5 { l } else { r }, 60.0 + (i % 5) as f32 * 23.0, 150.0))
            .chain([b(2, 85.0, 36.0, 150.0), b(crate::binds::RESET, 60.0, 176.0, 200.0), done]).collect(),
    }
}
impl Btn { fn named(mut self, t: &str) -> Self { self.label = t.into(); self } fn tall(mut self, h: f32) -> Self { self.h = h; self } }
pub fn hit(menu: u8, st: &Settings, w: u32, h: u32, x: f32, y: f32) -> Option<usize> {
    buttons(menu, st, w, h).iter().find(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h).map(|b| b.id)
}
fn center(b: &mut Batch, w: f32, y: f32, s: f32, t: &str, c: u32) { put_text(b, ((w - crate::font::width(t) * s) / 2.0).round(), y, s, t, c) }
/// Botão no estilo do HUD: quadrado translúcido como a hotbar; o apontado ganha a borda clara fina.
fn button(b: &mut Batch, k: &Btn, hov: bool, s: f32) {
    let (x1, y1) = (k.x + k.w, k.y + k.h);
    quad(b, k.x, k.y, x1, y1, SLOT);
    if let Some(f) = k.frac {   // slider: preenchimento + cursor claro
        let hx = k.x + s + f * (k.w - 8.0 * s);
        quad(b, k.x + s, k.y + s, hx, y1 - s, 0x6F8CFF40);
        quad(b, hx, k.y + s, hx + 6.0 * s, y1 - s, if hov { 0xFFFFFFFF } else { SELECTED });
    }
    if hov { quad(b, k.x, k.y, x1, y1, 0xFFFFFF18) }
    ring(b, k.x, k.y, k.w, k.h, s, if hov { SELECTED } else { 0xFFFFFF28 });
    put_text(b, (k.x + (k.w - crate::font::width(&k.label) * s) / 2.0).round(), (k.y + k.h / 2.0 - 4.0 * s).round(), s, &k.label, if hov { 0xFFFFFFFF } else { 0xD8D8E0FF });
}
/// Tela de progressão: nível, XP e a lista de objetivos com o que já foi feito.
fn progress(b: &mut Batch, w: f32, oy: f32, s: f32) {
    use crate::progress::{GOALS, SHORT};
    let p = *crate::progress::UI.lock().unwrap();
    let (level, frac) = *crate::progress::LEVEL.lock().unwrap();
    let (done, total) = ((0..GOALS.len()).filter(|&k| p.done >> k & 1 == 1).count(), GOALS.len());
    let x = w / 2.0 - 158.0 * s;
    let y = |v: f32| oy + v * s;
    let bar = |b: &mut Batch, top: f32, h: f32, f: f32, col: u32| {
        quad(b, x, y(top), x + 316.0 * s, y(top + h), 0x000000C0);
        quad(b, x, y(top), x + 316.0 * s * f, y(top + h), col);
        ring(b, x, y(top), 316.0 * s, h * s, s, 0xFFFFFF38);
    };
    center(b, w, y(15.0), s, &format!("Nível {level}   Pontos de melhoria: {}", p.points()), 0xFFD060FF);
    bar(b, 25.0, 5.0, frac, 0x80E040FF);
    center(b, w, y(34.0), s, &format!("Objetivos: {done}/{total} ({}%)", done * 100 / total), 0xFFFFFFFF);
    bar(b, 44.0, 7.0, done as f32 / total as f32, 0x4AA8F0FF);
    let next = (0..total).find(|&k| p.done >> k & 1 == 0);
    for k in 0..total {
        let (cx, cy) = (x + (k / 7) as f32 * 160.0 * s, y(56.0 + (k % 7) as f32 * 19.0));
        let (ok, now) = (p.done >> k & 1 == 1, next == Some(k));
        quad(b, cx, cy, cx + 156.0 * s, cy + 17.0 * s, if ok { 0x1E5A2AD0 } else if now { 0x5A4610D0 } else { 0x00000090 });
        ring(b, cx, cy, 156.0 * s, 17.0 * s, s, if ok { 0x60D070FF } else if now { 0xFFD060FF } else { 0xFFFFFF20 });
        quad(b, cx + 3.0 * s, cy + 4.0 * s, cx + 12.0 * s, cy + 13.0 * s, 0x00000090);
        if ok {   // visto
            for (dx, dy) in [(4.0, 8.0), (5.0, 9.0), (6.0, 10.0), (7.0, 9.0), (8.0, 8.0), (9.0, 7.0), (10.0, 6.0)] {
                quad(b, cx + dx * s, cy + dy * s, cx + (dx + 1.5) * s, cy + (dy + 2.0) * s, 0xB0FFB0FF);
            }
        }
        put_text(b, cx + 16.0 * s, cy + 5.0 * s, s, SHORT[k], if ok || now { 0xFFFFFFFF } else { 0x9898A8FF });
    }
    let foot = match next { Some(k) => format!("Próximo: +{} XP", GOALS[k].1), None => "Tudo concluído!".into() };
    center(b, w, y(194.0), s, &foot, 0xFFD060FF);
    if let Some(k) = next { center(b, w, y(203.0), s, GOALS[k].0, 0xC0C0C0FF) }
}
pub fn draw(menu: u8, title: bool, st: &Settings, w: u32, h: u32, cur: (f32, f32)) -> Batch { draw_at(menu, title, st, w, h, cur, 0.0) }
/// `t` = segundos, para a animação do fundo.
pub fn draw_at(menu: u8, title: bool, st: &Settings, w: u32, h: u32, cur: (f32, f32), t: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
    let s = scale(h);
    if crate::files::active(menu) {
        if menu == LAUNCHER { crate::title::background(&mut b, w as f32, h as f32, s, t, false) } else { quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000080) }
        crate::files::draw(&mut b, w, h, cur);
        return b;
    }
    if menu == LAUNCHER { crate::launcher::draw(&mut b, w, h, cur, t); return b }
    // antes do mundo: galáxia e lua; no jogo: fundo translúcido (o mundo aparece atrás)
    if menu == DEAD { quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x60000090) }
    else if title || menu >= MAIN && menu != TV && menu != PERKS && menu != PROGRESS { crate::title::background(&mut b, w as f32, h as f32, s, t, menu == MAIN) }
    else { quad(&mut b, 0.0, 0.0, w as f32, h as f32, if menu == PAUSE { 0x101010A0 } else { 0x10101050 }) }
    let hov = hit(menu, st, w, h, cur.0, cur.1);
    let oy = (h as f32 - 240.0 * s) / 2.0;
    if menu == WORLDS || menu == MULTIPLAYER {   // painel da lista
        let (x0, x1) = (w as f32 / 2.0 - 136.0 * s, w as f32 / 2.0 + 136.0 * s);
        quad(&mut b, x0, oy + 22.0 * s, x1, oy + 171.0 * s, 0x00000060);
        ring(&mut b, x0, oy + 22.0 * s, x1 - x0, 149.0 * s, s, 0xFFFFFF20);
    }
    if menu == MAIN {
        crate::title::logo(&mut b, w as f32 / 2.0, (oy + 84.0 * s).round(), 180.0 * s);
    }
    for k in buttons(menu, st, w, h) {
        if k.id >= WORLD { crate::screens::row(&mut b, &k, hov == Some(k.id), s) } else if crate::screens::disabled(k.id) { button(&mut b, &k, false, s); quad(&mut b, k.x, k.y, k.x + k.w, k.y + k.h, 0x00000090) } else { button(&mut b, &k, hov == Some(k.id), s) }
    }
    let caret = t.fract() < 0.5;
    for k in buttons(menu, st, w, h) {
        crate::screens::field_overlay(&mut b, menu, &k, s, caret);
    }
    if menu >= MAIN && menu != MAIN && menu != DEAD && menu != TV && menu != PERKS && menu != PROGRESS { for (y, t) in crate::screens::texts(menu) { center(&mut b, w as f32, oy + y * s, s, &t, 0xA0A0A0FF) } }
    if menu == PAUSE { let u = crate::net::UI.lock().unwrap(); if u.lan { center(&mut b, w as f32, oy + 218.0 * s, s, &u.msg, 0xA0A0A0FF) } }
    let (t, y) = match menu { TV => ("", 0.0), MAIN | DIRECT | DELETE => ("", 0.0), CONVERT => ("Atualizar o mundo", 30.0), WORLDS => ("Selecionar mundo", 9.0), CREATE => ("Criar novo mundo", 20.0), MULTIPLAYER => ("Multijogador", 12.0), PAUSE => ("Jogo pausado", 40.0), PERKS => ("Melhorias", 14.0), PROGRESS => ("Progressão", 4.0), DEAD => ("Você morreu!", 60.0), OPTIONS => ("Opções", 15.0), GRAPHICS => ("Vídeo", 12.0), _ => ("Controles", 15.0) };
    center(&mut b, w as f32, oy + y * s, s, t, 0xFFFFFFFF);
    if menu == PROGRESS { progress(&mut b, w as f32, oy, s) }
    if menu == PERKS {
        let p = *crate::progress::UI.lock().unwrap();
        center(&mut b, w as f32, oy + 32.0 * s, s, &format!("Pontos: {} (1 a cada 2 níveis)", p.points()), 0xFFD060FF);
        center(&mut b, w as f32, oy + 178.0 * s, s, &format!("Objetivos: {}/{}", p.done.count_ones(), crate::progress::GOALS.len()), 0x8FA8FFFF);
        if let Some(n) = p.next() { center(&mut b, w as f32, oy + 224.0 * s, s, n, 0xC0C0C0FF) }
    }
    // títulos das seções
    let sections: &[(f32, &str)] = match menu { OPTIONS => &[(31.0, "Jogo"), (83.0, "Som"), (115.0, "Tela e controles")], GRAPHICS => &[(26.0, "Desempenho"), (104.0, "Qualidade"), (165.0, "Janela")], _ => &[] };
    for &(y, t) in sections { center(&mut b, w as f32, oy + y * s, s, t, 0x8FA8FFFF) }
    if menu == GRAPHICS { center(&mut b, w as f32, oy + 229.0 * s, s, "* vale após reiniciar", 0xA0A0A0FF) }
    b
}
