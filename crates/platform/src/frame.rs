//! Moldura própria (sem a do sistema): medidas e teste de clique, comuns a X11 e Win32.
//! A janela externa desenha barra e bordas; o jogo renderiza numa janela filha.
pub const BAR: i32 = 44;
pub const EDGE: i32 = 4;
pub const BTN: i32 = 48;

/// Título já desenhado na fonte do jogo (quem tem a fonte é o `rc-game`): retângulos `[x, y, w, h]`.
static TITLE: std::sync::OnceLock<Vec<[i32; 4]>> = std::sync::OnceLock::new();
pub fn set_title(art: Vec<[i32; 4]>) { let _ = TITLE.set(art); }
/// Retângulos do título na barra de largura `w`, sem invadir os botões. A sombra é o mesmo desenho 2 px abaixo.
pub fn title(w: i32) -> impl Iterator<Item = [i32; 4]> {
    let max = w - 3 * BTN - 8;
    TITLE.get().into_iter().flatten().map(|&[x, y, rw, rh]| [x + 14, y + BAR / 2 - 7, rw, rh]).filter(move |r| r[0] + r[2] <= max)
}

/// `Resize` usa a numeração do _NET_WM_MOVERESIZE: 0 = canto sup. esq., em sentido horário até 7 = esquerda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit { Resize(u32), Move, Min, Max, Close, Game }

pub fn hit(x: i32, y: i32, w: i32, h: i32) -> Hit {
    let (l, r, t, b) = (x < EDGE, x >= w - EDGE, y < EDGE, y >= h - EDGE);
    let c = EDGE * 3;   // cantos mais fáceis de pegar
    if (t && x < c) || (l && y < c) { return Hit::Resize(0) }
    if (t && x >= w - c) || (r && y < c) { return Hit::Resize(2) }
    if (b && x >= w - c) || (r && y >= h - c) { return Hit::Resize(4) }
    if (b && x < c) || (l && y >= h - c) { return Hit::Resize(6) }
    if t { return Hit::Resize(1) }
    if r { return Hit::Resize(3) }
    if b { return Hit::Resize(5) }
    if l { return Hit::Resize(7) }
    if y >= BAR { return Hit::Game }
    match (w - x - 1) / BTN { 0 => Hit::Close, 1 => Hit::Max, 2 => Hit::Min, _ => Hit::Move }
}
