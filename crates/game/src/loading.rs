//! Tela de carregamento do mundo (tema escuro): desenhada enquanto o terreno é gerado e malhado em segundo plano.
use crate::{font, hud::quad};
use rc_gfx::{Batch, Pipeline};

pub fn draw(w: u32, h: u32, done: usize, total: usize, t: f32) -> Batch {
    let mut b = Batch { pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] };
    let (fw, fh, s) = (w as f32, h as f32, rc_core::settings::gui_scale(h));
    crate::title::broken(&mut b, fw, fh, s, t);
    let f = (done as f32 / total.max(1) as f32).min(1.0);
    let text = |b: &mut Batch, t: &str, y: f32, k: f32, c: u32| font::draw(b, ((fw - font::width(t) * k) / 2.0).floor(), y, k, t, c);
    text(&mut b, "Carregando mundo", fh / 2.0 + 18.0 * s, 2.0 * s, 0xFFFF_FFFF);
    text(&mut b, if f < 0.05 { "Gerando terreno..." } else { "Montando terreno..." }, fh / 2.0 + 44.0 * s, s, 0xA0A0_A8FF);
    let (x0, x1, y) = ((fw / 2.0 - 100.0 * s).floor(), (fw / 2.0 + 100.0 * s).floor(), (fh / 2.0 + 60.0 * s).floor());
    quad(&mut b, x0 - s, y - s, x1 + s, y + 7.0 * s, 0x0000_00FF);
    quad(&mut b, x0, y, x1, y + 6.0 * s, 0x2A2A_30FF);
    quad(&mut b, x0, y, x0 + (x1 - x0) * f, y + 6.0 * s, 0x3CC8_46FF);
    text(&mut b, &format!("{}%", (f * 100.0) as u32), y + 12.0 * s, s, 0xFFFF_FFFF);
    b
}
