//! Menu de pausa (ESC) e Options: botões com o visual do vanilla. Esquerdo/direito altera a opção; grava em `options.txt`.
use crate::hud::{put_text, quad};
use rc_core::settings::{Gfx, Settings};
use rc_gfx::{Batch, Pipeline};

pub const PAUSE: u8 = 1; pub const OPTIONS: u8 = 2; pub const DONE: usize = 99;
pub struct Btn { pub id: usize, pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub label: String }

pub fn scale(h: u32) -> f32 { (h / 240).max(1) as f32 }
/// Texto do botão `i` de Options (`*` = vale após reiniciar).
pub fn label(i: usize, s: &Settings) -> String {
    let on = |b: bool| if b { "ON" } else { "OFF" };
    match i {
        0 => format!("Render Dist: {}", s.view), 1 => format!("FOV: {}", s.fov), 2 => format!("Mouse Sens: {}%", s.sens),
        3 => if s.fps == 0 { "Max FPS: Unlimited".into() } else { format!("Max FPS: {}", s.fps) },
        4 => format!("Fullscreen: {}", on(s.fullscreen)), 5 => format!("VSync*: {}", on(s.vsync)),
        6 => format!("Graphics*: {}", match s.gfx { Gfx::Auto => "Auto", Gfx::Gl => "OpenGL", Gfx::Soft => "Software", Gfx::Vulkan => "Vulkan" }),
        7 => format!("Render Scale*: {}x", s.scale), 8 => if s.threads == 0 { "CPU Threads*: Auto".into() } else { format!("CPU Threads*: {}", s.threads) },
        _ => String::new(),
    }
}
/// Botões da tela `menu` (em pixels, centralizados; grade lógica de 320x240 × escala).
pub fn buttons(menu: u8, st: &Settings, w: u32, h: u32) -> Vec<Btn> {
    let (s, cx) = (scale(h), w as f32 / 2.0);
    let (ox, oy) = (cx - 160.0 * s, (h as f32 - 240.0 * s) / 2.0);
    let b = |id, x: f32, y: f32, bw: f32, label: String| Btn { id, x: ox + x * s, y: oy + y * s, w: bw * s, h: 20.0 * s, label };
    if menu == PAUSE {
        ["Back to Game", "Options...", "Release Mouse", "Quit Game"].iter().enumerate().map(|(i, t)| b(i, 60.0, 72.0 + 24.0 * i as f32, 200.0, t.to_string())).collect()
    } else {
        let mut v: Vec<Btn> = (0..9).map(|i| b(i, 5.0 + 160.0 * (i % 2) as f32, 36.0 + 24.0 * (i / 2) as f32, 150.0, label(i, st))).collect();
        v.push(b(DONE, 60.0, 190.0, 200.0, "Done".into())); v
    }
}
pub fn hit(menu: u8, st: &Settings, w: u32, h: u32, x: f32, y: f32) -> Option<usize> {
    buttons(menu, st, w, h).iter().find(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h).map(|b| b.id)
}
pub fn draw(menu: u8, st: &Settings, w: u32, h: u32, cur: (f32, f32)) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![] };
    let s = scale(h);
    quad(&mut b, 0.0, 0.0, w as f32, h as f32, 0x00000080);
    let hov = hit(menu, st, w, h, cur.0, cur.1);
    for k in buttons(menu, st, w, h) {
        let (x1, y1) = (k.x + k.w, k.y + k.h);
        quad(&mut b, k.x, k.y, x1, y1, 0x000000FF);
        quad(&mut b, k.x + s, k.y + s, x1 - s, y1 - s, if hov == Some(k.id) { 0x7D8BC9FF } else { 0x6F6F6FFF });
        quad(&mut b, k.x + s, k.y + s, x1 - s, k.y + 2.0 * s, 0xFFFFFF50);   // brilho no topo
        put_text(&mut b, k.x + (k.w - 6.0 * s * k.label.len() as f32) / 2.0, k.y + 6.5 * s, s, &k.label, 0xFFFFFFFF);
    }
    let (t, y) = if menu == PAUSE { ("GAME MENU", 40.0) } else { ("OPTIONS", 14.0) };
    let oy = (h as f32 - 240.0 * s) / 2.0;
    put_text(&mut b, (w as f32 - 6.0 * s * t.len() as f32) / 2.0, oy + y * s, s * 1.5, t, 0xFFFFFFFF);
    if menu == OPTIONS { let t = "* APPLIES AFTER RESTART"; put_text(&mut b, (w as f32 - 6.0 * s * t.len() as f32) / 2.0, oy + 170.0 * s, s, t, 0xA0A0A0FF) }
    quad(&mut b, cur.0 - 3.0 * s, cur.1 - s / 2.0, cur.0 + 3.0 * s, cur.1 + s / 2.0, 0xFFFFFFFF); quad(&mut b, cur.0 - s / 2.0, cur.1 - 3.0 * s, cur.0 + s / 2.0, cur.1 + 3.0 * s, 0xFFFFFFFF);
    b
}
